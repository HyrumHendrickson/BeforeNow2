//! What an editor should know of the other rooms: where wells may lead, and
//! where else the same thing can be found.

use crate::{cli, passages};
use stage::{load_links, shelf, Book};
use std::path::{Path, PathBuf};
use world::{End, Entity, Kind, Level, Links, Tag};

pub struct Neighbours {
    /// What passages call the room being edited.
    pub room: String,
    pub books: Vec<Book>,
    pub links: Links,
}

impl Neighbours {
    pub fn look(path: &str) -> Neighbours {
        let room = Path::new(path).file_stem().unwrap_or_default().to_string_lossy().into_owned();
        let books = shelf().into_iter().filter(|b| b.path.is_some()).collect();
        Neighbours { room, books, links: load_links().unwrap_or_default() }
    }

    fn others(&self) -> impl Iterator<Item = (&Book, &Level)> {
        self.books.iter().filter(|b| b.room() != self.room).filter_map(|b| Some((b, b.level.as_ref().ok()?)))
    }

    /// Everywhere this kind of way could lead, in this room as it now is and in
    /// the others.
    pub fn beyond(&self, here: &Level, kind: Kind) -> Vec<End> {
        let of = |room: &str, lv: &Level| -> Vec<End> {
            lv.ways().filter(|(_, e)| kind.leads_to(e.kind)).map(|(c, _)| End::new(room, c)).collect()
        };
        let mut all: Vec<End> = self.others().flat_map(|(b, lv)| of(b.room(), lv)).collect();
        all.extend(of(&self.room, here));
        all
    }

    /// How often the same ghost or item stands in each other room.
    pub fn copies(&self, tag: Tag) -> Vec<(String, usize)> {
        let same = |lv: &Level| lv.entities.iter().filter(|e: &&Entity| e.tag == tag).count();
        self.others().map(|(b, lv)| (b.room().to_string(), same(lv))).filter(|c| c.1 > 0).collect()
    }

    pub fn open(&self, room: &str) -> Option<(String, Level)> {
        let book = self.books.iter().find(|b| b.room() == room)?;
        Some((book.path.as_ref()?.to_string_lossy().into_owned(), book.level.clone().ok()?))
    }

    /// Leads a well to a waterfall, or closes it if that is where it led.
    pub fn lead(&mut self, well: &End, to: &End) -> Result<String, String> {
        let closing = self.links.beyond(well) == Some(to);
        self.links =
            if closing { passages::part(well)? } else { passages::join(&self.books, well.clone(), to.clone())? };
        Ok(if closing { format!("{well} is closed") } else { format!("{well} now comes out at {to}") })
    }
}

/// Saves a level under the first free name of the form `room-1`.
pub fn save_new(lv: &Level) -> Result<(PathBuf, Level), String> {
    let dir = stage::levels_dir().unwrap_or_else(|| "levels".into());
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let free = (1..).map(|n| dir.join(format!("room-{n}.level"))).find(|p| !p.exists());
    let path = free.ok_or("no free name")?;
    cli::save(&path.to_string_lossy(), lv)?;
    Ok((path, lv.clone()))
}
