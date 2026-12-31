//! The first thing Loom shows: every level there is, and a fresh page.

use crate::cli;
use art::{palette as pal, Art};
use macroquad::prelude::*;
use stage::{color, levels_dir, shelf, Book, Card, Pick, Picker, Ui};
use std::path::PathBuf;
use world::{Biome, Cmd, Level};

pub enum Choice {
    Edit(String, Level),
    Map,
}

pub struct Shelf {
    ui: Ui,
    books: Vec<Book>,
    picker: Picker,
    message: Option<String>,
}

impl Shelf {
    pub fn new(art: &Art) -> Shelf {
        let books: Vec<Book> = shelf().into_iter().filter(|b| b.path.is_some()).collect();
        let mut cards: Vec<Card> = books.iter().map(|b| Card::of(art, b)).collect();
        cards.push(Card {
            title: "how the rooms join".into(),
            note: "every well and waterfall on one map".into(),
            view: None,
            broken: false,
        });
        cards.extend(Biome::ALL.map(|b| Card {
            title: format!("new {}", b.name()),
            note: "start with an empty field".into(),
            view: None,
            broken: false,
        }));
        Shelf { ui: Ui::new(), books, picker: Picker::new(cards), message: None }
    }

    pub fn show(&mut self) -> Option<Choice> {
        clear_background(color(pal::EARTH[0]));
        self.ui.listen();
        let picked = self.picker.show(&self.ui, "which level shall we work on?", None);
        if let Some(m) = &self.message {
            let u = Ui::unit();
            self.ui.centred(m, screen_width() / 2.0, screen_height() - 14.0 * u, 16.0 * u, pal::CLOAK[4]);
        }
        let Some(Pick::Card(i)) = picked else { return None };
        if i == self.books.len() {
            return Some(Choice::Map);
        }
        let opened = match self.books.get(i) {
            Some(b) => b.level.clone().map(|lv| (b.path.clone().unwrap_or_default(), lv)),
            None => fresh(Biome::ALL[i - self.books.len() - 1]),
        };
        match opened {
            Ok((path, lv)) => Some(Choice::Edit(path.to_string_lossy().into_owned(), lv)),
            Err(e) => {
                self.message = Some(e);
                None
            }
        }
    }
}

/// Saves a new level under the first free name: a field with what every room
/// needs, a waterfall to arrive by and a well to leave by.
fn fresh(biome: Biome) -> Result<(PathBuf, Level), String> {
    let dir = levels_dir().unwrap_or_else(|| "levels".into());
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let free = (1..).map(|n| dir.join(format!("{}-{n}.level", biome.name()))).find(|p| !p.exists());
    let path = free.ok_or("no free name")?;
    let mut lv = Level::new(&format!("New {}", biome.name()), 100, 36);
    let needs = ["fill ground 0 29 100 7", "place waterfall 4 28", "place spawn 9 28", "place campfire 14 28"];
    let more = ["place grave 60 28", "ghost dash", "place well 95 28"];
    for line in needs.into_iter().chain(more).chain([format!("biome {}", biome.name()).as_str()]) {
        Cmd::parse(line)?.apply(&mut lv)?;
    }
    cli::save(&path.to_string_lossy(), &lv)?;
    Ok((path, lv))
}
