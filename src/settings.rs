use std::fs;
use std::path::PathBuf;

use piston_window::Key;

pub const MAX_VOLUME: u8 = 10;
pub const MENU_ROWS: usize = 4;

/// Everything that is remembered between sessions.
#[derive(Clone, PartialEq, Debug)]
pub struct Settings {
    pub best: u32,
    pub voice: u8,
    pub effects: u8,
    pub muted: bool,
    pub shake: bool,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings { best: 0, voice: 8, effects: 7, muted: false, shake: true }
    }
}

impl Settings {
    pub fn load() -> Settings {
        if let Some(text) = read_home_file(".nomsi") {
            return Settings::parse(&text);
        }
        // Best score from before the game was called Nomsi.
        let old_best = read_home_file(".echo_snake_best").and_then(|text| text.trim().parse().ok());
        Settings { best: old_best.unwrap_or(0), ..Settings::default() }
    }

    pub fn save(&self) {
        if let Some(path) = home_file(".nomsi") {
            if let Err(err) = fs::write(&path, self.to_text()) {
                eprintln!("Could not save settings to {}: {err}", path.display());
            }
        }
    }

    /// Anything missing or damaged falls back to its default.
    fn parse(text: &str) -> Settings {
        let mut s = Settings::default();
        for (key, value) in text.lines().filter_map(|line| line.split_once('=')) {
            match key {
                "best" => s.best = value.parse().unwrap_or(s.best),
                "voice" => s.voice = value.parse().unwrap_or(s.voice).min(MAX_VOLUME),
                "effects" => s.effects = value.parse().unwrap_or(s.effects).min(MAX_VOLUME),
                "muted" => s.muted = value.parse().unwrap_or(s.muted),
                "shake" => s.shake = value.parse().unwrap_or(s.shake),
                _ => {}
            }
        }
        s
    }

    fn to_text(&self) -> String {
        let Settings { best, voice, effects, muted, shake } = self;
        format!("best={best}\nvoice={voice}\neffects={effects}\nmuted={muted}\nshake={shake}\n")
    }

    /// Handles a key on the settings screen. Returns the row to show next, or None to close.
    pub fn menu_key(&mut self, row: usize, key: Key) -> Option<usize> {
        let change: i8 = match key {
            Key::Escape | Key::O => return None,
            Key::Up | Key::W => return Some((row + MENU_ROWS - 1) % MENU_ROWS),
            Key::Down | Key::S => return Some((row + 1) % MENU_ROWS),
            Key::Left | Key::A => -1,
            Key::Right | Key::D => 1,
            Key::Space | Key::Return => 0,
            _ => return Some(row),
        };
        match row {
            0 | 1 => {
                let volume = if row == 0 { &mut self.voice } else { &mut self.effects };
                *volume = volume.saturating_add_signed(change).min(MAX_VOLUME);
                self.muted = false;
            }
            2 => self.shake = !self.shake,
            _ if change == 0 => return None,
            _ => {}
        }
        Some(row)
    }
}

fn home_file(name: &str) -> Option<PathBuf> {
    Some(std::env::home_dir()?.join(name))
}

fn read_home_file(name: &str) -> Option<String> {
    fs::read_to_string(home_file(name)?).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saved_settings_load_back() {
        let s = Settings { best: 400, voice: 0, effects: 10, muted: true, shake: false };
        assert_eq!(Settings::parse(&s.to_text()), s);
    }

    #[test]
    fn damaged_file_keeps_what_it_can() {
        let s = Settings::parse("best=90\nvoice=200\neffects=loud\nnonsense\nshake=false");
        assert_eq!(s, Settings { best: 90, voice: 10, shake: false, ..Settings::default() });
    }

    #[test]
    fn menu_changes_volume_within_limits_and_closes() {
        let mut s = Settings { voice: 9, muted: true, ..Settings::default() };
        for _ in 0..3 {
            assert_eq!(s.menu_key(0, Key::Right), Some(0));
        }
        assert_eq!((s.voice, s.muted), (10, false));
        s.effects = 0;
        s.menu_key(1, Key::Left);
        assert_eq!(s.effects, 0);
        assert_eq!(s.menu_key(0, Key::Up), Some(3));
        assert_eq!(s.menu_key(3, Key::Return), None);
        assert_eq!(s.menu_key(1, Key::Escape), None);
    }
}
