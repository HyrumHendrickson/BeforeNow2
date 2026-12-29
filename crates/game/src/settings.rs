//! What the player prefers. Kept as plain text beside the levels folder.

use stage::levels_dir;
use std::path::PathBuf;

#[derive(Clone, PartialEq, Debug)]
pub struct Settings {
    /// 0 near, 1 normal, 2 wide.
    pub view: usize,
    pub calm: bool,
    pub hints: bool,
    pub fullscreen: bool,
}

pub const VIEWS: [&str; 3] = ["near", "normal", "wide"];

impl Default for Settings {
    fn default() -> Settings {
        Settings { view: 1, calm: false, hints: true, fullscreen: false }
    }
}

fn file() -> Option<PathBuf> {
    levels_dir().map(|d| d.with_file_name("settings.txt"))
}

impl Settings {
    fn to_text(&self) -> String {
        format!("view {}\ncalm {}\nhints {}\nfullscreen {}\n", VIEWS[self.view], self.calm, self.hints, self.fullscreen)
    }

    /// Anything missing or unreadable keeps its usual value.
    fn parse(text: &str) -> Settings {
        let mut s = Settings::default();
        for (key, value) in text.lines().filter_map(|l| l.split_once(' ')) {
            let yes = value == "true";
            match key {
                "view" => s.view = VIEWS.iter().position(|v| *v == value).unwrap_or(s.view),
                "calm" => s.calm = yes,
                "hints" => s.hints = yes,
                "fullscreen" => s.fullscreen = yes,
                _ => {}
            }
        }
        s
    }

    pub fn load() -> Settings {
        file().and_then(|f| std::fs::read_to_string(f).ok()).map_or_else(Settings::default, |t| Settings::parse(&t))
    }

    /// A browser has nowhere to write, so there it lasts until the page closes.
    pub fn save(&self) {
        if let Some(f) = file() {
            let _ = std::fs::write(f, self.to_text());
        }
    }

    pub fn rows(&self) -> Vec<String> {
        let yes = |b: bool, on: &str, off: &str| if b { on.to_string() } else { off.to_string() };
        let mut rows = vec![
            format!("view: {}", VIEWS[self.view]),
            format!("motion: {}", yes(self.calm, "calm", "full")),
            format!("hints: {}", yes(self.hints, "shown", "hidden")),
        ];
        if cfg!(not(target_arch = "wasm32")) {
            rows.push(format!("full screen: {}", yes(self.fullscreen, "on", "off")));
        }
        rows.push("done".into());
        rows
    }

    /// Changes one row. Returns false for the last, which leaves the menu.
    pub fn turn(&mut self, row: usize, way: i32) -> bool {
        match row {
            0 => self.view = (self.view as i32 + way).rem_euclid(3) as usize,
            1 => self.calm = !self.calm,
            2 => self.hints = !self.hints,
            3 if cfg!(not(target_arch = "wasm32")) => {
                self.fullscreen = !self.fullscreen;
                macroquad::window::set_fullscreen(self.fullscreen);
            }
            _ => return false,
        }
        self.save();
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remembers_and_forgives() {
        let s = Settings { view: 2, calm: true, hints: false, fullscreen: true };
        assert_eq!(Settings::parse(&s.to_text()), s);
        assert_eq!(Settings::parse("view sideways\nnonsense\n"), Settings::default());
    }
}
