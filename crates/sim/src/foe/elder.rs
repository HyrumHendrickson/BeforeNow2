//! The oldest tree in the valley. It cannot take a step, and has no need to:
//! its roots come up wherever somebody stands, its crown lets go of what it
//! carries, and its boughs rake the ground clean. It can be cut at any time,
//! for whoever can stay close.

use super::{Act, Blow, Breed, Foe, Shot};
use crate::{tune::*, Hero};

/// How high above the ground the crown lets its acorns go.
const CROWN: f32 = 190.0;
/// How long a root moves under the earth before it breaks through, how long it
/// stands, and when it has gone back.
pub const STIR: f32 = 0.58;
pub const STAND: f32 = 0.42;
pub const SUNK: f32 = 1.30;
/// How long an acorn hangs, rustling, before it drops.
pub const RUSTLE: f32 = 0.55;

/// The boughs do whatever the tree does, one of them at a time.
pub fn conduct(foes: &mut [Foe]) {
    let Some(tree) = foes.iter().find(|f| f.breed == Breed::Elder).cloned() else { return };
    for f in foes.iter_mut().filter(|f| f.breed == Breed::Bough) {
        let raking = matches!(tree.act, Act::Wind(Blow::Rake) | Act::Strike(Blow::Rake) | Act::Spent(Blow::Rake));
        let act = if raking && tree.facing != f.facing { Act::Ready } else { tree.act };
        if act != f.act {
            f.begin(act);
        }
        f.aim = tree.aim;
        // Its time is the tree's, which hurries when it is hurt.
        f.time = tree.time;
        f.pace = tree.haste();
    }
}

impl Foe {
    pub(super) fn reach_up(&mut self) {
        let (f, x, y, t) = (self.facing, self.x, self.y, self.share());
        let slow = self.life * 1.1 + f;
        let (to, pull) = match self.act {
            Act::Wind(Blow::Rake) => ((x + f * 104.0, y - 186.0), 7.0),
            // Down beyond them, and then in along the ground.
            Act::Strike(Blow::Rake) if t < 0.22 => ((x + f * self.aim, y - 12.0), 26.0),
            Act::Strike(Blow::Rake) => ((x + f * (self.aim + (46.0 - self.aim) * (t - 0.22) / 0.78), y - 12.0), 30.0),
            Act::Spent(Blow::Rake) if t < 0.75 => ((x + f * 46.0, y - 10.0), 12.0),
            Act::Wind(Blow::Roots) | Act::Strike(Blow::Roots) => ((x + f * 74.0, y - 60.0), 5.0),
            Act::Wind(Blow::Shed) | Act::Strike(Blow::Shed) => {
                ((x + f * (112.0 + (self.life * 40.0).sin() * 12.0), y - 168.0), 9.0)
            }
            Act::Beaten => ((x + f * 60.0, y - 14.0), 1.6),
            _ => ((x + f * (116.0 + slow.sin() * 9.0), y - 104.0 + (slow * 1.6).sin() * 9.0), 4.0),
        };
        let k = 1.0 - (-pull * DT).exp();
        self.tip = (self.tip.0 + (to.0 - self.tip.0) * k, self.tip.1 + (to.1 - self.tip.1) * k);
    }

    pub(super) fn brood(&mut self, hero: &Hero, shots: &mut Vec<Shot>) {
        let (t, done, rage) = (self.time, self.share() >= 1.0, self.haste() < 1.0);
        let dx = hero.x - self.x;
        match self.act {
            Act::Waking | Act::Spent(_) if done => self.begin(Act::Ready),
            Act::Ready => {
                let level = (-40.0..170.0).contains(&(self.y - hero.y));
                if t < if rage { 0.45 } else { 0.85 } || dx.abs() > TROLL_SIGHT || !level {
                    return;
                }
                self.turn_to(hero.x);
                self.begin(Act::Wind(match self.turns % 3 {
                    0 => Blow::Roots,
                    1 if dx.abs() < 215.0 => Blow::Rake,
                    1 => Blow::Roots,
                    _ => Blow::Shed,
                }));
            }
            Act::Wind(b) => {
                if self.share() < 0.6 {
                    self.turn_to(hero.x);
                    self.aim = (dx.abs() + 60.0).clamp(130.0, 230.0);
                }
                if done {
                    self.begin(Act::Strike(b));
                }
            }
            Act::Strike(b) => {
                let gap = if rage { 0.21 } else { 0.32 };
                let due = |t: f32| (t / gap) as i32;
                if b == Blow::Roots && due(t) != due(t - DT) {
                    // Every other one comes up where they are going.
                    let lead = if due(t) % 2 == 0 { hero.vx * 0.45 } else { 0.0 };
                    shots.push(Shot::root(hero.x + lead, self.y));
                }
                if b == Blow::Shed && t <= DT * 1.5 {
                    let n = if rage { 8 } else { 5 };
                    shots.extend((0..n).map(|i| {
                        let uneven = ((i * 7 + self.turns as i32 * 3) % 5 - 2) as f32 * 5.0;
                        let x = hero.x + (i - n / 2) as f32 * 40.0 + uneven;
                        Shot::acorn(x, self.y - CROWN, (i * 3 % n) as f32 * 0.09)
                    }));
                }
                if done {
                    self.begin(Act::Spent(b));
                }
            }
            _ => {}
        }
    }
}
