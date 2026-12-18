use crate::player::Player;

pub const WIDTH: usize = 18;
pub const HEIGHT: usize = 10;
pub const CHESTS: usize = 3;
pub const STAGES: [&str; 3] = ["Moonrise", "Aurora", "Dawn"];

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
    pub state: [[Block; WIDTH]; HEIGHT],
    pub player: Player,
    pub paused: bool,
}

impl WorldContent {
    pub fn new(seed: u64) -> Self {
        Self::level(seed, 0, 0)
    }

    pub fn level(seed: u64, stage: usize, bank: u64) -> Self {
        let map_seed = seed.wrapping_add(stage as u64);
        let mut state = [[Block::Air; WIDTH]; HEIGHT];
        let mut player = Player {
            x: WIDTH / 2,
            ..Player::default()
        };
        let mut ground = 6;
        for x in 0..WIDTH {
            let step = (hash(x, ground, map_seed) as u32 % 3) as isize - 1;
            ground = ground.saturating_add_signed(step).clamp(3, HEIGHT - 2);
            state[ground][x] = Block::Grass;
            let depth = 1 + hash(x, 1, map_seed) as usize % 2;
            for (i, row) in state.iter_mut().skip(ground + 1).enumerate() {
                row[x] = if i < depth { Block::Dirt } else { Block::Stone };
            }
            if x == player.x {
                player.y = ground - 1;
            }
            // One cache per stretch, away from the starting position.
            let stretch = WIDTH / CHESTS;
            if x % stretch == (hash(x / stretch, 0, map_seed) % 3) as usize {
                state[ground - 1][x] = Block::Chest(10 + hash(x, 2, map_seed) % 41);
            }
            if x % stretch == 4 {
                state[ground - 3][x] = Block::Gem;
            }
        }
        Self {
            seed,
            stage,
            bank,
            state,
            player,
            paused: false,
        }
    }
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
