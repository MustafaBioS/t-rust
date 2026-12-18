mod art;

use crate::generator::{Block, CHESTS, GEMS, HEIGHT, STAGES, WIDTH, WorldContent};
use art::{Rgb, TILE};
use std::io::{self, Write};

pub fn fits((cols, rows): (u16, u16)) -> bool {
    cols >= 48 && rows >= 20
}

struct View<'a> {
    game: &'a WorldContent,
    width: usize,
    height: usize,
    left: i64,
    top: i32,
    columns: Vec<[Block; HEIGHT]>,
}

impl<'a> View<'a> {
    fn new(game: &'a WorldContent, width: usize, height: usize) -> Self {
        let p = &game.player;
        let left = p.x * TILE as i64 + TILE as i64 / 2 - width as i64 / 2;
        let start = left.div_euclid(TILE as i64);
        let offset = left.rem_euclid(TILE as i64) as usize;
        let columns = game.columns(start, (offset + width).div_ceil(TILE));
        // Keep the ground steady during jumps, following the player only near the top.
        let ground = columns[(p.x - start) as usize]
            .iter()
            .position(|&b| b == Block::Grass)
            .unwrap();
        let top = (ground * TILE) as i32 - (height * 3 / 4) as i32;
        let top = top
            .max(0)
            .min((p.y * TILE) as i32)
            .min((HEIGHT * TILE) as i32 - height as i32);
        Self {
            game,
            width,
            height,
            left,
            top,
            columns,
        }
    }

    fn pixel(&self, x: usize, y: usize) -> Rgb {
        let wx = self.left + x as i64;
        let wy = self.top + y as i32;
        let col = wx.div_euclid(TILE as i64);
        let row = wy.div_euclid(TILE as i32);
        let u = wx.rem_euclid(TILE as i64) as usize;
        let v = wy.rem_euclid(TILE as i32) as usize;
        let p = &self.game.player;
        if col == p.x
            && row == p.y as i32
            && let Some(color) = art::sprite(art::PLAYER, u, v)
        {
            return color;
        }
        if row >= 0 {
            let index = (col - self.left.div_euclid(TILE as i64)) as usize;
            let block = self.columns[index][row as usize];
            let color = match block {
                Block::Air => None,
                Block::Gem => art::sprite(art::GEM, u, v),
                Block::Chest(_) => art::sprite(art::CHEST, u, v),
                _ => Some(art::terrain(block, wx, wy as usize, self.game.seed)),
            };
            if let Some(color) = color {
                return color;
            }
        }
        self.sky(x, y)
    }
}

pub fn display_view(game: &WorldContent, size: (u16, u16)) -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    render(&mut out, game, size)?;
    out.flush()
}

fn render(out: &mut impl Write, game: &WorldContent, size: (u16, u16)) -> io::Result<()> {
    let (width, rows) = (size.0 as usize, size.1 as usize);
    if !fits(size) {
        return write!(
            out,
            "\x1b[2J\x1b[H{:.width$}",
            "Resize to 48 x 20 or larger. Q quits."
        );
    }
    let view = View::new(game, width, (rows - 3) * 2);
    let p = &game.player;
    let mut title = format!(
        "{}/{} {}  Chests {}/{}  Gems {}/{}  Gold {}",
        game.stage + 1,
        STAGES.len(),
        STAGES[game.stage],
        p.opened.len(),
        CHESTS,
        p.gems.len(),
        GEMS,
        game.bank + p.gold
    );
    if width >= 72 {
        title.push_str(&format!("  Seed {}", game.seed));
    }
    write!(out, "\x1b[H\x1b[0m{title:^width$}")?;
    for y in (0..view.height).step_by(2) {
        write!(out, "\x1b[{};1H", y / 2 + 2)?;
        let mut last = None;
        for x in 0..width {
            let pair = (view.pixel(x, y), view.pixel(x, y + 1));
            if last != Some(pair) {
                let ((r, g, b), (br, bg, bb)) = pair;
                write!(out, "\x1b[38;2;{r};{g};{b};48;2;{br};{bg};{bb}m")?;
                last = Some(pair);
            }
            write!(out, "▀")?;
        }
    }
    let status = if game.won() && game.stage + 1 == STAGES.len() {
        "EXPEDITION COMPLETE!  R Retry  N New  Q Quit"
    } else if game.won() {
        "CLEAR!  Enter Next  R Retry  N New  Q Quit"
    } else if game.paused {
        "PAUSED    P Resume    R Restart    Q Quit"
    } else if game.nearby_chest().is_some() {
        "A/D Move  Space Jump  [E OPEN]  P Pause  Q Quit"
    } else {
        "A/D Move  Space Jump  E Loot  P Pause  Q Quit"
    };
    let distance = p.x - (WIDTH / 2) as i64;
    let needed = game.stage.saturating_sub(p.gems.len());
    let hint = if game.won() || game.paused {
        format!("Seed {}   Jumps {}", game.seed, p.jumps)
    } else {
        format!(
            "X {distance:+}   Gems needed: {needed}   Jumps {}   R Retry",
            p.jumps
        )
    };
    write!(
        out,
        "\x1b[0m\x1b[{};1H{status:^width$}\x1b[{rows};1H{hint:^width$.width$}",
        rows - 1
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::KeyCode;

    #[test]
    fn resize_fills_every_cell_outside_the_three_hud_rows() {
        let game = WorldContent::new(u64::MAX);
        for size in [(80, 24), (47, 20), (48, 19), (48, 20), (145, 43), (601, 71)] {
            let mut bytes = Vec::new();
            render(&mut bytes, &game, size).unwrap();
            let frame = String::from_utf8(bytes).unwrap();
            if size.0 < 48 || size.1 < 20 {
                assert!(frame.contains("Resize"));
            } else {
                assert_eq!(
                    frame.matches('▀').count(),
                    usize::from(size.0) * usize::from(size.1 - 3)
                );
                assert!(frame.ends_with(' '));
                assert!(frame.contains("X +0"));
            }
        }
    }

    #[test]
    fn explorer_stays_visible_when_jumping_across_negative_chunks() {
        let mut game = WorldContent::new(10);
        for _ in 0..50 {
            game.input(KeyCode::Up);
            game.input(KeyCode::Left);
            loop {
                let view = View::new(&game, 49, 34);
                let head = (game.player.y * TILE) as i32 - view.top;
                assert!((0..=26).contains(&head));
                assert_eq!(view.pixel(24, head as usize), (241, 53, 65));
                if !game.fall() {
                    break;
                }
            }
        }
        assert_eq!(game.player.x, -41);
    }
}
