//! Buildings, which are locked until somebody comes with the key, and stay
//! open after that.

use super::{foot, Deed, Event, Journey, Near};
use crate::tune::*;
use world::{Entity, Item, Kind, Level};

impl Journey {
    /// The door within reach, if it leads anywhere.
    pub(super) fn door<'a>(&self, lv: &'a Level) -> Option<&'a Entity> {
        let door = |e: &&Entity| e.letter().is_some() && (e.kind.building() || e.kind == Kind::Doorway);
        lv.entities.iter().filter(door).find(|e| self.beside(e.door(), 17.0) && self.hero.grounded)
    }

    pub(super) fn at_door(&self, e: &Entity) -> Near {
        let open = e.kind == Kind::Doorway || self.opened.contains(&(self.room.clone(), e.x, e.y));
        match open {
            true => Near::Door,
            false if self.holds(Item::Key) => Near::Lock,
            false => Near::Shut,
        }
    }

    /// Turns the key, if that is still to be done, and goes in.
    pub(super) fn go_in(&mut self, lv: &Level, out: &mut Vec<Event>) {
        let Some(e) = self.door(lv) else { return };
        let Some(letter) = e.letter() else { return };
        match self.at_door(e) {
            Near::Shut => return,
            Near::Lock => {
                self.opened.insert((self.room.clone(), e.x, e.y));
                out.push(Event::Unlocked);
            }
            _ => {}
        }
        let x = foot(e.door()).0;
        if (x - self.hero.x).abs() > 3.0 {
            self.hero.facing = (x - self.hero.x).signum();
        }
        self.deed = Some((Deed::Enter(letter), 0.0));
    }

    /// Through the door once the deed is done. If it leads nowhere they are
    /// left where they were.
    pub(super) fn cross(&mut self, letter: char, t: f32, out: &mut Vec<Event>) {
        if t >= ENTER {
            self.deed = None;
            out.push(Event::Door(letter));
        }
    }
}
