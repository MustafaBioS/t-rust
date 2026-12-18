use super::View;
use crate::generator::{Block, WorldContent, hash};

pub const TILE: usize = 8;
pub type Rgb = (u8, u8, u8);
type Sprite = [&'static [u8; TILE]; TILE];

// The explorer faces right: red cap with a brim, a yellow scarf at the neck, a blue tunic and dark boots.
// Below the cap nothing extends past the body on the back side, so no pose sprouts a tail.
const IDLE: &Sprite = &[
    b"..rrrr..",
    b".rRrrrrr",
    b"..ffkf..",
    b"..ffff..",
    b"..yyyy..",
    b"..bbbbf.",
    b"..b..b..",
    b"..k..k..",
];
const WALK: [&Sprite; 2] = [
    &[
        b"..rrrr..",
        b".rRrrrrr",
        b"..ffkf..",
        b"..ffff..",
        b"..yyyy..",
        b"..bbbbf.",
        b".bb..bb.",
        b".k....k.",
    ],
    &[
        b"..rrrr..",
        b".rRrrrrr",
        b"..ffkf..",
        b"..ffff..",
        b"..yyyy..",
        b"..bbbb..",
        b"...bb...",
        b"...kk...",
    ],
];
// Airborne poses differ from standing only in the legs.
const JUMP: &Sprite = &[
    b"..rrrr..",
    b".rRrrrrr",
    b"..ffkf..",
    b"..ffff..",
    b"..yyyy..",
    b"..bbbbf.",
    b"..bbbb..",
    b"...kk...",
];
const FALL: &Sprite = &[
    b"..rrrr..",
    b".rRrrrrr",
    b"..ffkf..",
    b"..ffff..",
    b"..yyyy..",
    b"..bbbbf.",
    b"..b..b..",
    b".k....k.",
];

pub fn explorer(game: &WorldContent, x: usize, y: usize) -> Option<Rgb> {
    let p = &game.player;
    let pose = if p.vy < 0 {
        JUMP
    } else if p.vy > 0 {
        FALL
    } else if p.vx != 0 {
        WALK[(game.frame / 8 % 2) as usize]
    } else {
        IDLE
    };
    sprite(pose, if p.facing_left { TILE - 1 - x } else { x }, y)
}

// A village elder in the explorer's style: green hood, white beard, brown robe, yellow belt.
pub const VILLAGER: &Sprite = &[
    b"..gggg..",
    b".gGggggg",
    b"..ffkf..",
    b"..fWWf..",
    b"..wwww..",
    b"..wyywf.",
    b"..wwww..",
    b"..k..k..",
];
pub const KEY: &Sprite = &[
    b"........",
    b"........",
    b".yy.....",
    b"y.yyyyyy",
    b".yy..y.y",
    b"........",
    b"........",
    b"........",
];

pub const CHEST: &Sprite = &[
    b"........",
    b".kyyyyk.",
    b"kyooooyk",
    b"kowwwwok",
    b"kyyWWyyk",
    b"kwoyyowk",
    b"kywwwwyk",
    b"kkkkkkkk",
];

pub fn sprite(sprite: &Sprite, x: usize, y: usize) -> Option<Rgb> {
    Some(match sprite[y][x] {
        b'.' => return None,
        b'r' => (241, 53, 65),
        b'R' => (255, 137, 92),
        b'f' => (255, 216, 162),
        b'y' => (255, 204, 55),
        b'o' => (222, 110, 29),
        b'w' => (129, 54, 27),
        b'W' => (255, 255, 225),
        b'b' => (58, 110, 222),
        b'g' => (62, 150, 88),
        b'G' => (132, 212, 118),
        _ => (25, 16, 43),
    })
}

pub fn terrain(block: Block, x: i64, y: usize, seed: u64) -> Rgb {
    let noise = hash(x as usize, y, seed);
    let v = y % TILE;
    if block == Block::Grass {
        let strand = hash(x as usize, y / TILE, seed) % 5;
        if v == 0 {
            return if strand == 0 {
                (205, 255, 146)
            } else {
                (116, 232, 143)
            };
        }
        if v <= 1 + strand as usize / 2 {
            return (37, 163, 117);
        }
        if v <= 2 + strand as usize / 2 {
            return (25, 84, 87);
        }
    }
    let shade = (hash(x.div_euclid(3) as usize, y / 2, seed) % 4) as u8 * 5;
    if block == Block::Stone {
        if noise.is_multiple_of(41) {
            return (104, 99, 140);
        }
        if (x + (y / 3) as i64 * 3).rem_euclid(7) == 0 || y.is_multiple_of(3) {
            return (31, 25, 54);
        }
        return (47 + shade, 41 + shade, 72 + shade);
    }
    match noise % 19 {
        0 => (160, 86, 78),
        1 | 2 => (65, 35, 61),
        _ => (95 + shade, 47 + shade, 69 + shade),
    }
}

impl View<'_> {
    pub(super) fn sky(&self, x: usize, y: usize) -> Rgb {
        let stage = self.game.stage;
        let h = (y * 100 / self.height) as u8;
        let px = x as i64 + self.left.div_euclid(4);
        let ridge = (px as f32 * 0.11).sin() * 8.0 + (px as f32 * 0.31).cos() * 3.0;
        if y as i32 > self.height as i32 / 2 + ridge as i32 {
            return [(64, 48, 105), (23, 61, 87), (151, 76, 112)][stage];
        }
        if stage != 1 {
            let cx = if stage == 0 {
                self.width * 4 / 5
            } else {
                self.width / 5
            };
            let dx = x as i64 - cx as i64;
            let dy = y as i64 - (self.height / 6) as i64;
            let radius = (self.height / 10).clamp(4, 11) as i64;
            if dx * dx + dy * dy <= radius * radius
                && (stage == 2 || (dx - radius / 2).pow(2) + (dy + 2).pow(2) > (radius - 1).pow(2))
            {
                return (255, 229, 157);
            }
        }
        if stage != 2 && hash(x, y, self.game.seed).is_multiple_of(107) {
            let phase = self.game.frame as f32 * 0.04 + (x + y) as f32;
            let glow = (30.0 * (1.0 + phase.sin())) as u8;
            return (169 + glow, 157 + glow, 195 + glow);
        }
        match stage {
            0 => (19 + h, 20 + h / 2, 60 + h),
            1 => {
                let arc = 22 + (12.0 * (x as f32 * 0.09).sin()) as i32;
                let light = 26u8.saturating_sub(h.abs_diff(arc as u8));
                (11 + h / 3, 30 + light * 6, 65 + light * 3)
            }
            _ => (87 + h.saturating_mul(2).min(168), 53 + h, 125 + h / 3),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_trails_behind_the_body_in_any_pose() {
        for pose in [IDLE, WALK[0], WALK[1], JUMP, FALL] {
            // Columns 0 and 1 are behind a right-facing explorer; only a striding leg may reach them.
            for row in &pose[2..6] {
                assert_eq!(&row[..2], b"..", "{}", String::from_utf8_lossy(&row[..]));
            }
        }
    }
}
