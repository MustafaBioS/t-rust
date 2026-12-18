use crate::generator::{Block, CHESTS, STAGES, WorldContent};
use crossterm::event::KeyCode;

#[derive(Default)]
pub struct Player {
    pub x: i64,
    pub y: usize,
    pub gold: u64,
    pub gems: Vec<i64>,
    pub opened: Vec<i64>,
    pub jumps: u64,
}

impl WorldContent {
    pub fn won(&self) -> bool {
        self.player.opened.len() == CHESTS && self.player.gems.len() >= self.stage
    }

    fn clear(&self, x: i64, y: usize) -> bool {
        matches!(self.block(x, y), Block::Air | Block::Chest(_) | Block::Gem)
    }

    fn collect_gem(&mut self) {
        if self.block(self.player.x, self.player.y) == Block::Gem {
            self.player.gems.push(self.player.x);
            self.player.gold += 25;
        }
    }

    pub fn fall(&mut self) -> bool {
        if self.paused || self.won() || !self.clear(self.player.x, self.player.y + 1) {
            return false;
        }
        self.player.y += 1;
        self.collect_gem();
        true
    }

    pub fn nearby_chest(&self) -> Option<(i64, u64)> {
        let Player { x, y, .. } = self.player;
        for row in y.saturating_sub(1)..=y + 1 {
            for col in x - 1..=x + 1 {
                if let Block::Chest(gold) = self.block(col, row) {
                    return Some((col, gold));
                }
            }
        }
        None
    }

    pub fn input(&mut self, key: KeyCode) {
        let Player { x, y, .. } = self.player;
        match key {
            KeyCode::Char('r') => *self = Self::level(self.seed, self.stage, self.bank),
            KeyCode::Enter if self.won() && self.stage + 1 < STAGES.len() => {
                *self = Self::level(self.seed, self.stage + 1, self.bank + self.player.gold);
            }
            KeyCode::Char('n') if self.won() => *self = Self::new(rand::random()),
            _ if self.won() => (),
            KeyCode::Esc | KeyCode::Char('p') => self.paused = !self.paused,
            _ if self.paused => (),
            KeyCode::Left | KeyCode::Char('a') if self.clear(x - 1, y) => self.walk(x - 1),
            KeyCode::Right | KeyCode::Char('d') if self.clear(x + 1, y) => self.walk(x + 1),
            KeyCode::Up | KeyCode::Char(' ') if !self.clear(x, y + 1) => {
                self.player.y = y.saturating_sub(2);
                self.player.jumps += 1;
            }
            KeyCode::Char('e') => {
                if let Some((col, gold)) = self.nearby_chest() {
                    self.player.gold += gold;
                    self.player.opened.push(col);
                }
            }
            _ => (),
        }
        self.collect_gem();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use KeyCode::*;

    #[test]
    fn uphill_requires_jump_and_pause_freezes_flight() {
        let mut game = WorldContent::new(0);
        game.input(Right);
        assert_eq!((game.player.x, game.player.y), (9, 7));
        game.input(Up);
        game.input(Up);
        assert_eq!(game.player.jumps, 1);
        game.input(Esc);
        game.input(Left);
        assert!(!game.fall());
        assert_eq!((game.player.x, game.player.y), (9, 5));
        game.input(Char('p'));
        game.input(Right);
        assert!(game.fall());
        assert!(!game.fall());
        assert_eq!((game.player.x, game.player.y), (10, 6));
    }

    #[test]
    fn loot_only_once_and_restore_on_retry() {
        let mut game = WorldContent::new(10);
        let original = game.block(7, 7);
        game.input(Char('e'));
        assert_eq!(game.player.gold, 0);
        game.input(Left);
        game.input(Char('e'));
        let gold = game.player.gold;
        assert!((10..=50).contains(&gold));
        assert_eq!(game.block(7, 7), Block::Air);
        game.input(Char('e'));
        assert_eq!(game.player.gold, gold);
        game.input(Char('r'));
        assert_eq!(game.block(7, 7), original);
        assert_eq!((game.player.gold, game.player.opened.len()), (0, 0));
    }

    #[test]
    fn gem_pays_once_and_retry_keeps_only_banked_gold() {
        let mut game = WorldContent::level(9, 1, 91);
        game.input(Right);
        assert!(game.player.gems.is_empty());
        for _ in 0..2 {
            game.input(Up);
            while game.fall() {}
            assert_eq!((game.player.gems.len(), game.player.gold), (1, 25));
        }
        game.input(Char('r'));
        assert_eq!((game.stage, game.bank), (1, 91));
        assert_eq!((game.player.gems.len(), game.player.gold), (0, 0));
        assert_eq!(game.block(10, 5), Block::Gem);
    }

    #[test]
    fn last_gem_can_finish_dawn_after_all_chests() {
        let mut game = WorldContent::level(8, 2, 100);
        game.player.opened = vec![1, 7, 14];
        game.player.gems = vec![4];
        assert!(!game.won());
        game.input(Right);
        game.input(Up);
        assert!(game.won());
        game.input(Enter);
        assert_eq!(game.stage, 2);
        assert!(!game.fall());
        game.input(Char('n'));
        assert_eq!((game.stage, game.bank, game.player.gold), (0, 0, 0));
    }

    #[test]
    fn can_finish_generated_expeditions_using_only_game_controls() {
        for seed in (0..512).chain([u64::MAX]) {
            let mut game = WorldContent::new(seed);
            let mut bank = 0;
            for stage in 0..3 {
                game.input(Enter);
                assert_eq!((game.stage, game.bank, game.seed), (stage, bank, seed));
                assert_eq!(
                    (
                        game.player.gems.len(),
                        game.player.opened.len(),
                        game.player.gold
                    ),
                    (0, 0, 0)
                );
                let key = if seed % 2 == 0 { Left } else { Right };
                for _ in 0..36 {
                    game.input(Up);
                    game.input(key);
                    while game.fall() {}
                    game.input(Char('e'));
                }
                assert!(game.won(), "seed {seed}, stage {stage}");
                assert!(game.player.gems.len() >= stage);
                assert_eq!(game.player.opened.len(), CHESTS);
                bank += game.player.gold;
                game.input(Enter);
            }
        }
    }
}
