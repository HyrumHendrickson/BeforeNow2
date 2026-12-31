//! What the hero is in the middle of doing. There is one deed at a time, and
//! one clock for it, so whatever takes a moment is handled here and shown by
//! a pose in `art::hero`. Moving breaks a deed off, unless it is one that arms can do while legs do
//! another, or the hero is in a well or a waterfall.

use super::{foot, Event, Journey};
use crate::{tune::*, Input};
use world::{Item, Kind, Level, Spell, TILE};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Deed {
    Swing,
    Throw,
    Tune,
    /// Holding a find up to the light.
    Show,
    /// Stooping to a fire: to give it the candle's flame, or to take one.
    Kindle,
    Catch,
    /// Resting by a fire. The clock starts once they are seated.
    Sit,
    /// Arms wide, while a ghost comes in.
    Take,
    /// Saying an incantation.
    Cast(Spell),
    /// Going through the door with this letter.
    Enter(char),
    /// Held in a creature's fist.
    Gripped,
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
        if stirred
            && self.deed.is_some_and(|d| !matches!(d.0, Deed::Swing | Deed::Throw | Deed::Cast(_) | Deed::Enter(_)))
        {
            self.deed = None;
        }
        let (acts, talk) = ([inp.act && !self.act[0], inp.act2 && !self.act[1]], inp.talk && !self.talk);
        if let Some(t) = self.doing(Deed::Sit) {
            if t > SIT_DOWN && (acts[0] || acts[1] || talk) {
                out.push(Event::Pack);
            }
            return Input { axis: self.settle_down(lv, t, out), act: false, act2: false, talk: false, ..inp };
        }
        self.deed = self.deed.map(|(d, t)| (d, t + DT));
        match self.deed {
            Some((Deed::Tune, t)) if t >= TUNE => {
                self.deed = None;
                self.heard(lv, out);
            }
            Some((Deed::Cast(_), t)) if t >= CAST => self.deed = None,
            Some((Deed::Enter(way), t)) => {
                self.cross(way, t, out);
                return Input::default();
            }
            Some((Deed::Swing, t)) if t >= SWING => self.deed = None,
            Some((Deed::Throw, t)) if t >= THROW => self.deed = None,
            Some((Deed::Show, _)) if self.find.is_none() || acts != [false; 2] => self.deed = None,
            Some((Deed::Kindle | Deed::Catch, t)) if t >= KINDLE => self.deed = None,
            Some((Deed::Take, t)) if t >= TAKE + 0.4 => self.deed = None,
            _ => {}
        }
        for (item, pressed) in self.held.into_iter().zip(acts) {
            if let Some(item) = item.filter(|_| pressed) {
                self.use_item(item, lv, out);
            }
        }
        let said = [inp.cast && !self.cast[0], inp.cast2 && !self.cast[1]];
        for (spell, _) in self.chant.into_iter().zip(said).filter(|s| s.1) {
            if let Some(spell) = spell {
                self.cast(spell, out);
            }
        }
        let up = |hand: usize, down: bool| down && self.held[hand] == Some(Item::Shield);
        let guard = (up(0, inp.act) || up(1, inp.act2)) && self.deed.is_none();
        Input { guard, ..inp }
    }

    /// The shield is not here: it works for as long as its key is down.
    fn use_item(&mut self, item: Item, lv: &Level, out: &mut Vec<Event>) {
        if self.deed.is_some() || self.hero.drowning > 0.0 {
            return;
        }
        match item {
            Item::Sword => self.deed = Some((Deed::Swing, 0.0)),
            Item::Boomerang if self.boomerang.is_none() => {
                self.deed = Some((Deed::Throw, 0.0));
                self.throw();
            }
            Item::Key => self.go_in(lv, out),
            Item::Pipes if self.hero.grounded => self.deed = Some((Deed::Tune, 0.0)),
            _ => {}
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
                self.rest(lv);
                out.push(Event::Rest);
            }
            self.hero.facing = if self.hero.x < fx { 1.0 } else { -1.0 };
            self.deed = Some((Deed::Sit, t + DT));
        }
        0.0
    }
}

/// Which side of something has level ground to be on, trying `first` first.
pub(super) fn beside(lv: &Level, (x, y): (i32, i32), first: i32) -> Option<i32> {
    let clear = |to: i32| (x.min(to)..=x.max(to)).all(|c| lv.floor(c, y + 1) && !lv.solid(c, y) && !lv.solid(c, y - 1));
    [first, -first].into_iter().find(|side| clear(x + side * ((SEAT as i32 + TILE / 2) / TILE)))
}
