mod art;
mod grove;

use crate::{
    generator::{Block, HEIGHT, STAGES, WorldContent},
    menu::Menu,
    player::UNIT,
};
use art::{Rgb, TILE};
use std::io::{self, Write};

pub fn fits((cols, rows): (u16, u16)) -> bool {
    cols >= 48 && rows >= 20
}

fn pixels(pos: i64) -> i64 {
    (pos * TILE as i64 + UNIT / 2).div_euclid(UNIT)
}

struct View<'a> {
    game: &'a WorldContent,
    width: usize,
    height: usize,
    left: i64,
    top: i32,
    columns: Vec<[Block; HEIGHT]>,
    scenery: Vec<Option<Rgb>>,
}

impl<'a> View<'a> {
    fn new(game: &'a WorldContent, width: usize, height: usize) -> Self {
        let p = &game.player;
        let left = pixels(p.camera_x) + TILE as i64 / 2 - width as i64 / 2;
        let start = left.div_euclid(TILE as i64);
        let offset = left.rem_euclid(TILE as i64) as usize;
        // Include trees rooted just beyond either edge of the camera.
        let columns = game.columns(start - 2, (offset + width).div_ceil(TILE) + 4);
        let top = pixels(p.camera_y) as i32 + TILE as i32 - (height * 3 / 4) as i32;
        let top = top.min((HEIGHT * TILE) as i32 - height as i32);
        let mut view = Self {
            game,
            width,
            height,
            left,
            top,
            columns,
            scenery: vec![None; width * height],
        };
        view.paint_grove(start - 2);
        view.paint_village(start - 2);
        if game.has_key && !game.unlocked {
            // A small key in the corner is the only reminder that the chest can be opened.
            for (y, x) in (0..TILE).flat_map(|y| (0..TILE).map(move |x| (y, x))) {
                if let Some(color) = art::sprite(art::KEY, x, y) {
                    view.scenery[(y + 1) * width + x + 2] = Some(color);
                }
            }
        }
        view
    }

    fn pixel(&self, x: usize, y: usize) -> Rgb {
        let wx = self.left + x as i64;
        let wy = self.top + y as i32;
        let p = &self.game.player;
        let sx = (wx - pixels(p.x)) as usize;
        let sy = (wy - pixels(p.y) as i32) as usize;
        if sx < TILE
            && sy < TILE
            && let Some(color) = art::explorer(self.game, sx, sy)
        {
            return color;
        }
        if wy >= 0 {
            let col = wx.div_euclid(TILE as i64);
            let index = (col - self.left.div_euclid(TILE as i64) + 2) as usize;
            let column = &self.columns[index];
            let row = wy as usize / TILE;
            // The villager stands on the ground and turns to face the explorer.
            if col == self.game.villager()
                && row + 1 == column.iter().position(|&b| b == Block::Grass).unwrap()
            {
                let u = wx.rem_euclid(TILE as i64) as usize;
                let u = if p.column() < col { TILE - 1 - u } else { u };
                if let Some(color) = art::sprite(art::VILLAGER, u, wy as usize % TILE) {
                    return color;
                }
            }
            let block = column[row];
            match block {
                Block::Air => (),
                Block::Chest => {
                    if let Some(color) = art::sprite(
                        art::CHEST,
                        wx.rem_euclid(TILE as i64) as usize,
                        wy as usize % TILE,
                    ) {
                        return color;
                    }
                }
                _ => return art::terrain(block, wx, wy as usize, self.game.seed),
            }
        }
        self.scenery[y * self.width + x].unwrap_or_else(|| self.sky(x, y))
    }

    fn title(&mut self) {
        let letters = [
            "#####.....####..#...#..####.#####",
            "..#.......#...#.#...#.#.......#..",
            "..#.......#...#.#...#.#.......#..",
            "..#...###.####..#...#..###....#..",
            "..#.......#.#...#...#.....#...#..",
            "..#.......#..#..#...#.....#...#..",
            "..#.......#...#..###..####....#..",
        ];
        let top = self.height / 5 - 3;
        let left = (self.width - 33) / 2;
        // Leave clear sky behind the lettering even on narrow terminals.
        for y in top - 1..top + 9 {
            let h = (y * 100 / self.height) as u8;
            let row = y * self.width + left;
            self.scenery[row - 1..row + 34].fill(Some((19 + h, 20 + h / 2, 60 + h)));
        }
        let start = top * self.width + left;
        for (y, row) in letters.iter().enumerate() {
            for (x, c) in row.bytes().enumerate() {
                if c == b'#' {
                    let i = start + y * self.width + x;
                    self.scenery[i + self.width] = Some((125, 53, 68));
                    self.scenery[i] = Some(if y < 4 {
                        (255, 246, 194)
                    } else {
                        (255, 194, 76)
                    });
                }
            }
        }
    }
}

#[derive(PartialEq, Clone, Copy)]
struct Cell(char, Rgb, Rgb);

#[derive(Default)]
pub struct Screen {
    previous: Vec<Cell>,
}

impl Screen {
    pub fn render(
        &mut self,
        game: &WorldContent,
        size: (u16, u16),
        menu: Option<&Menu>,
    ) -> io::Result<Vec<u8>> {
        if !fits(size) {
            return Ok(b"\x1b[2J\x1b[HResize to 48 x 20 or larger. Q quits.".to_vec());
        }
        let (width, rows) = (size.0 as usize, size.1 as usize);
        let mut view = View::new(game, width, rows * 2);
        if menu.is_some() {
            view.title();
        }
        let mut cells = Vec::with_capacity(width * rows);
        for y in (0..view.height).step_by(2) {
            for x in 0..width {
                cells.push(Cell('▀', view.pixel(x, y), view.pixel(x, y + 1)));
            }
        }
        let mut label = |row: usize, text: &str, selected: bool| {
            let (fg, bg) = if selected {
                ((36, 24, 55), (255, 211, 105))
            } else {
                ((241, 238, 255), (28, 22, 53))
            };
            let start = row * width + (width - text.len()) / 2;
            for (i, c) in text.chars().enumerate() {
                cells[start + i] = Cell(c, fg, bg);
            }
        };
        let mid = rows * 2 / 5;
        match menu {
            Some(Menu::Editing(text)) => {
                label(mid, " Enter a map seed ", false);
                label(mid + 1, &format!(" {text}_ "), true);
                let hint = if text.is_empty() {
                    " Digits 0-9   Esc Back "
                } else if text.parse::<u64>().is_err() {
                    " Too large. Use Backspace "
                } else {
                    " Enter Play   Esc Back "
                };
                label(mid + 2, hint, false);
            }
            Some(Menu::Help) => {
                for (i, line) in [
                    " Find the village, get the key  ",
                    " Arrows / A D  Walk  Space  Jump ",
                    " E  Talk / Open      P  Pause    ",
                    " Enter  Travel       R  Retry    ",
                    " Q  Quit             Enter  Back ",
                ]
                .iter()
                .enumerate()
                {
                    label(mid + i, line, i == 0);
                }
            }
            Some(current) => {
                for (i, (item, name)) in [
                    (Menu::Play, "Play"),
                    (Menu::Seed, "Seed"),
                    (Menu::Controls, "Controls"),
                    (Menu::Quit, "Quit"),
                ]
                .iter()
                .enumerate()
                {
                    let selected = current == item;
                    let marker = if selected { '>' } else { ' ' };
                    label(mid + i, &format!(" {marker} {name:<9} "), selected);
                }
            }
            None if game.paused => {
                label(
                    rows - 3,
                    &format!(" {}   Seed {} ", STAGES[game.stage], game.seed),
                    false,
                );
                label(rows - 2, " P Resume   R Retry   Q Quit ", false);
            }
            None if game.dialogue.is_some() => {
                let [speaker, first, second] = game.dialogue.unwrap();
                let wide = first.len().max(second.len()) + 2;
                if !speaker.is_empty() {
                    label(rows - 5, &format!(" {speaker:<w$}", w = wide - 1), true);
                }
                label(rows - 4, &format!(" {first:<w$}", w = wide - 1), false);
                label(rows - 3, &format!(" {second:<w$}", w = wide - 1), false);
                label(rows - 2, &format!("{:>wide$}", "E  Close "), false);
            }
            None if game.showing_stage_name() => {
                let side = if game.village > crate::generator::SPAWN {
                    "east"
                } else {
                    "west"
                };
                label(rows / 4, &format!(" {} ", STAGES[game.stage]), true);
                label(
                    rows / 4 + 1,
                    &format!(" Stage {} of 3   A village lies {side} ", game.stage + 1),
                    false,
                );
            }
            None if game.nearby_villager() => label(rows - 2, " E  Talk ", true),
            None if game.nearby_chest() => label(rows - 2, " E  Open chest ", true),
            None if game.unlocked => match STAGES.get(game.stage + 1) {
                Some(next) => label(rows - 2, &format!(" Enter  Travel to {next} "), false),
                None => label(rows - 2, " Expedition complete   N New   Q Quit ", true),
            },
            None => (),
        }
        // Only send changed runs, in a single buffered frame without clearing the screen.
        let mut out = Vec::new();
        let mut colors = None;
        let mut cursor = None;
        for (i, &cell) in cells.iter().enumerate() {
            if self.previous.get(i) == Some(&cell) {
                continue;
            }
            if cursor != Some(i) || i % width == 0 {
                write!(out, "\x1b[{};{}H", i / width + 1, i % width + 1)?;
            }
            let Cell(c, fg, bg) = cell;
            if colors != Some((fg, bg)) {
                let ((r, g, b), (br, bg_, bb)) = (fg, bg);
                write!(out, "\x1b[38;2;{r};{g};{b};48;2;{br};{bg_};{bb}m")?;
                colors = Some((fg, bg));
            }
            write!(out, "{c}")?;
            cursor = Some(i + 1);
        }
        self.previous = cells;
        if !out.is_empty() {
            out.extend_from_slice(b"\x1b[0m");
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::KeyCode;

    #[test]
    fn gameplay_fills_every_cell_and_unchanged_frames_send_nothing() {
        let mut game = WorldContent::new(u64::MAX);
        // Let the arrival card fade so every cell shows the scene.
        for _ in 0..180 {
            game.tick(0);
        }
        for size in [(80, 24), (47, 20), (48, 19), (48, 20), (145, 43), (601, 71)] {
            let mut screen = Screen::default();
            let out = String::from_utf8(screen.render(&game, size, None).unwrap()).unwrap();
            if fits(size) {
                assert_eq!(
                    out.matches('▀').count(),
                    usize::from(size.0) * usize::from(size.1)
                );
                assert!(screen.render(&game, size, None).unwrap().is_empty());
            } else {
                assert!(out.contains("Resize"));
            }
        }
    }

    #[test]
    fn sprite_moves_pixel_by_pixel_and_survives_negative_chunks() {
        let mut game = WorldContent::new(10);
        let mut seen = std::collections::HashSet::new();
        for _ in 0..20 {
            game.tick(-1);
            let view = View::new(&game, 49, 40);
            let head = (pixels(game.player.x) - view.left + 3) as usize;
            assert_eq!(view.pixel(head, 22), (241, 53, 65));
            seen.insert(head);
        }
        assert!(seen.len() >= 8);
        for _ in 0..4 {
            game.tick(0);
        }
        for _ in 0..50 {
            game.jump_one_tile(-1);
            let view = View::new(&game, 49, 40);
            let head = (pixels(game.player.x) - view.left + 3) as usize;
            assert_eq!(
                view.pixel(head, (pixels(game.player.y) as i32 - view.top) as usize),
                (241, 53, 65)
            );
        }
        assert_eq!(game.player.column(), -42);
    }

    #[test]
    fn one_leaf_after_fifteen_quiet_seconds_then_pause_and_reset() {
        let mut game = WorldContent::new(10);
        let trees = View::new(&game, 320, 80).scenery;
        for _ in 0..899 {
            game.tick(0);
        }
        assert_eq!(trees, View::new(&game, 320, 80).scenery);
        for _ in 0..90 {
            game.tick(0);
        }
        let moved = View::new(&game, 320, 80).scenery;
        assert_eq!(trees.iter().zip(&moved).filter(|(a, b)| a != b).count(), 2);
        game.input(KeyCode::Esc);
        assert!(!game.tick(0));
        assert_eq!(moved, View::new(&game, 320, 80).scenery);
        game.input(KeyCode::Esc);
        for _ in 989..1080 {
            game.tick(0);
        }
        assert_eq!(trees, View::new(&game, 320, 80).scenery);
    }
}
