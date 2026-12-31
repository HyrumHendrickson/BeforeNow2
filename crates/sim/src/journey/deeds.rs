//! What the hero is in the middle of doing. There is one deed at a time, and
//! one clock for it, so whatever takes a moment is handled here and shown by
//! a pose in `art::hero`. Moving always breaks a deed off, save in a well or a waterfall.

use super::{foot, Event, Item, Journey};
use crate::{tune::*, Input};
use world::{Kind, Level, TILE};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Deed {
    Swing,
    Tune,
    /// Stooping to a fire: to give it the candle's flame, or to take one.
    Kindle,
    Catch,
    /// Resting by a fire. The clock starts once they are seated.
    Sit,
    /// Arms wide, while a ghost comes in.
    Take,
    /// Going down the well with this letter, and coming back up if the way is
    /// shut; and being poured out of the waterfall with this letter.
    Sink(char),
    Climb(char),
    Pour(char),
}

impl Journey {
    /// Seconds into this deed, if that is what the hero is doing.
    pub fn doing(&self, deed: Deed) -> Option<f32> {
        self.deed.filter(|d| d.0 == deed).map(|d| d.1)
    }

    /// Moves the deed in hand along. Gives back what is left of the input
    /// for the hero's legs.
    pub(super) fn carry_on(&mut self, lv: &Level, inp: Input, out: &mut Vec<Event>) -> Input {
        let stirred = inp.axis != 0.0 || self.hero.pressed(inp) || !self.hero.grounded;
        if stirred && self.deed.is_some_and(|d| d.0 != Deed::Swing) {
            self.deed = None;
        }
        let (act, talk) = (inp.act && !self.act, inp.talk && !self.talk);
        if let Some(t) = self.doing(Deed::Sit) {
            if t > SIT_DOWN && (act || talk) {
                out.push(Event::Pack);
            }
            return Input { axis: self.settle_down(lv, t, out), act: false, talk: false, ..inp };
        }
        self.deed = self.deed.map(|(d, t)| (d, t + DT));
        match self.deed {
            Some((Deed::Tune, t)) if t >= TUNE => {
                self.deed = None;
                self.heard(lv, out);
            }
            Some((Deed::Swing, t)) if t >= SWING => self.deed = None,
            Some((Deed::Kindle | Deed::Catch, t)) if t >= KINDLE => self.deed = None,
            Some((Deed::Take, t)) if t >= TAKE + 0.4 => self.deed = None,
            _ => {}
        }
        if act {
            match self.held {
                Item::Sword if self.deed.is_none() => self.deed = Some((Deed::Swing, 0.0)),
                Item::Pipes if self.deed.is_none() && self.hero.grounded => self.deed = Some((Deed::Tune, 0.0)),
                _ => {}
            }
        }
        inp
    }

    /// A tune played to its end is heard below ground.
    fn heard(&mut self, lv: &Level, out: &mut Vec<Event>) {
        let near = lv.ghost.is_some() && self.close(lv, Kind::Grave, EARSHOT);
        if near && self.ghost.is_none() && self.taken.is_none() && !self.freed.contains(&self.room) {
            self.ghost = Some(0.0);
            out.push(Event::GhostRises);
        }
    }

    /// Walks to a seat beside the fire, not in it, and sits. Being seated is
    /// what heals. Gives back which way to walk.
    fn settle_down(&mut self, lv: &Level, t: f32, out: &mut Vec<Event>) -> f32 {
        let Some(cell) = lv.find(Kind::Campfire) else { return 0.0 };
        let (fx, fy) = foot(cell);
        let nearer = if self.hero.x < fx { -1 } else { 1 };
        let level = (self.hero.y - fy).abs() < 4.0;
        let seat = beside(lv, cell, nearer).filter(|_| level).map_or(self.hero.x, |s| fx + s as f32 * SEAT);
        if t == 0.0 && (seat - self.hero.x).abs() > 7.0 {
            return (seat - self.hero.x).signum();
        }
        if self.hero.vx == 0.0 {
            if t == 0.0 {
                self.rest();
                out.push(Event::Rest);
            }
            self.hero.facing = if self.hero.x < fx { 1.0 } else { -1.0 };
            self.deed = Some((Deed::Sit, t + DT));
        }
        0.0
    }

    /// A ghost on its way in arrives whatever the hero does meanwhile.
    pub(super) fn welcome(&mut self, out: &mut Vec<Event>) {
        self.taken = self.taken.map(|(p, t)| (p, t + DT));
        if let Some((power, _)) = self.taken.filter(|&(_, t)| t >= TAKE) {
            self.receive();
            out.push(Event::GhostTaken(power));
        }
    }

    pub(super) fn receive(&mut self) {
        if let Some((power, _)) = self.taken.take() {
            self.hero.powers.give(power);
            self.freed.insert(self.room.clone());
        }
    }
}

/// Which side of something has level ground to be on, trying `first` first.
pub(super) fn beside(lv: &Level, (x, y): (i32, i32), first: i32) -> Option<i32> {
    let clear = |to: i32| (x.min(to)..=x.max(to)).all(|c| lv.floor(c, y + 1) && !lv.solid(c, y) && !lv.solid(c, y - 1));
    [first, -first].into_iter().find(|side| clear(x + side * ((SEAT as i32 + TILE / 2) / TILE)))
}
