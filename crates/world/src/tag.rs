//! The one word that tells a thing from others of its kind: the letter on a
//! well or a door, the ghost in a grave, or which item lies here.

use crate::{Item, Kind, Level, Power};
use std::fmt;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tag {
    None,
    Letter(char),
    Ghost(Power),
    Item(Item),
}

impl Tag {
    /// Reads the word that belongs after a thing of this kind.
    pub fn parse(kind: Kind, word: &str) -> Option<Tag> {
        match kind {
            Kind::Well | Kind::Waterfall | Kind::Doorway => letter(word).map(Tag::Letter),
            _ if kind.building() => letter(word).map(Tag::Letter),
            Kind::Grave => Power::from_name(word).map(Tag::Ghost),
            Kind::Item => Item::from_name(word).map(Tag::Item),
            _ => None,
        }
    }

    /// What a thing of this kind gets if nobody says. `None` if every letter
    /// is taken.
    pub fn usual(kind: Kind, lv: &Level) -> Option<Tag> {
        match kind {
            Kind::Well | Kind::Waterfall | Kind::Doorway => ('a'..='z').find(|&c| lv.way(c).is_none()).map(Tag::Letter),
            Kind::Grave => Some(Tag::Ghost(Power::Dash)),
            Kind::Item => Some(Tag::Item(Item::Pipes)),
            _ => Some(Tag::None),
        }
    }

    /// Every tag a thing of this kind has to choose from. A building may have a
    /// letter, and then it can be entered, but it need not.
    pub fn choices(kind: Kind) -> Vec<Tag> {
        match kind {
            Kind::Well | Kind::Waterfall | Kind::Doorway => ('a'..='z').map(Tag::Letter).collect(),
            Kind::Grave => Power::ALL.map(Tag::Ghost).to_vec(),
            Kind::Item => Item::ALL.map(Tag::Item).to_vec(),
            _ => vec![],
        }
    }
}

impl fmt::Display for Tag {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Tag::None => Ok(()),
            Tag::Letter(c) => write!(f, "{c}"),
            Tag::Ghost(p) => f.write_str(p.name()),
            Tag::Item(i) => f.write_str(i.name()),
        }
    }
}

pub(crate) fn letter(word: &str) -> Option<char> {
    let mut chars = word.chars();
    chars.next().filter(|c| c.is_ascii_lowercase() && chars.next().is_none())
}
