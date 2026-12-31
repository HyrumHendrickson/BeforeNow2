//! Finding the levels there are to choose from.

use std::path::PathBuf;
use world::{Level, Links};

/// Carried inside the program, for when there is no folder to look in.
const BUILT_IN: [(&str, &str); 7] = [
    ("meadow.level", include_str!("../../../levels/meadow.level")),
    ("fen.level", include_str!("../../../levels/fen.level")),
    ("fjord.level", include_str!("../../../levels/fjord.level")),
    ("cottage.level", include_str!("../../../levels/cottage.level")),
    ("hut.level", include_str!("../../../levels/hut.level")),
    ("church.level", include_str!("../../../levels/church.level")),
    ("storehouse.level", include_str!("../../../levels/storehouse.level")),
];

const BUILT_IN_LINKS: &str = include_str!("../../../levels/world.links");

pub struct Book {
    pub file: String,
    pub path: Option<PathBuf>,
    /// A level that cannot be read is still listed, with the reason.
    pub level: Result<Level, String>,
}

impl Book {
    /// What passages call this room: its file's name without the ending.
    pub fn room(&self) -> &str {
        self.file.trim_end_matches(".level")
    }
}

/// The `levels` folder: here, or beside or above the program.
pub fn levels_dir() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok();
    let above = exe.iter().flat_map(|p| p.ancestors().skip(1)).map(|p| p.join("levels"));
    std::iter::once(PathBuf::from("levels")).chain(above).find(|p| p.is_dir())
}

/// Every level, the meadow first and the rest by name.
pub fn shelf() -> Vec<Book> {
    let files = levels_dir().and_then(|d| std::fs::read_dir(d).ok()).into_iter().flatten().flatten().map(|f| f.path());
    let mut books: Vec<Book> = files
        .filter(|p| p.extension().is_some_and(|e| e == "level"))
        .map(|path| Book {
            file: path.file_name().unwrap_or_default().to_string_lossy().into_owned(),
            level: std::fs::read_to_string(&path).map_err(|e| e.to_string()).and_then(|t| Level::parse(&t)),
            path: Some(path),
        })
        .collect();
    if books.is_empty() {
        books = BUILT_IN.map(|(file, text)| Book { file: file.into(), path: None, level: Level::parse(text) }).into();
    }
    books.sort_by_key(|b| (b.file != "meadow.level", b.file.clone()));
    books
}

/// How the rooms join. A folder with no such file has rooms standing alone.
pub fn load_links() -> Result<Links, String> {
    match levels_dir() {
        Some(dir) => match std::fs::read_to_string(dir.join(Links::FILE)) {
            Ok(text) => Links::parse(&text).map_err(|e| format!("{}: {e}", Links::FILE)),
            Err(_) => Ok(Links::default()),
        },
        None => Links::parse(BUILT_IN_LINKS),
    }
}

pub fn save_links(links: &Links) -> Result<(), String> {
    let path = levels_dir().ok_or("there is no levels folder")?.join(Links::FILE);
    std::fs::write(&path, links.to_text()).map_err(|e| format!("{}: {e}", path.display()))
}
