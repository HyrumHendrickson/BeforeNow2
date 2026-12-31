//! Which well comes out of which waterfall, across every level in the folder.

use stage::{load_links, save_links, Book};
use std::collections::BTreeSet;
use world::{End, Kind, Level, Links, Tag};

fn find(books: &[Book], end: &End) -> Result<Kind, String> {
    let book = books.iter().find(|b| b.room() == end.room).ok_or(format!("there is no room `{}`", end.room))?;
    let lv = book.level.as_ref().map_err(|e| format!("{}: {e}", book.file))?;
    lv.way(end.way).map(|e| e.kind).ok_or(format!("{} has no well, waterfall or door `{}`", end.room, end.way))
}

/// Leads a well to a waterfall, whichever is named first, or joins a building
/// and the doorway inside it both ways, and saves.
pub fn join(books: &[Book], a: End, b: End) -> Result<Links, String> {
    let (from, to) = (find(books, &a)?, find(books, &b)?);
    let mut links = load_links()?;
    if !from.leads_to(to) && !to.leads_to(from) {
        return Err(format!("{a} and {b}: a passage goes from a well to a waterfall, or from a building to a doorway"));
    }
    if from.leads_to(to) {
        links.join(a.clone(), b.clone())?;
    }
    if to.leads_to(from) {
        links.join(b, a)?;
    }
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

/// Each well and where it leads, and each waterfall.
pub fn describe(books: &[Book], links: &Links) -> Vec<String> {
    let mut out = vec![];
    for (b, lv) in books.iter().filter_map(|b| Some((b, b.level.as_ref().ok()?))) {
        out.push(format!("{} ({})", b.room(), lv.name));
        for (c, e) in lv.ways() {
            let (end, at) = (End::new(b.room(), c), format!("  {} {c} at {} {}", e.kind.name(), e.x, e.y));
            if e.kind != Kind::Waterfall {
                let to = links.beyond(&end).map_or("nowhere yet".into(), End::to_string);
                out.push(format!("{at} leads to {to}"));
            } else {
                let from: Vec<_> = links.pairs().iter().filter(|p| p[1] == end).map(|p| p[0].to_string()).collect();
                out.push(format!(
                    "{at} comes from {}",
                    if from.is_empty() { "nowhere yet".into() } else { from.join(", ") }
                ));
            }
        }
    }
    out
}

/// Every ghost and item, and where each can be found.
pub fn finds(books: &[Book]) -> Vec<String> {
    let tags = Tag::choices(Kind::Grave).into_iter().chain(Tag::choices(Kind::Item));
    let all = || books.iter().filter_map(|b| Some((b.room(), b.level.as_ref().ok()?)));
    let line = |tag: Tag| {
        let at = |(room, lv): (&str, &Level)| -> Vec<String> {
            lv.entities.iter().filter(|e| e.tag == tag).map(|e| format!("{room} {} {}", e.x, e.y)).collect()
        };
        let places: Vec<String> = all().flat_map(at).collect();
        format!("  {tag}: {}", if places.is_empty() { "nowhere yet".into() } else { places.join(", ") })
    };
    std::iter::once("ghosts and items".to_string()).chain(tags.map(line)).collect()
}

/// Passages between things that are not there, wells and waterfalls left out,
/// and rooms that cannot be reached or, once entered, left.
pub fn faults(books: &[Book], links: &Links) -> Vec<String> {
    let mut out = vec![];
    for [a, b] in links.pairs() {
        match (find(books, a), find(books, b)) {
            (Ok(from), Ok(to)) if !from.leads_to(to) => {
                out.push(format!("{a} is a {}, which cannot lead to a {}", from.name(), to.name()));
            }
            (from, to) => {
                let lost = [(a, from.err()), (b, to.err())];
                out.extend(lost.into_iter().filter_map(|(end, why)| Some(format!("{end}: {}", why?))));
            }
        }
    }
    let rooms: Vec<&Book> = books.iter().filter(|b| b.level.is_ok()).collect();
    for b in &rooms {
        for (c, e) in b.level.iter().flat_map(|lv| lv.ways()) {
            let end = End::new(b.room(), c);
            if e.kind != Kind::Waterfall && links.beyond(&end).is_none() {
                out.push(format!("{end} leads nowhere yet"));
            } else if e.kind == Kind::Waterfall && !links.fed(&end) {
                out.push(format!("no well comes out of {end} yet"));
            }
        }
    }
    let first = rooms.first().map(|b| b.room());
    let out_of_first = spread(&rooms, first, links, false);
    let back_to_first = spread(&rooms, first, links, true);
    for room in rooms.iter().map(|b| b.room()) {
        if !out_of_first.contains(room) {
            out.push(format!("no passage reaches {room}"));
        } else if !back_to_first.contains(room) {
            out.push(format!("there is no way back from {room}"));
        }
    }
    out
}

/// The rooms that can be come to from `first`, or those it can be come to from.
fn spread<'a>(rooms: &[&Book], first: Option<&'a str>, links: &'a Links, back: bool) -> BTreeSet<&'a str> {
    let mut seen: BTreeSet<&str> = first.into_iter().collect();
    for _ in rooms {
        for [a, b] in links.pairs() {
            let (from, to) = if back { (b, a) } else { (a, b) };
            if seen.contains(from.room.as_str()) {
                seen.insert(&to.room);
            }
        }
    }
    seen
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The rooms that ship make one world, with every well and waterfall in use.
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
