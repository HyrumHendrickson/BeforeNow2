//! Coming and going: doors, waking, and arriving somewhere.

use super::{foot, Event, Journey};
use crate::{tune::HEARTS, Wisp};
use world::{Kind, Level};

impl Journey {
    pub(super) fn doors(&mut self, lv: &Level, out: &mut Vec<Event>) {
        let (x, y) = (self.hero.x, self.hero.y);
        let gap = |cell| {
            let (dx, dy) = foot(cell);
            if (y - dy).abs() < 24.0 {
                (x - dx).abs()
            } else {
                f32::MAX
            }
        };
        let nearest = lv.doors().map(|(c, dx, dy)| (gap((dx, dy)), c)).min_by(|a, b| a.0.total_cmp(&b.0));
        match nearest {
            Some((d, letter)) if d < 7.0 && self.clear => {
                self.clear = false;
                out.push(Event::Door(letter));
            }
            Some((d, _)) if d < 26.0 => {}
            _ => self.clear = true,
        }
    }

    /// Steps into a room through one of its doors.
    pub fn enter(&mut self, lv: &Level, room: &str, door: char) {
        let cell = lv.door(door).or(lv.spawn()).unwrap_or((1, 1));
        self.arrive(lv, room, cell);
        // Face into the room.
        self.hero.facing = if cell.0 * 2 < lv.w { 1.0 } else { -1.0 };
    }

    /// Wakes by the last fire rested at, whole again.
    pub fn wake(&mut self, lv: &Level) {
        let (x, y) = lv.find(Kind::Campfire).or(lv.spawn()).unwrap_or((1, 1));
        // Beside it, if there is level ground there, rather than in it.
        let clear =
            |to: i32| (x.min(to)..=x.max(to)).all(|c| lv.floor(c, y + 1) && !lv.solid(c, y) && !lv.solid(c, y - 1));
        let cell = ([x - 2, x + 2].into_iter().find(|&to| clear(to)).unwrap_or(x), y);
        self.arrive(lv, &self.rest.clone(), cell);
        self.hero.facing = if self.hero.x < (x * world::TILE) as f32 { 1.0 } else { -1.0 };
        self.hearts = HEARTS;
    }

    pub(super) fn arrive(&mut self, lv: &Level, room: &str, cell: (i32, i32)) {
        self.room = room.into();
        self.wisps = Wisp::all(lv);
        (self.ghost, self.tune, self.swing) = (None, None, None);
        let (x, y) = foot(cell);
        self.hero.wake_at(x, y);
        self.clear = false;
        self.settle();
    }
}
