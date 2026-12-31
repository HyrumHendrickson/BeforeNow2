//! What tells one kind of creature from another before it has done anything.

use crate::tune::*;
use world::{Kind, Spell};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Breed {
    Scarecrow,
    Troll,
    /// The head of it, and each of its arms.
    Leviathan,
    Tentacle,
    /// A tree, and each of its two great boughs.
    Elder,
    Bough,
}

impl Breed {
    pub fn of(kind: Kind) -> Option<Breed> {
        match kind {
            Kind::Scarecrow => Some(Breed::Scarecrow),
            Kind::Troll => Some(Breed::Troll),
            Kind::Leviathan => Some(Breed::Leviathan),
            Kind::Elder => Some(Breed::Elder),
            _ => None,
        }
    }

    /// One of a kind: it is woken once, and once beaten stays beaten.
    pub fn great(self) -> bool {
        matches!(self, Breed::Troll | Breed::Leviathan | Breed::Elder)
    }

    /// Whether it can be seen, as itself, before it stirs.
    pub(crate) fn stands(self) -> bool {
        matches!(self, Breed::Troll | Breed::Elder | Breed::Bough)
    }

    /// What whoever beats it learns.
    pub fn teaches(self) -> Option<Spell> {
        match self {
            Breed::Troll => Some(Spell::Fireball),
            Breed::Leviathan => Some(Spell::Heartfire),
            Breed::Elder => Some(Spell::Ripening),
            Breed::Scarecrow | Breed::Tentacle | Breed::Bough => None,
        }
    }

    /// How far off it hears music.
    pub fn earshot(self) -> f32 {
        if self == Breed::Leviathan {
            330.0
        } else {
            EARSHOT
        }
    }

    pub(crate) fn health(self) -> i32 {
        match self {
            Breed::Scarecrow => CROW_HEALTH,
            Breed::Troll => TROLL_HEALTH,
            Breed::Leviathan => HEAD_HEALTH,
            Breed::Tentacle => ARM_HEALTH,
            Breed::Elder => ELDER_HEALTH,
            // Whatever is done to it is done to the tree.
            Breed::Bough => 0,
        }
    }

    /// Half its width in pixels, its height in tiles, and how many tiles it
    /// will go from where it was placed.
    pub(super) fn build(self) -> (f32, i32, i32) {
        match self {
            Breed::Scarecrow => (8.0, 3, 9),
            Breed::Troll => (24.0, 5, 40),
            Breed::Leviathan | Breed::Tentacle | Breed::Elder | Breed::Bough => (0.0, 1, 0),
        }
    }
}
