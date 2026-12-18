use crate::generator::{Block, CHESTS, GEMS, HEIGHT, STAGES, WIDTH, WorldContent, hash};
use std::io::{self, Write};

type Rgb = (u8, u8, u8);

fn pixel(game: &WorldContent, x: usize, y: usize) -> Rgb {
    let world_x = game.player.x + (x / 4) as i64 - (WIDTH / 2) as i64;
    let tile = (world_x, y / 4);
    let pos = (x % 4, y % 4);
    let noise = hash((world_x as usize).wrapping_mul(4) + pos.0, y, game.seed);
    let h = y as u8;
    let sky = match game.stage {
        0 => (24 + h * 3, 26 + h * 2, 68 + h * 3),
        1 => {
            let wave = (x as u8 % 24).abs_diff(12);
            let glow = 14u8.saturating_sub(h.abs_diff(6 + wave));
            (13 + h, 30 + glow * 10, 70 + glow * 5)
        }
        _ => (89 + h * 4, 50 + h * 3, 114 + h),
    };
    if tile == (game.player.x, game.player.y) {
        match pos {
            (1..=2, 0) | (_, 2) => return (255, 78, 69),
            (1..=2, 1) => return (255, 230, 169),
            (1..=2, 3) => return (24, 17, 44),
            _ => (),
        }
    }
    let shade = (noise % 3) as u8 * 8;
    match game.block(tile.0, tile.1) {
        Block::Air if game.stage == 2 && (x as i32 - 12).pow(2) + (y as i32 - 6).pow(2) <= 16 => {
            (255, 211, 134)
        }
        Block::Air
            if game.stage == 0
                && (x as i32 - 60).pow(2) + (y as i32 - 4).pow(2) <= 10
                && (x as i32 - 62).pow(2) + (y as i32 - 3).pow(2) > 8 =>
        {
            (255, 235, 166)
        }
        Block::Air if game.stage != 2 && noise.is_multiple_of(43) => (219, 200, 255),
        Block::Air => sky,
        Block::Gem => match pos {
            (0 | 3, 0 | 3) => sky,
            (1, 1) => (241, 255, 255),
            (_, 3) | (3, _) => (23, 115, 244),
            _ => (62, 241, 255),
        },
        Block::Chest(_) => match pos {
            (_, 0) => sky,
            (_, 1) | (1..=2, 2) => (255, 209, 58),
            (_, 2) => (67, 32, 43),
            _ => (208, 99, 25),
        },
        Block::Grass if pos.1 == 0 => (102, 239, 172),
        Block::Grass if pos.1 == 1 || (pos.1 == 2 && shade == 0) => (29, 137 + shade, 122),
        Block::Grass | Block::Dirt => (102 + shade, 53 + shade, 75 + shade),
        Block::Stone => (36 + shade, 32 + shade, 58 + shade),
    }
}

pub fn display_view(game: &WorldContent, fits: bool) -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    if !fits {
        write!(out, "\x1b[2J\x1b[HResize to 73 x 23 or larger. Q quits.")?;
        return out.flush();
    }
    let p = &game.player;
    let title = format!(
        "{}/{} {:8}  Chests {}/{}  Gems {}/{}  Gold {:3}  Seed {}",
        game.stage + 1,
        STAGES.len(),
        STAGES[game.stage],
        p.opened.len(),
        CHESTS,
        p.gems.len(),
        GEMS,
        game.bank + p.gold,
        game.seed
    );
    write!(out, "\x1b[H\x1b[0m{title:<72}\r\n")?;
    for y in (0..HEIGHT * 4).step_by(2) {
        for x in 0..WIDTH * 4 {
            let (r, g, b) = pixel(game, x, y);
            let (br, bg, bb) = pixel(game, x, y + 1);
            write!(out, "\x1b[38;2;{r};{g};{b};48;2;{br};{bg};{bb}m▀")?;
        }
        write!(out, "\x1b[0m\r\n")?;
    }
    let status = if game.won() && game.stage + 1 == STAGES.len() {
        format!(
            "EXPEDITION COMPLETE!  {} gold   R Retry stage   N New run   Q Quit",
            game.bank + p.gold
        )
    } else if game.won() {
        format!(
            "CLEAR!  {} jumps   Enter Next stage   R Replay   N New run   Q Quit",
            p.jumps
        )
    } else if game.paused {
        "PAUSED    P Resume    R Restart    Q Quit".into()
    } else {
        let loot = if game.nearby_chest().is_some() {
            "[E OPEN]"
        } else {
            " E Loot "
        };
        format!(
            "A/D Move  Space Jump  {loot}  P Pause  R Retry  Q Quit  Jumps {}",
            p.jumps
        )
    };
    let hint = if game.won() || game.paused {
        String::new()
    } else {
        let distance = p.x - (WIDTH / 2) as i64;
        let needed = game.stage.saturating_sub(p.gems.len());
        format!("X {distance:+}   /   Any 3 chests   /   Gems needed: {needed}   /   +25 per gem")
    };
    write!(out, "{status:^72}\r\n{hint:^72}\x1b[J")?;
    out.flush()
}
