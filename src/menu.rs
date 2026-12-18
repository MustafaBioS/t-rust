use crossterm::event::KeyCode;

#[derive(Default, PartialEq)]
pub enum Menu {
    #[default]
    Play,
    Seed,
    Controls,
    Quit,
    Editing(String),
    Help,
}

pub enum Action {
    Start(u64),
    Exit,
    Stay,
}

impl Menu {
    pub fn input(&mut self, key: KeyCode) -> Action {
        use KeyCode::{Backspace, Char, Down, Enter, Esc, Up};
        use Menu::*;
        match (self, key) {
            (Play, Enter) => return Action::Start(rand::random()),
            (Quit, Enter) => return Action::Exit,
            (Editing(text), Enter) => {
                if let Ok(seed) = text.parse() {
                    return Action::Start(seed);
                }
            }
            (Editing(text), Char(c)) if c.is_ascii_digit() && text.len() < 20 => text.push(c),
            (Editing(text), Backspace) => {
                text.pop();
            }
            (m @ Editing(_), Esc) => *m = Seed,
            (m @ Help, Enter | Esc) => *m = Controls,
            (m @ Seed, Enter) => *m = Editing(String::new()),
            (m @ Controls, Enter) => *m = Help,
            (m @ Play, Down) | (m @ Controls, Up) => *m = Seed,
            (m @ Seed, Down) | (m @ Quit, Up) => *m = Controls,
            (m @ Controls, Down) | (m @ Play, Up) => *m = Quit,
            (m @ Quit, Down) | (m @ Seed, Up) => *m = Play,
            _ => (),
        }
        Action::Stay
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use KeyCode::{Backspace, Char, Down, Enter, Esc, Up};

    #[test]
    fn arrows_wrap_and_submenus_return_to_selection() {
        let mut menu = Menu::default();
        menu.input(Up);
        assert!(matches!(menu.input(Enter), Action::Exit));
        menu.input(Down);
        assert!(matches!(menu.input(Enter), Action::Start(_)));
        for key in [Down, Down, Enter, Esc, Up, Enter] {
            menu.input(key);
        }
        assert!(matches!(menu.input(Enter), Action::Stay));
        for c in "18446744073709551616".chars() {
            menu.input(Char(c));
        }
        assert!(matches!(menu.input(Enter), Action::Stay));
        menu.input(Backspace);
        menu.input(Char('5'));
        assert!(matches!(menu.input(Enter), Action::Start(u64::MAX)));
    }
}
