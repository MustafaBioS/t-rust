use super::{Block, Rgb, TILE, View};
use crate::generator::{VILLAGE, hash};

// Shadow, midtone, sunlit foliage and loose leaves for each expedition stage.
const PALETTES: [[Rgb; 4]; 3] = [
    [
        (25, 55, 81),
        (28, 102, 108),
        (51, 154, 133),
        (177, 237, 138),
    ],
    [
        (57, 35, 91),
        (117, 58, 124),
        (185, 91, 147),
        (255, 183, 194),
    ],
    [
        (115, 48, 76),
        (178, 71, 66),
        (230, 125, 60),
        (255, 216, 105),
    ],
];

impl View<'_> {
    pub(super) fn paint_grove(&mut self, start: i64) {
        let palette = PALETTES[self.game.stage];
        for (i, column) in self.columns.iter().enumerate() {
            let tile = start + i as i64;
            let seed = hash(tile.div_euclid(6) as usize, self.game.stage, self.game.seed);
            // Leave the village clearing free of trees.
            if tile.rem_euclid(6) != 3 + 2 * (seed % 2) as i64
                || (tile - self.game.village).abs() <= VILLAGE + 1
            {
                continue;
            }
            let root = (tile * TILE as i64 - self.left) as i32 + 4;
            let base = column.iter().position(|&b| b == Block::Grass).unwrap() as i32 * TILE as i32
                - self.top;
            let height = 17 + (seed % 9) as i32;
            let mut dot = |dx: i32, dy: i32, color| {
                let x = (root + dx) as usize;
                let y = (base + dy) as usize;
                if x < self.width && y < self.height {
                    self.scenery[y * self.width + x] = Some(color);
                }
            };
            for h in 1..=height {
                let radius = if h <= 2 { 4 - h } else { 1 };
                for dx in -radius..=radius {
                    dot(dx, -h, if dx < 0 { (114, 69, 70) } else { (62, 38, 63) });
                }
                if (height - 10..height - 3).contains(&h) {
                    let branch = h - (height - 10);
                    dot(-branch, -h, (62, 38, 63));
                    dot(branch, -h - 2, (62, 38, 63));
                }
            }
            for (cx, cy, r) in [(-6, 1, 5), (5, 0, 6), (0, -4, 7), (0, 2, 5)] {
                for dy in -r..=r {
                    for dx in -r..=r {
                        let fleck = hash((cx + dx) as usize, (cy + dy) as usize, seed);
                        if dx * dx + dy * dy > r * r + (fleck % 7) as i32 - 3 {
                            continue;
                        }
                        let shade = if dy > r / 2 || fleck.is_multiple_of(9) {
                            0
                        } else if dy < -r / 2 || fleck.is_multiple_of(6) {
                            2
                        } else {
                            1
                        };
                        dot(cx + dx, cy + dy - height, palette[shade]);
                    }
                }
            }
            if let Some(age) = self.game.leaf_age()
                && tile.div_euclid(6) == self.game.leaf_group
            {
                let age = age as i32;
                let side = if seed.is_multiple_of(2) { 1 } else { -1 };
                let dx = side * (6 + (3.5 * (age as f32 * 0.056).sin()) as i32) + age / 35;
                let dy = 4 - height + age * (height - 4) / crate::player::LEAF_DURATION as i32;
                dot(dx, dy, palette[3]);
                dot(dx + side, dy - (age / 20) % 2, palette[2]);
            }
        }
    }

    // Three cottages with lit windows, drawn behind the villager and the chest.
    pub(super) fn paint_village(&mut self, start: i64) {
        const WALL: [Rgb; 2] = [(204, 170, 136), (150, 112, 104)];
        const ROOF: [Rgb; 2] = [(168, 64, 70), (112, 40, 62)];
        const DOOR: Rgb = (74, 42, 52);
        const WINDOW: Rgb = (255, 214, 120);
        for (n, offset) in [-3, 0, 3].into_iter().enumerate() {
            let tile = self.game.village + offset;
            let Some(column) = self.columns.get((tile - start) as usize) else {
                continue;
            };
            let root = (tile * TILE as i64 - self.left) as i32 + 4;
            let base = column.iter().position(|&b| b == Block::Grass).unwrap() as i32 * TILE as i32
                - self.top;
            let walls = 7 + n as i32 % 2 * 2;
            let mut dot = |dx: i32, dy: i32, color| {
                let x = (root + dx) as usize;
                let y = (base + dy) as usize;
                if x < self.width && y < self.height {
                    self.scenery[y * self.width + x] = Some(color);
                }
            };
            for dy in 1..=walls {
                for dx in -6..=6 {
                    dot(dx, -dy, WALL[usize::from(dx > 3)]);
                }
            }
            for dy in 1..=4 {
                dot(0, -dy, DOOR);
                dot(-1, -dy, DOOR);
            }
            for dx in [-4, 3] {
                for dy in [walls - 3, walls - 4] {
                    dot(dx, -dy, WINDOW);
                    dot(dx + 1, -dy, WINDOW);
                }
            }
            for r in 0..8 {
                for dx in -(8 - r)..=(8 - r) {
                    dot(dx, -walls - 1 - r, ROOF[usize::from(dx > 0)]);
                }
            }
            if n == 1 {
                for dy in walls + 3..walls + 8 {
                    dot(4, -dy, WALL[1]);
                    dot(5, -dy, WALL[1]);
                }
            }
        }
    }
}
