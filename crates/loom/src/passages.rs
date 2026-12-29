//! Which door leads to which, across every level in the folder.

use stage::{load_links, save_links, Book};
use std::collections::BTreeSet;
use world::{End, Links};

fn exists(books: &[Book], end: &End) -> Result<(), String> {
    let book = books.iter().find(|b| b.room() == end.room).ok_or(format!("there is no room `{}`", end.room))?;
    let lv = book.level.as_ref().map_err(|e| format!("{}: {e}", book.file))?;
    lv.door(end.door).map(|_| ()).ok_or(format!("{} has no door `{}`", end.room, end.door))
}

/// Joins two doors that are really there, and saves.
pub fn join(books: &[Book], a: End, b: End) -> Result<Links, String> {
    exists(books, &a)?;
    exists(books, &b)?;
    let mut links = load_links()?;
    links.join(a, b)?;
    save_links(&links)?;
    Ok(links)
}

pub fn part(end: &End) -> Result<Links, String> {
    let mut links = load_links()?;
    if !links.part(end) {
        return Err(format!("{end} leads nowhere already"));
    }
    save_links(&links)?;
    Ok(links)
}

/// Each door and where it leads.
pub fn describe(books: &[Book], links: &Links) -> Vec<String> {
    let mut out = vec![];
    for (b, lv) in books.iter().filter_map(|b| Some((b, b.level.as_ref().ok()?))) {
        out.push(format!("{} ({})", b.room(), lv.name));
        for (c, x, y) in lv.doors() {
            let to = links.beyond(&End::new(b.room(), c)).map_or("nowhere yet".into(), End::to_string);
            out.push(format!("  door {c} at {x} {y} leads to {to}"));
        }
    }
    out
}

/// Passages to rooms or doors that are gone, doors left open, rooms cut off.
pub fn faults(books: &[Book], links: &Links) -> Vec<String> {
    let mut out: Vec<String> = links
        .pairs()
        .iter()
        .flatten()
        .filter_map(|e| exists(books, e).err().map(|why| format!("{e}: {why}")))
        .collect();
    let rooms: Vec<&Book> = books.iter().filter(|b| b.level.is_ok()).collect();
    for b in &rooms {
        for (c, ..) in b.level.iter().flat_map(|lv| lv.doors()) {
            if links.beyond(&End::new(b.room(), c)).is_none() {
                out.push(format!("{} {c} leads nowhere yet", b.room()));
            }
        }
    }
    let mut seen: BTreeSet<&str> = rooms.first().map(|b| b.room()).into_iter().collect();
    for _ in &rooms {
        for [a, b] in links.pairs() {
            if seen.contains(a.room.as_str()) || seen.contains(b.room.as_str()) {
                seen.extend([a.room.as_str(), b.room.as_str()]);
            }
        }
    }
    let lost = rooms.iter().filter(|b| !seen.contains(b.room()));
    out.extend(lost.map(|b| format!("no passage reaches {}", b.room())));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use world::Level;

    /// The rooms that ship make one world, with every door in use.
    #[test]
    fn shipped_rooms_are_joined() {
        let dir = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../levels"));
        let read = |p: &std::path::Path| std::fs::read_to_string(p).unwrap();
        let mut books = vec![];
        for path in std::fs::read_dir(dir).unwrap().map(|f| f.unwrap().path()) {
            if path.extension().is_some_and(|e| e == "level") {
                let file = path.file_name().unwrap().to_string_lossy().into_owned();
                books.push(Book { file, level: Level::parse(&read(&path)), path: Some(path) });
            }
        }
        let links = Links::parse(&read(&dir.join(Links::FILE))).unwrap();
        assert!(books.len() >= 3);
        assert_eq!(faults(&books, &links), Vec::<String>::new());
    }
}
