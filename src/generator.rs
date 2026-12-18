use crate::player::{Player, UNIT};

pub const WIDTH: usize = 18;
pub const HEIGHT: usize = 10;
pub const STAGES: [&str; 3] = ["Moonrise", "Aurora", "Dawn"];
pub const SPAWN: i64 = (WIDTH / 2) as i64;
// Half-width of the flat ground the houses stand on.
pub const VILLAGE: i64 = 4;
type Chunk = [[Block; WIDTH]; HEIGHT];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Block {
    Air,
    Grass,
    Dirt,
    Stone,
    Chest,
}

pub struct WorldContent {
    pub seed: u64,
    pub stage: usize,
    pub village: i64,
    village_ground: usize,
    pub has_key: bool,
    pub unlocked: bool,
    pub unlocked_at: u64,
    pub dialogue: Option<[&'static str; 3]>,
    center: i64,
    chunks: [Chunk; 3],
    pub player: Player,
    pub paused: bool,
    pub frame: u64,
    pub leaf_group: i64,
}

impl WorldContent {
    pub fn new(seed: u64) -> Self {
        Self::level(seed, 0)
    }

    pub fn level(seed: u64, stage: usize) -> Self {
        let map_seed = seed.wrapping_add(stage as u64);
        let chunks = [-1, 0, 1].map(|index| generate_chunk(map_seed, index));
        let spawn = WIDTH / 2;
        let x = spawn as i64 * UNIT;
        let y = (chunks[1]
            .iter()
            .position(|row| row[spawn] == Block::Grass)
            .unwrap() as i64
            - 1)
            * UNIT;
        let player = Player {
            x,
            y,
            camera_x: x,
            camera_y: y,
            ..Player::default()
        };
        // One village per stage, on a seeded side, farther out each stage.
        let side = if hash(stage, 1, seed).is_multiple_of(2) {
            1
        } else {
            -1
        };
        let village = SPAWN + side * (14 + 8 * stage as i64 + (hash(stage, 0, seed) % 5) as i64);
        let col = village.rem_euclid(WIDTH as i64) as usize;
        let village_ground = generate_chunk(map_seed, village.div_euclid(WIDTH as i64))
            .iter()
            .position(|row| row[col] == Block::Grass)
            .unwrap();
        Self {
            seed,
            stage,
            village,
            village_ground,
            has_key: false,
            unlocked: false,
            unlocked_at: 0,
            dialogue: None,
            center: 0,
            chunks,
            player,
            paused: false,
            frame: 0,
            leaf_group: 0,
        }
    }

    pub fn follow(&mut self, x: i64) {
        let index = x.div_euclid(WIDTH as i64);
        let seed = self.seed.wrapping_add(self.stage as u64);
        if index < self.center {
            self.chunks.rotate_right(1);
            self.chunks[0] = generate_chunk(seed, index - 1);
        } else if index > self.center {
            self.chunks.rotate_left(1);
            self.chunks[2] = generate_chunk(seed, index + 1);
        }
        self.center = index;
    }

    pub fn block(&self, x: i64, y: usize) -> Block {
        let index = x.div_euclid(WIDTH as i64) - self.center + 1;
        let col = x.rem_euclid(WIDTH as i64) as usize;
        let chunk = &self.chunks[index as usize];
        self.shape(x, std::array::from_fn(|row| chunk[row][col]))[y]
    }

    // Wide terminals can see beyond the three chunks kept for gameplay.
    pub fn columns(&self, start: i64, count: usize) -> Vec<[Block; HEIGHT]> {
        let mut columns = Vec::with_capacity(count);
        while columns.len() < count {
            let x = start + columns.len() as i64;
            let index = x.div_euclid(WIDTH as i64);
            let extra;
            let chunk = match self.chunks.get((index - self.center + 1) as usize) {
                Some(chunk) => chunk,
                None => {
                    extra = generate_chunk(self.seed.wrapping_add(self.stage as u64), index);
                    &extra
                }
            };
            let first = x.rem_euclid(WIDTH as i64) as usize;
            let take = (WIDTH - first).min(count - columns.len());
            for offset in 0..take {
                let column = std::array::from_fn(|y| chunk[y][first + offset]);
                columns.push(self.shape(x + offset as i64, column));
            }
        }
        columns
    }

    fn side(&self) -> i64 {
        (self.village - SPAWN).signum()
    }

    // The villager waits on the near side of the houses, the chest on the far side.
    pub fn villager(&self) -> i64 {
        self.village - 2 * self.side()
    }

    pub fn chest(&self) -> i64 {
        self.village + 2 * self.side()
    }

    // Level the village, then ease back to the generated terrain one tile per column,
    // so every slope stays climbable.
    fn shape(&self, x: i64, mut column: [Block; HEIGHT]) -> [Block; HEIGHT] {
        let slack = ((x - self.village).abs() - VILLAGE).max(0) as usize;
        let ground = column.iter().position(|&b| b == Block::Grass).unwrap();
        let level = ground.clamp(
            self.village_ground.saturating_sub(slack),
            self.village_ground + slack,
        );
        if level != ground {
            let depth = column.iter().filter(|&&b| b == Block::Dirt).count();
            for (y, block) in column.iter_mut().enumerate() {
                *block = match y {
                    _ if y < level => Block::Air,
                    _ if y == level => Block::Grass,
                    _ if y <= level + depth => Block::Dirt,
                    _ => Block::Stone,
                };
            }
        }
        // An opened chest is emptied and taken away.
        if x == self.chest() && !self.unlocked {
            column[level - 1] = Block::Chest;
        }
        column
    }
}

fn generate_chunk(seed: u64, index: i64) -> Chunk {
    let map_seed = seed ^ (index as u64).wrapping_mul(0xD6E8FEB86659FD93);
    let mut state = [[Block::Air; WIDTH]; HEIGHT];
    let mut ground = 6;
    for x in 0..WIDTH {
        let step = (hash(x, ground, map_seed) as u32 % 3) as isize - 1;
        ground = ground.saturating_add_signed(step).clamp(3, HEIGHT - 2);
        // Return to height six at the seam without changing by more than one per tile.
        let remaining = WIDTH - 1 - x;
        ground = ground.clamp(6usize.saturating_sub(remaining), 6 + remaining);
        state[ground][x] = Block::Grass;
        let depth = 1 + hash(x, 1, map_seed) as usize % 2;
        for (i, row) in state.iter_mut().skip(ground + 1).enumerate() {
            row[x] = if i < depth { Block::Dirt } else { Block::Stone };
        }
    }
    state
}

pub fn hash(x: usize, y: usize, seed: u64) -> u64 {
    let mut h = seed
        ^ (x as u64).wrapping_mul(0x9E3779B97F4A7C15)
        ^ (y as u64).wrapping_mul(0xC2B2AE3D27D4EB4F);
    h ^= h >> 33;
    h = h.wrapping_mul(0xFF51AFD7ED558CCD);
    h ^= h >> 33;
    h
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::KeyCode::{self, Left, Right};

    #[test]
    fn chunks_depend_on_seed_and_signed_index_not_visit_order() {
        let west = generate_chunk(42, -12345);
        let east = generate_chunk(42, 12345);
        assert_ne!(west, east);
        assert_ne!(west, generate_chunk(43, -12345));
        assert_eq!(east, generate_chunk(42, 12345));
        assert_eq!(west, generate_chunk(42, -12345));
    }

    fn travel(game: &mut WorldContent, direction: KeyCode, steps: usize) {
        for _ in 0..steps {
            let before = game.player.column();
            game.jump_one_tile(if direction == Left { -1 } else { 1 });
            let x = game.player.column();
            assert_eq!(x, before + if direction == Left { -1 } else { 1 });
            assert_eq!(
                game.block(x, (game.player.y / UNIT) as usize + 1),
                Block::Grass
            );
        }
    }

    #[test]
    fn long_walks_keep_only_the_current_chunk_and_neighbors() {
        let mut game = WorldContent::new(u64::MAX);
        let initial = game.chunks;
        for (direction, count, center) in
            [(Left, 1000, -1000), (Right, 2000, 1000), (Left, 1000, 0)]
        {
            travel(&mut game, direction, count * WIDTH);
            assert_eq!(game.center, center);
            assert_eq!(
                game.chunks,
                [center - 1, center, center + 1].map(|i| generate_chunk(u64::MAX, i))
            );
        }
        assert_eq!(game.chunks, initial);
    }

    #[test]
    fn each_stage_has_one_flat_reachable_village_with_its_chest() {
        for seed in (0..64).chain([u64::MAX]) {
            for stage in 0..3 {
                let game = WorldContent::level(seed, stage);
                let columns = game.columns(-80, 180);
                let ground: Vec<usize> = columns
                    .iter()
                    .map(|c| c.iter().position(|&b| b == Block::Grass).unwrap())
                    .collect();
                assert!(ground.windows(2).all(|w| w[0].abs_diff(w[1]) <= 1));
                let v = (game.village + 80) as usize;
                assert!(ground[v - 4..=v + 4].iter().all(|&g| g == ground[v]));
                let distance = (game.village - SPAWN).abs();
                assert!((14 + 8 * stage as i64..=18 + 8 * stage as i64).contains(&distance));
                let chests: Vec<i64> = (0..180)
                    .filter(|&i| columns[i].contains(&Block::Chest))
                    .map(|i| i as i64 - 80)
                    .collect();
                assert_eq!(chests, [game.chest()]);
                assert!(
                    (game.villager() - SPAWN).abs() < distance
                        && (game.chest() - SPAWN).abs() > distance
                );
                for x in -18..36 {
                    for (y, &block) in columns[(x + 80) as usize].iter().enumerate() {
                        assert_eq!(game.block(x, y), block);
                    }
                }
            }
        }
    }
}
