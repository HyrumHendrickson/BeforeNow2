//! Coming and going: wells, waterfalls, waking, and arriving somewhere.

use super::{deeds::beside, foot, Deed, Event, Journey};
use crate::{tune::*, Wisp};
use world::{Entity, Kind, Level};

impl Journey {
    /// A well takes whoever drops in over its rim. Walking past is safe.
    pub(super) fn wells(&mut self, lv: &Level, from: f32) {
        self.clear |= self.hero.grounded;
        if !self.clear || self.taken.is_some() {
            return;
        }
        let (x, y) = (self.hero.x, self.hero.y);
        let into = lv.ways().filter(|(_, e)| e.kind == Kind::Well).find(|(_, e)| {
            let (cx, base) = foot((e.x, e.y));
            let rim = base - WELL_RIM;
            (x - cx).abs() < WELL_HALF_W && from <= rim && y > rim
        });
        if let Some((letter, _)) = into {
            self.clear = false;
            self.deed = Some((Deed::Sink(letter), 0.0));
        }
    }

    /// Down a well or out of a waterfall, where legs are of no use. Says
    /// whether the hero is in one.
    pub(super) fn in_water(&mut self, lv: &Level, out: &mut Vec<Event>) -> bool {
        let Some((deed, t)) = self.deed else { return false };
        let (Deed::Sink(letter) | Deed::Climb(letter) | Deed::Pour(letter)) = deed else { return false };
        let Some((cx, base)) = lv.way(letter).map(|e| foot((e.x, e.y))) else {
            self.deed = None;
            return false;
        };
        let (h, t, rim) = (&mut self.hero, t + DT, base - WELL_RIM);
        h.clock += DT;
        h.x += (cx - h.x).clamp(-1.0, 1.0);
        self.deed = Some((deed, t));
        match deed {
            Deed::Sink(_) => {
                h.vy = MAX_FALL;
                h.y = rim + (t * WELL_SPEED).min(WELL_DEPTH);
                if t >= SINK {
                    // If the way is shut, they come back up where they went down.
                    self.deed = Some((Deed::Climb(letter), 0.0));
                    out.push(Event::Well(letter));
                }
            }
            Deed::Climb(_) => {
                h.vy = -WELL_SPEED;
                h.y = rim + (WELL_DEPTH - (t - HIDDEN).max(0.0) * WELL_SPEED).max(0.0);
                if h.y <= rim {
                    h.y = rim;
                    h.thrown(-0.55 * JUMP_SPEED);
                    self.deed = None;
                }
            }
            _ => {
                h.vy = MAX_FALL;
                h.y = base - POUR_FROM + (t - HIDDEN).max(0.0) * POUR_SPEED;
                if t >= HIDDEN + POUR {
                    h.thrown(POUR_SPEED);
                    h.splash = 0.0;
                    self.deed = None;
                }
            }
        }
        true
    }

    /// Comes into a room by one of its ways: poured out of a waterfall, or
    /// through a door.
    pub fn enter(&mut self, lv: &Level, room: &str, way: char) {
        let to = lv.way(way);
        let cell = to.map(Entity::door).or(lv.spawn()).unwrap_or((1, 1));
        self.arrive(lv, room, cell);
        // Face into the room.
        self.hero.facing = if cell.0 * 2 < lv.w { 1.0 } else { -1.0 };
        let Some(to) = to else { return };
        if to.kind != Kind::Waterfall && to.kind != Kind::Well {
            return;
        }
        self.hero.grounded = false;
        if to.kind == Kind::Waterfall {
            self.hero.y -= POUR_FROM;
            self.deed = Some((Deed::Pour(way), 0.0));
        } else {
            self.hero.y += WELL_DEPTH - WELL_RIM;
            self.deed = Some((Deed::Climb(way), 0.0));
        }
    }

    /// Wakes sitting by the last fire they sat by, whole again.
    pub fn wake(&mut self, lv: &Level) {
        let (x, y) = lv.find(Kind::Campfire).or(lv.spawn()).unwrap_or((1, 1));
        // Beside it, if there is level ground there, rather than in it.
        let cell = (x + beside(lv, (x, y), -1).unwrap_or(0) * 2, y);
        self.arrive(lv, &self.rest.clone(), cell);
        self.hero.facing = if self.hero.x < (x * world::TILE) as f32 { 1.0 } else { -1.0 };
        (self.hearts, self.sap) = (self.life, 0.0);
        if lv.find(Kind::Campfire).is_some() {
            self.deed = Some((Deed::Sit, SIT_DOWN + DT));
        }
    }

    pub(super) fn arrive(&mut self, lv: &Level, room: &str, cell: (i32, i32)) {
        // A ghost already on its way in is not left behind.
        self.receive();
        self.room = room.into();
        self.wisps = Wisp::all(lv);
        self.muster(lv);
        (self.ghost, self.deed, self.boomerang) = (None, None, None);
        self.fireballs.clear();
        let (x, y) = foot(cell);
        self.hero.wake_at(x, y);
        self.clear = false;
        self.settle();
    }
}
