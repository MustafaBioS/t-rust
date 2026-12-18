use crate::player::Player;

pub const WIDTH: usize = 18;
pub const HEIGHT: usize = 10;
pub const CHESTS: usize = 3;
pub const GEMS: usize = 3;
pub const STAGES: [&str; 3] = ["Moonrise", "Aurora", "Dawn"];
type Chunk = [[Block; WIDTH]; HEIGHT];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Block {
    Air,
    Grass,
    Dirt,
    Stone,
    Chest(u64),
    Gem,
}

pub struct WorldContent {
    pub seed: u64,
    pub stage: usize,
    pub bank: u64,
    center: i64,
    chunks: [Chunk; 3],
    pub player: Player,
    pub paused: bool,
}

impl WorldContent {
    pub fn new(seed: u64) -> Self {
        Self::level(seed, 0, 0)
    }

    pub fn level(seed: u64, stage: usize, bank: u64) -> Self {
        let map_seed = seed.wrapping_add(stage as u64);
        let chunks = [-1, 0, 1].map(|index| generate_chunk(map_seed, index));
        let spawn = WIDTH / 2;
        let player = Player {
            x: spawn as i64,
            y: chunks[1]
                .iter()
                .position(|row| row[spawn] == Block::Grass)
                .unwrap()
                - 1,
            ..Player::default()
        };
        Self {
            seed,
            stage,
            bank,
            center: 0,
            chunks,
            player,
            paused: false,
        }
    }

    pub fn walk(&mut self, x: i64) {
        self.player.x = x;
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
        self.visible(x, self.chunks[index as usize][y][col])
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
                columns.push(std::array::from_fn(|y| {
                    self.visible(x + offset as i64, chunk[y][first + offset])
                }));
            }
        }
        columns
    }

    fn visible(&self, x: i64, block: Block) -> Block {
        // One pickup per column. Only the six claimed coordinates survive eviction.
        match block {
            Block::Chest(_)
                if self.player.opened.len() == CHESTS || self.player.opened.contains(&x) =>
            {
                Block::Air
            }
            Block::Gem if self.player.gems.len() == GEMS || self.player.gems.contains(&x) => {
                Block::Air
            }
            tile => tile,
        }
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
        // One cache per stretch, away from the starting position.
        let stretch = WIDTH / CHESTS;
        if x % stretch == (hash(x / stretch, 0, map_seed) % 3) as usize {
            state[ground - 1][x] = Block::Chest(10 + hash(x, 2, map_seed) % 41);
        }
        if x % (WIDTH / GEMS) == 4 {
            state[ground - 3][x] = Block::Gem;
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
    use crossterm::event::KeyCode::{self, Char, Left, Right, Up};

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
            let before = game.player.x;
            game.input(Up);
            game.input(direction);
            while game.fall() {}
            let x = game.player.x;
            assert_eq!(x, before + if direction == Left { -1 } else { 1 });
            assert_eq!(game.block(x, game.player.y + 1), Block::Grass);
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
            assert_eq!(game.player.gems.len(), GEMS);
            assert_eq!(game.player.gold, 75);
        }
        assert_eq!(game.chunks, initial);
    }

    #[test]
    fn chest_across_negative_seam_stays_empty_after_eviction() {
        let mut game = WorldContent::new(0);
        travel(&mut game, Left, 10);
        assert_eq!(game.player.x, -1);
        assert_eq!(game.center, -1);
        assert_eq!(game.block(-1, 6), Block::Grass);
        assert!(matches!(game.block(0, 6), Block::Chest(_)));
        game.input(Char('e'));
        assert_eq!(game.player.opened, [0]);
        travel(&mut game, Left, WIDTH * 3);
        travel(&mut game, Right, WIDTH * 3);
        assert_eq!(game.block(0, 6), Block::Air);
        game.input(Char('e'));
        assert_eq!(game.player.opened, [0]);
    }
}
