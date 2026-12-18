mod draw;
mod generator;
mod menu;
mod player;

use crossterm::{
    cursor,
    event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    execute, terminal,
};
use generator::WorldContent;
use menu::{Action, Menu};
use std::{
    io::{self, Write, stdout},
    time::{Duration, Instant},
};

struct Terminal {
    enhanced: bool,
}

impl Drop for Terminal {
    fn drop(&mut self) {
        if self.enhanced {
            let _ = execute!(stdout(), event::PopKeyboardEnhancementFlags);
        }
        let _ = execute!(
            stdout(),
            event::DisableFocusChange,
            terminal::LeaveAlternateScreen,
            cursor::Show
        );
        let _ = terminal::disable_raw_mode();
    }
}

#[derive(Default)]
struct Movement {
    held: [bool; 4],
    taps: [u8; 2],
}

impl Movement {
    fn key(&mut self, code: KeyCode, kind: KeyEventKind, releases: bool) -> bool {
        let i = match code {
            KeyCode::Left => 0,
            KeyCode::Right => 1,
            KeyCode::Char('a') => 2,
            KeyCode::Char('d') => 3,
            _ => return false,
        };
        if kind == KeyEventKind::Release {
            self.held[i] = false;
        } else if !self.held[i] {
            // Preserve short taps between ticks. Legacy terminals refresh a short lease.
            self.held[i] = releases;
            self.taps = [0; 2];
            self.taps[i % 2] = if releases { 6 } else { 9 };
        }
        true
    }

    fn direction(&mut self) -> i64 {
        let down = |i: usize| self.held[i] || self.held[i + 2] || self.taps[i] > 0;
        let axis = i64::from(down(1)) - i64::from(down(0));
        for tap in &mut self.taps {
            *tap = tap.saturating_sub(1);
        }
        axis
    }
}

fn main() -> io::Result<()> {
    terminal::enable_raw_mode()?;
    let mut term = Terminal { enhanced: false };
    execute!(
        stdout(),
        terminal::EnterAlternateScreen,
        cursor::Hide,
        event::EnableFocusChange
    )?;
    if cfg!(unix) && terminal::supports_keyboard_enhancement().unwrap_or(false) {
        use event::KeyboardEnhancementFlags as Flags;
        execute!(
            stdout(),
            event::PushKeyboardEnhancementFlags(
                Flags::DISAMBIGUATE_ESCAPE_CODES
                    | Flags::REPORT_EVENT_TYPES
                    | Flags::REPORT_ALL_KEYS_AS_ESCAPE_CODES
            )
        )?;
        term.enhanced = true;
    }
    let mut menu = Some(Menu::default());
    let mut game = WorldContent::new(10);
    let mut movement = Movement::default();
    let mut screen = draw::Screen::default();
    let mut size = terminal::size()?;
    let mut redraw = true;
    let step = Duration::from_secs_f64(1.0 / player::HZ as f64);
    let mut next = Instant::now();
    loop {
        let now = Instant::now();
        if now >= next {
            // Catch up simulation without sending stale frames after a slow write.
            if now - next > Duration::from_millis(250) {
                next = now;
            }
            while next <= now {
                redraw |= draw::fits(size) && game.tick(movement.direction());
                next += step;
            }
            if redraw {
                let bytes = screen.render(&game, size, menu.as_ref())?;
                let mut out = stdout().lock();
                out.write_all(&bytes)?;
                out.flush()?;
                redraw = false;
            }
        }
        if !event::poll(next.saturating_duration_since(Instant::now()))? {
            continue;
        }
        match event::read()? {
            Event::Resize(w, h) => {
                size = (w, h);
                screen = draw::Screen::default();
                movement = Movement::default();
                redraw = true;
            }
            Event::FocusLost => movement = Movement::default(),
            Event::Key(key) => {
                let code = match key.code {
                    KeyCode::Char(c) => KeyCode::Char(c.to_ascii_lowercase()),
                    other => other,
                };
                if menu.is_none()
                    && draw::fits(size)
                    && !game.paused
                    && movement.key(code, key.kind, cfg!(windows) || term.enhanced)
                {
                    continue;
                }
                if key.kind != KeyEventKind::Press {
                    continue;
                }
                if code == KeyCode::Char('q')
                    || (code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL))
                {
                    return Ok(());
                }
                if !draw::fits(size) {
                    continue;
                }
                if let Some(m) = &mut menu {
                    match m.input(code) {
                        Action::Exit => return Ok(()),
                        Action::Start(seed) => {
                            game = WorldContent::new(seed);
                            menu = None;
                        }
                        Action::Stay => (),
                    }
                } else {
                    game.input(code);
                    if game.paused || matches!(code, KeyCode::Char('r' | 'n') | KeyCode::Enter) {
                        movement = Movement::default();
                    }
                }
                redraw = true;
            }
            _ => (),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use KeyEventKind::*;

    #[test]
    fn repeats_do_not_change_acceleration_or_speed() {
        for repeats in [0, 1, 100] {
            let mut keys = Movement::default();
            let mut game = WorldContent::new(10);
            keys.key(KeyCode::Left, Press, true);
            let start = game.player.x;
            for t in 1..=20 {
                for _ in 0..repeats {
                    keys.key(KeyCode::Left, Press, true);
                    keys.key(KeyCode::Left, Repeat, true);
                }
                game.tick(keys.direction());
                assert_eq!(game.player.vx, -(3 * t).min(12));
            }
            keys.key(KeyCode::Left, Release, true);
            for _ in 0..10 {
                game.tick(keys.direction());
            }
            assert_eq!(start - game.player.x, player::UNIT);
            assert_eq!(game.player.vx, 0);
        }
    }

    #[test]
    fn immediate_release_and_legacy_taps_move_then_stop() {
        for releases in [false, true] {
            let mut keys = Movement::default();
            keys.key(KeyCode::Char('d'), Press, releases);
            if releases {
                keys.key(KeyCode::Char('d'), Release, true);
            }
            let ticks: i64 = (0..60).map(|_| keys.direction()).sum();
            assert!((1..10).contains(&ticks));
            assert_eq!(keys.direction(), 0);
        }
    }
}
