//! The elder tree, its boughs, and what it sends out of the ground.

use super::{leviathan::along, Scene, Tex};
use crate::elder::{H, NUT, ROOT_H, ROOT_W, SEASONS, TWIG, W};
use crate::noise::rnd;
use crate::Id;
use sim::foe::{
    elder::{RUSTLE, STAND, STIR, SUNK},
    Act, Blow, Breed, Foe, Shot,
};

/// The share of its fall after which it is only a dead tree.
const SETTLED: f32 = 0.9;

impl Scene<'_> {
    /// Its leaves turn, and then go, as it is cut down.
    fn season(&self) -> i32 {
        let foes = self.cast.journey.map(|j| &j.foes);
        let tree = foes.and_then(|f| f.iter().find(|f| f.breed == Breed::Elder));
        match tree.map_or(1.0, Foe::whole) {
            w if w > 0.68 => 0,
            w if w > 0.34 => 1,
            w if w > 0.0 => 2,
            _ => SEASONS - 1,
        }
    }

    pub(super) fn elder(&mut self, f: &Foe) {
        let (x, y, t) = (f.x.round() as i32, f.y.round() as i32, f.share());
        if f.act == Act::Beaten && t > SETTLED {
            return self.put(Tex::Art(Id::Elder), [W, 0, W, H], x - W / 2, y - H + 2, false, 255);
        }
        let season = self.season();
        let strong = match f.act {
            Act::Waking => 2.5,
            Act::Wind(Blow::Shed) | Act::Strike(Blow::Shed) => 3.5,
            Act::Beaten => 3.0,
            _ if f.struck < 0.15 => 2.0,
            _ => 0.0,
        };
        let shake = if self.view.calm { 0.0 } else { (f.life * 52.0).sin() * strong };
        let sway = (self.view.time * 0.8).sin() * 1.6 + shake;
        let face = match f.act {
            Act::Beaten => 2,
            Act::Waking if t > 0.45 => 1,
            Act::Wind(_) | Act::Strike(_) => 1,
            _ => 0,
        };
        let (cx, top) = (x - W / 2, y - H + 2);
        self.put(Tex::Art(Id::ElderCrown), [season * W, 0, W, H], cx + sway.round() as i32, top, false, 255);
        self.put(Tex::Art(Id::ElderTrunk), [face * W, 0, W, H], cx, top, false, 255);
        self.put(Tex::Art(Id::ElderCrown), [season * W, H, W, H], cx + (sway * 1.4).round() as i32, top, false, 255);
        self.leaves(f, season, strong);
        if face < 2 {
            self.light(f.x, f.y - 88.0, 70.0, 0.7);
        }
        if f.struck < 0.5 {
            self.chaff(f.x, f.y - 40.0, f.struck, 14, 0.5);
        }
    }

    /// They come down all the time, and faster when it is shaken.
    fn leaves(&mut self, f: &Foe, season: i32, strong: f32) {
        let n = [8, 18, 26, 6][season as usize] + (strong * 9.0) as i32;
        for i in 0..n {
            let t = (self.view.time * (0.16 + 0.10 * rnd(i, 0, 60)) + rnd(i, 1, 60)).fract();
            let x = f.x + (rnd(i, 2, 60) - 0.5) * 320.0 + (t * 9.0 + i as f32).sin() * 12.0;
            let y = f.y - 170.0 + t * 168.0 - rnd(i, 3, 60) * 30.0 * (1.0 - t);
            self.mote(if season == 0 { 4 } else { 10 }, x, y, i % 2 == 0, 255.0 * (1.0 - t.powi(6)));
        }
    }

    pub(super) fn bough(&mut self, f: &Foe) {
        if matches!(f.act, Act::Still) || (f.act == Act::Beaten && f.share() > SETTLED) {
            return;
        }
        let (x, y, tip, side) = (f.x, f.y, f.tip, f.facing);
        // Out from under the crown, over an elbow, and down.
        let p = [
            (x + side * 16.0, y - 126.0),
            (x + side * 62.0, y - 168.0),
            (tip.0 - side * 26.0, tip.1.min(y - 40.0) - 54.0),
            tip,
        ];
        self.strand(Id::Boughs, p, 12.0, 4.0, 1.0);
        let season = self.season();
        for (t, flip) in [(0.46, true), (0.74, false), (1.0, true)] {
            let (tx, ty) = along(p, t);
            let at = (tx.round() as i32 - TWIG / 2, ty.round() as i32 - TWIG / 2);
            self.put(Tex::Art(Id::Twigs), [season * TWIG, 0, TWIG, TWIG], at.0, at.1, flip == (side < 0.0), 255);
        }
        if f.act == Act::Strike(Blow::Rake) && f.share() > 0.16 {
            self.dust(tip.0 + side * 14.0, y, (f.time * 3.0).fract(), 30.0, 12);
        }
    }

    pub(super) fn root(&mut self, s: &Shot) {
        let (x, y) = (s.x.round() as i32, s.y.round() as i32);
        // Earth heaves before anything comes out of it.
        if s.time < STIR {
            for i in 0..14 {
                let t = (s.time * 3.0 + rnd(i, 0, 61)).fract();
                let dx = (rnd(i, 1, 61) - 0.5) * 26.0;
                let lift = (4.0 + 12.0 * s.time / STIR) * 4.0 * t * (1.0 - t);
                self.mote(11, s.x + dx, s.y - lift, false, 255.0);
            }
            return;
        }
        let out = ((s.time - STIR) / 0.07).min(1.0);
        let back = ((s.time - STIR - STAND) / (SUNK - STIR - STAND)).clamp(0.0, 1.0);
        let up = (ROOT_H as f32 * out * (1.0 - back * back)) as i32;
        let cell = (s.x as i32).rem_euclid(3);
        self.put(Tex::Art(Id::Roots), [cell * ROOT_W, 0, ROOT_W, up], x - ROOT_W / 2, y - up + 2, false, 255);
        self.dust(s.x, s.y, (s.time - STIR) * 2.0, 26.0, 10);
    }

    pub(super) fn acorn(&mut self, s: &Shot) {
        if s.time < 0.0 {
            return;
        }
        let rustle = if s.time < RUSTLE { ((s.time * 60.0).sin() * 2.0) as i32 } else { 0 };
        let half = NUT / 2;
        self.put(Tex::Art(Id::Acorn), [0, 0, NUT, NUT], s.x as i32 - half + rustle, s.y as i32 - half, false, 255);
        // A thread of falling leaf shows where it will land.
        for i in 0..6 {
            let t = (s.time * 1.2 + i as f32 / 6.0).fract();
            self.mote(4, s.x + (t * 9.0 + i as f32).sin() * 4.0, s.y + 10.0 + t * 60.0, i % 2 == 0, 200.0 * (1.0 - t));
        }
    }
}
