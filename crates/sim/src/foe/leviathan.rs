//! It was here before the lake. Four arms and a head, each a creature of its
//! own that rises from the same home. While any arm is left the head only
//! watches; after that there is nothing between the hero and what it breathes.

use super::{ease, Act, Blow, Breed, Foe, Shot};
use crate::{tune::*, Hero};

/// Where each arm comes up, from the middle of the lake.
pub const ARMS: [f32; 4] = [-86.0, 86.0, -226.0, 226.0];
/// How far below its home whatever has not risen waits.
const BELOW: f32 = 90.0;
/// How far an arm falls along the ground, and how far one can grasp.
pub const LENGTH: f32 = 128.0;

/// Lets the arms take turns, so that there is always one to watch and never
/// more than can be watched. The fewer are left, the less they wait.
pub fn conduct(foes: &mut [Foe], hero: &Hero) {
    let Some(head) = foes.iter().position(|f| f.breed == Breed::Leviathan) else { return };
    if matches!(foes[head].act, Act::Still | Act::Waking | Act::Beaten) {
        return;
    }
    let arm = |f: &&mut Foe| f.breed == Breed::Tentacle && f.act != Act::Beaten;
    let left = foes.iter_mut().filter(arm).count();
    if left == 0 {
        if !foes[head].roused {
            foes[head].roused = true;
            foes[head].begin(Act::Waking);
        }
        return;
    }
    let busy = foes.iter_mut().filter(arm).any(|f| !matches!(f.act, Act::Ready | Act::Spent(_)));
    let rest = 0.45 + 0.25 * left as f32;
    let turn = foes[head].turns;
    let near = |f: &Foe| (f.x - hero.x).abs();
    let ready = |f: &&mut Foe| f.breed == Breed::Tentacle && f.act == Act::Ready && f.time > rest && near(f) < REACH;
    let level = (hero.y - foes[head].y).abs() < 110.0;
    let next = foes.iter_mut().filter(ready).min_by(|a, b| near(a).total_cmp(&near(b)));
    if let Some(f) = next.filter(|_| !busy && level) {
        f.turn_to(hero.x);
        f.begin(Act::Wind(if turn % 3 == 1 { Blow::Grab } else { Blow::Lash }));
        // What it will do with whoever it catches: under, then away, by turns.
        f.turns = turn / 3;
        foes[head].turns += 1;
    }
}

/// How far off an arm still thinks it worth trying.
const REACH: f32 = 170.0;

impl Foe {
    /// Moves the tip of an arm, or the head, towards where it means to be.
    fn drift(&mut self, to: (f32, f32), pull: f32) {
        let k = 1.0 - (-pull * DT).exp();
        self.tip.0 += (to.0 - self.tip.0) * k;
        self.tip.1 += (to.1 - self.tip.1) * k;
    }

    pub(super) fn surface(&mut self) {
        self.tip = (self.x, self.y + BELOW);
    }

    pub(super) fn writhe(&mut self, hero: &Hero) {
        let (t, f, x, y) = (self.time, self.facing, self.x, self.y);
        let slow = self.life * 1.3 + x * 0.02;
        let sway = (x + slow.sin() * 24.0, y - 104.0 + (slow * 1.7).sin() * 9.0);
        let (to, pull) = match self.act {
            Act::Still => ((x, y + BELOW), 9.0),
            Act::Waking | Act::Ready => (sway, 4.0),
            Act::Wind(Blow::Lash) => ((x - f * 44.0, y - 138.0), 7.0),
            Act::Strike(Blow::Lash) => ((x + f * LENGTH, y - 9.0), 34.0),
            Act::Spent(Blow::Lash) if t < 1.3 => ((x + f * LENGTH, y - 9.0), 20.0),
            Act::Wind(Blow::Grab) => ((x + f * 34.0, y - 134.0), 7.0),
            Act::Strike(Blow::Grab) => ((self.aim, y - 16.0), 13.0),
            Act::Spent(Blow::Grab) if t < 0.8 => ((self.aim, y - 12.0), 12.0),
            // Up for a moment, so that it can be seen what is coming.
            Act::Wind(Blow::Drown) if t < 0.45 => ((x + f * 20.0, y - 92.0), 9.0),
            Act::Wind(Blow::Drown) => ((x, y + 96.0), 5.0),
            Act::Strike(Blow::Drown) => ((x, y - 40.0), 16.0),
            Act::Wind(Blow::Hurl) => ((x - f * 40.0, y - 128.0), 6.0),
            Act::Strike(Blow::Hurl) => ((x + f * 84.0, y - 96.0), 22.0),
            Act::Beaten if t < 0.9 => ((x + (t * 34.0).sin() * 46.0, y - 80.0), 12.0),
            Act::Beaten => ((x, y + BELOW + 30.0), 2.6),
            _ => (sway, 5.0),
        };
        self.drift(to, pull);
        let done = self.share() >= 1.0;
        match self.act {
            Act::Waking if t > 1.8 => self.begin(Act::Ready),
            Act::Wind(Blow::Grab) if self.share() < 0.75 => {
                self.turn_to(hero.x);
                self.aim = hero.x.clamp(x - LENGTH, x + LENGTH);
            }
            Act::Wind(Blow::Lash) if self.share() < 0.4 => self.turn_to(hero.x),
            Act::Wind(b) if done => self.begin(Act::Strike(b)),
            Act::Strike(b) if done => self.begin(Act::Spent(b)),
            Act::Spent(_) if done => self.begin(Act::Ready),
            _ => {}
        }
    }

    pub(super) fn loom(&mut self, hero: &Hero, shots: &mut Vec<Shot>) {
        let (t, f, x, y) = (self.time, self.facing, self.x, self.y);
        let slow = self.life * 0.9;
        let bare = self.roused;
        let high = if bare { 104.0 } else { 122.0 };
        let sway = (x + slow.sin() * 16.0, y - high + (slow * 1.4).sin() * 6.0);
        let (to, pull) = match self.act {
            Act::Still => ((x, y + BELOW + 40.0), 9.0),
            Act::Wind(Blow::Breath) => ((x - f * 26.0, y - 124.0), 4.0),
            Act::Strike(Blow::Breath) => ((x + f * 6.0, y - 112.0), 6.0),
            Act::Wind(Blow::Bite) => ((x - f * 34.0, y - 128.0), 7.0),
            Act::Strike(Blow::Bite) => ((x + f * 48.0, y - 28.0), 24.0),
            Act::Spent(_) if self.share() < 0.85 => ((x + f * 54.0, y - 30.0), 5.0),
            Act::Beaten if t < 1.6 => ((x + (t * 26.0).sin() * 30.0, y - 100.0), 9.0),
            Act::Beaten => ((x, y + BELOW + 60.0), 1.6),
            _ => (sway, 3.0),
        };
        self.drift(to, pull);
        let done = self.share() >= 1.0;
        match self.act {
            Act::Waking if t > if bare { 1.5 } else { 2.6 } => self.begin(Act::Ready),
            Act::Ready => {
                self.turn_to(hero.x);
                let far = (hero.x - x).abs();
                if bare && t > 0.7 * self.haste() && far < TROLL_SIGHT && (hero.y - y).abs() < 130.0 {
                    self.begin(Act::Wind(if far < 74.0 { Blow::Bite } else { Blow::Breath }));
                }
            }
            Act::Wind(b) => {
                if self.share() < 0.6 {
                    self.turn_to(hero.x);
                    // The fire starts beyond them, and is drawn in.
                    self.aim = ((hero.x - x).abs() + 70.0).clamp(150.0, 320.0);
                }
                if done {
                    self.begin(Act::Strike(b));
                }
            }
            Act::Strike(Blow::Breath) => {
                let puff = |t: f32| (t / PUFF) as i32;
                if puff(t) != puff(t - DT) {
                    let from = (self.tip.0 + f * 30.0, self.tip.1 + 14.0);
                    shots.push(Shot::flame(from, (x + f * ease(self.aim, 62.0, self.share()), y - 4.0)));
                }
                if done {
                    self.begin(Act::Spent(Blow::Breath));
                }
            }
            Act::Strike(b) if done => self.begin(Act::Spent(b)),
            Act::Spent(_) if done => self.begin(Act::Ready),
            _ => {}
        }
    }
}

/// Seconds between one breath of flame and the next.
const PUFF: f32 = 0.045;
