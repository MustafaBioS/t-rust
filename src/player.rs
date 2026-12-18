#[cfg(test)]
use crate::generator::SPAWN;
use crate::generator::{Block, HEIGHT, STAGES, WorldContent};
use crossterm::event::KeyCode;

// Fixed-point coordinates. Velocities are measured in units per tick.
pub const UNIT: i64 = 240;
pub const HZ: i64 = 60;
const SPEED: i64 = 3 * UNIT / HZ;
const LEAF_PERIOD: u64 = 18 * HZ as u64;
pub const LEAF_DURATION: u64 = 3 * HZ as u64;
// How long the stage name shows after arriving.
const STAGE_CARD: u64 = 3 * HZ as u64;

#[derive(Default)]
pub struct Player {
    pub x: i64,
    pub y: i64,
    pub vx: i64,
    pub vy: i64,
    pub camera_x: i64,
    pub camera_y: i64,
    pub facing_left: bool,
}

impl Player {
    pub fn column(&self) -> i64 {
        (self.x + UNIT / 2).div_euclid(UNIT)
    }

    fn track_camera(&mut self) {
        self.camera_x = self.camera_x.clamp(self.x - UNIT, self.x + UNIT);
        // Keep the horizon steady through a two-tile jump, then ease into landings.
        if self.vy == 0 {
            self.camera_y += (self.y - self.camera_y).clamp(-20, 20);
        }
        self.camera_y = self.camera_y.clamp(self.y - UNIT / 2, self.y + 2 * UNIT);
    }
}

impl WorldContent {
    pub fn leaf_age(&self) -> Option<u64> {
        (self.frame % LEAF_PERIOD).checked_sub(LEAF_PERIOD - LEAF_DURATION)
    }

    // Only the central half of the sprite is solid. Check both feet at ledges.
    fn floor(&self, x: i64) -> i64 {
        let left = (x + UNIT / 4).div_euclid(UNIT);
        let right = (x + 3 * UNIT / 4 - 1).div_euclid(UNIT);
        let ground = (1..HEIGHT)
            .find(|&y| (left..=right).any(|col| self.block(col, y) == Block::Grass))
            .unwrap();
        (ground as i64 - 1) * UNIT
    }

    pub fn tick(&mut self, direction: i64) -> bool {
        if self.paused {
            return false;
        }
        self.frame = self.frame.wrapping_add(1);
        let before = self.player.column();
        if self.leaf_age() == Some(0) {
            self.leaf_group = (before - 1).div_euclid(6);
        }
        let Player {
            x,
            y,
            vx,
            vy,
            camera_y,
            ..
        } = self.player;
        let speed = vx + (direction * SPEED - vx).clamp(-3, 3);
        let mut floor = self.floor(x + speed);
        if y > floor {
            self.player.vx = 0;
            floor = self.floor(x);
        } else if speed != 0 {
            self.player.vx = speed;
            self.player.x += speed;
            self.player.facing_left = speed < 0;
            if self.player.column() != before {
                self.follow(self.player.column());
            }
        } else {
            self.player.vx = 0;
        }
        let p = &mut self.player;
        p.vy = (vy + 2).min(48);
        p.y = (y + p.vy).clamp(0, floor);
        if p.y == floor {
            p.vy = 0;
        }
        p.track_camera();
        if self.dialogue.is_some() && !self.nearby_villager() && !self.near(self.chest()) {
            self.dialogue = None;
        }
        let p = &self.player;
        x != p.x
            || y != p.y
            || vx != p.vx
            || vy != p.vy
            || camera_y != p.camera_y
            || self.frame.is_multiple_of(6)
    }

    // Within one tile sideways and roughly level with the player.
    fn near(&self, col: i64) -> bool {
        (self.player.column() - col).abs() <= 1
            && (self.floor(col * UNIT) - self.player.y).abs() <= UNIT
    }

    pub fn nearby_chest(&self) -> bool {
        !self.unlocked && self.near(self.chest())
    }

    pub fn nearby_villager(&self) -> bool {
        self.near(self.villager())
    }

    pub fn showing_stage_name(&self) -> bool {
        self.frame < STAGE_CARD
    }

    fn speak(&self) -> [&'static str; 3] {
        let name = ["Old Mira", "Tobin", "Wren"][self.stage];
        if self.unlocked {
            return [
                name,
                "Safe travels, explorer.",
                "Go on whenever you're ready.",
            ];
        }
        if self.has_key {
            return [
                name,
                "The chest is past the houses.",
                "Mind the lid, it sticks.",
            ];
        }
        match self.stage {
            0 => [
                name,
                "Out walking by moonlight?",
                "Here, our chest key. Go see.",
            ],
            1 => [
                name,
                "The sky sings tonight.",
                "Take the key. Dawn waits inside.",
            ],
            _ => [name, "Almost morning, traveler.", "This last key is yours."],
        }
    }

    pub fn input(&mut self, key: KeyCode) {
        let last = self.stage + 1 == STAGES.len();
        match key {
            KeyCode::Char('r') => *self = Self::level(self.seed, self.stage),
            KeyCode::Esc | KeyCode::Char('p') => self.paused = !self.paused,
            _ if self.paused => (),
            // The chest only unlocks the next stage. The player travels when ready.
            KeyCode::Enter if self.unlocked && !last => {
                *self = Self::level(self.seed, self.stage + 1);
            }
            KeyCode::Char('n') if self.unlocked && last => *self = Self::new(rand::random()),
            KeyCode::Up | KeyCode::Char(' ')
                if self.player.vy == 0 && self.player.y == self.floor(self.player.x) =>
            {
                self.player.vy = -45
            }
            KeyCode::Char('e') if self.dialogue.is_some() => self.dialogue = None,
            KeyCode::Char('e') if self.nearby_villager() => {
                self.dialogue = Some(self.speak());
                self.has_key = true;
            }
            KeyCode::Char('e') if self.nearby_chest() && !self.has_key => {
                self.dialogue = Some(["", "Locked tight.", "Someone in the village has a key."]);
            }
            KeyCode::Char('e') if self.nearby_chest() => {
                self.unlocked = true;
                self.unlocked_at = self.frame;
                self.dialogue = Some(match self.stage {
                    0 => ["", "Inside: a map to Aurora.", "Travel whenever you like."],
                    1 => ["", "Inside: a map to Dawn.", "Travel whenever you like."],
                    _ => [
                        "",
                        "The last chest is open.",
                        "Your expedition is complete!",
                    ],
                });
            }
            _ => (),
        }
    }
    #[cfg(test)]
    pub fn jump_one_tile(&mut self, direction: i64) {
        self.input(KeyCode::Up);
        for t in 0..56 {
            self.tick(if (8..28).contains(&t) { direction } else { 0 });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use KeyCode::*;

    #[test]
    fn uphill_requires_jump_and_pause_freezes_flight() {
        let mut game = WorldContent::new(0);
        for _ in 0..30 {
            game.tick(1);
        }
        assert_eq!(game.player.column(), 9);
        game.input(Up);
        game.tick(0);
        game.input(Up);
        assert_eq!(game.player.vy, -43);
        let y = game.player.y;
        game.input(Esc);
        assert!(!game.tick(-1));
        assert_eq!(game.player.y, y);
        game.input(Char('p'));
        for t in 0..55 {
            game.tick(if (8..28).contains(&t) { 1 } else { 0 });
        }
        assert_eq!((game.player.column(), game.player.y), (10, 6 * UNIT));
    }

    #[test]
    fn jump_and_fall_pass_through_partial_tiles() {
        let mut game = WorldContent::new(10);
        let ground = game.player.y;
        game.input(Up);
        assert_eq!(game.player.y, ground);
        for t in 1..=44 {
            let before = game.player.y;
            game.tick(0);
            let delta = game.player.y - before;
            assert!(delta.abs() < UNIT / 4);
            assert_eq!(delta < 0, t <= 22);
            if t == 22 {
                assert!((ground - game.player.y - 2 * UNIT).abs() < 10);
            }
        }
        assert_eq!((game.player.y, game.player.vy), (ground, 0));
    }

    fn walk_to(game: &mut WorldContent, col: i64) {
        while game.player.column() != col {
            game.jump_one_tile((col - game.player.column()).signum());
        }
    }

    #[test]
    fn villager_key_opens_chest_and_travel_waits_for_enter() {
        for seed in (0..64).chain([u64::MAX]) {
            let mut game = WorldContent::new(seed);
            for stage in 0..3 {
                assert_eq!((game.stage, game.seed), (stage, seed));
                assert!(game.showing_stage_name());
                // Enter and E do nothing before the quest.
                game.input(Enter);
                game.input(Char('e'));
                assert_eq!(
                    (game.stage, game.has_key, game.unlocked),
                    (stage, false, false)
                );
                // The chest is locked until the villager hands over the key.
                let chest = game.chest();
                walk_to(&mut game, chest);
                assert!(game.nearby_chest());
                game.input(Char('e'));
                assert!(!game.unlocked && game.dialogue.unwrap()[1] == "Locked tight.");
                let villager = game.villager();
                walk_to(&mut game, villager);
                assert!(game.dialogue.is_none(), "walking away closes the box");
                game.input(Char('e'));
                assert!(game.has_key && game.dialogue.is_some());
                game.input(Char('e'));
                assert!(game.dialogue.is_none());
                let chest = game.chest();
                walk_to(&mut game, chest);
                game.input(Char('e'));
                assert!(game.unlocked);
                // Opening never moves the player; the stage stays explorable.
                let x = game.player.x;
                for _ in 0..30 {
                    game.tick(-1);
                }
                assert!(game.player.x < x);
                assert_eq!(game.stage, stage);
                walk_to(&mut game, SPAWN);
                assert_eq!(game.stage, stage);
                game.input(Enter);
            }
            assert_eq!(game.stage, 2);
            game.input(Char('n'));
            assert_eq!((game.stage, game.unlocked, game.has_key), (0, false, false));
        }
    }
}
