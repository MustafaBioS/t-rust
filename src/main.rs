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
use std::{
    io::{self, stdout},
    time::{Duration, Instant},
};

struct Terminal;

impl Drop for Terminal {
    fn drop(&mut self) {
        let _ = execute!(stdout(), terminal::LeaveAlternateScreen, cursor::Show);
        let _ = terminal::disable_raw_mode();
    }
}

fn main() -> io::Result<()> {
    let Some(seed) = menu::menu()? else {
        return Ok(());
    };
    let mut game = WorldContent::new(seed);
    terminal::enable_raw_mode()?;
    let _terminal = Terminal;
    execute!(stdout(), terminal::EnterAlternateScreen, cursor::Hide)?;

    let tick = Duration::from_millis(220);
    let mut next = Instant::now() + tick;
    let mut redraw = true;
    let mut size = terminal::size()?;
    loop {
        let fits = size.0 >= 73 && size.1 >= 23;
        if redraw {
            draw::display_view(&game, fits)?;
            redraw = false;
        }
        if event::poll(next.saturating_duration_since(Instant::now()))? {
            match event::read()? {
                Event::Resize(w, h) => {
                    size = (w, h);
                    redraw = true;
                }
                Event::Key(key) if key.kind != KeyEventKind::Release => {
                    let code = match key.code {
                        KeyCode::Char(c) => KeyCode::Char(c.to_ascii_lowercase()),
                        other => other,
                    };
                    if code == KeyCode::Char('q')
                        || (code == KeyCode::Char('c')
                            && key.modifiers.contains(KeyModifiers::CONTROL))
                    {
                        return Ok(());
                    }
                    if fits {
                        let y = game.player.y;
                        game.input(code);
                        if game.player.y < y {
                            next = Instant::now() + tick;
                        }
                        redraw = true;
                    }
                }
                _ => (),
            }
        }
        if Instant::now() >= next {
            redraw |= fits && game.fall();
            next = Instant::now() + tick;
        }
    }
}
