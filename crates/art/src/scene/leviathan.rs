//! The leviathan and its arms, strung along curves from the water to wherever
//! their ends are.

use super::{Scene, Tex};
use crate::leviathan::{CELL, GRASP, HEAD_AT, HEAD_H, HEAD_W, THICK, THIN};
use crate::noise::{lerp, rnd};
use crate::Id;
use sim::foe::{Act, Blow, Breed, Foe};

type Pt = (f32, f32);

/// How far below its home a neck or an arm begins.
const ROOT: f32 = 70.0;

pub(super) fn along(p: [Pt; 4], t: f32) -> Pt {
    let u = 1.0 - t;
    let w = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t];
    (0..4).fold((0.0, 0.0), |s, i| (s.0 + p[i].0 * w[i], s.1 + p[i].1 * w[i]))
}

impl Scene<'_> {
    /// All of it, as seen through the water. What is above the surface is
    /// drawn again once the bridge is there.
    pub(super) fn deep_ones(&mut self) {
        let Some(j) = self.cast.journey else { return };
        for f in j.foes.iter().filter(|f| matches!(f.breed, Breed::Leviathan | Breed::Tentacle)) {
            if f.act == Act::Still {
                self.asleep(f);
            } else {
                self.strung(f);
            }
        }
    }

    pub(super) fn strung(&mut self, f: &Foe) {
        if f.act == Act::Beaten && f.time > 2.6 {
            return;
        }
        if f.breed == Breed::Leviathan {
            self.head(f);
        } else {
            self.arm(f);
        }
    }

    /// Something down there opens an eye now and then.
    fn asleep(&mut self, f: &Foe) {
        if f.breed == Breed::Leviathan {
            let open = ((self.view.time * 0.5).sin() * 3.0 - 1.6).clamp(0.0, 1.0);
            for (dx, dy) in [(-16.0, 74.0), (9.0, 70.0), (27.0, 80.0)] {
                self.shine(Id::Ghostlight, (f.x + dx) as i32, (f.y + dy) as i32, (open * 130.0) as u8, 34.0);
            }
        }
    }

    /// One strand of segments, `from` thick at its root and `to` at its end.
    pub(super) fn strand(&mut self, sheet: Id, p: [Pt; 4], from: f32, to: f32, taper: f32) {
        let far = |a: Pt, b: Pt| (a.0 - b.0).hypot(a.1 - b.1);
        let long = far(p[0], p[1]) + far(p[1], p[2]) + far(p[2], p[3]);
        // Hide is ringed; bark is not, and wants them closer.
        let apart = if sheet == Id::Segments { 5.0 } else { 2.0 };
        let n = (long / apart).clamp(12.0, 220.0) as i32;
        for line in [1, 0] {
            for i in 0..=n {
                let t = i as f32 / n as f32;
                let (x, y) = along(p, t);
                let r = lerp(from, to, t.powf(taper)).round() as i32;
                let cell = r.clamp(THIN, THICK) - THIN;
                let at = (x.round() as i32 - CELL / 2, y.round() as i32 - CELL / 2);
                self.put(Tex::Art(sheet), [cell * CELL, line * CELL, CELL, CELL], at.0, at.1, false, 255);
            }
        }
    }

    fn arm(&mut self, f: &Foe) {
        let (x, y, tip) = (f.x, f.y, f.tip);
        let wave = (f.life * 2.1 + x).sin();
        // It stands up out of the water first, and only then goes anywhere.
        let rise = (y - tip.1).clamp(-30.0, 150.0);
        let p = [
            (x, y + ROOT),
            (x + wave * 10.0, y - 30.0 - rise * 0.35),
            (tip.0 - f.facing * (26.0 + wave * 16.0), tip.1 - 34.0 + rise * 0.22),
            tip,
        ];
        self.strand(Id::Segments, p, 15.0, 4.0, 1.15);
        let grasping = matches!(f.act, Act::Wind(Blow::Grab) | Act::Strike(Blow::Grab) | Act::Spent(Blow::Grab));
        // Suckers down the side it reaches with.
        for i in 4..17 {
            let t = i as f32 / 18.0;
            let ((ax, ay), (bx, by)) = (along(p, t), along(p, t + 0.02));
            let len = (bx - ax).hypot(by - ay).max(0.1);
            let r = lerp(15.0, 4.0, t.powf(1.15)) * 0.45 * f.facing;
            let (sx, sy) = (ax - (by - ay) / len * r, ay + (bx - ax) / len * r);
            let at = (sx.round() as i32 - GRASP / 2, sy.round() as i32 - GRASP / 2);
            self.put(Tex::Art(Id::Grasps), [0, 0, GRASP, GRASP], at.0, at.1, false, 255);
        }
        if grasping {
            let at = (tip.0.round() as i32 - GRASP / 2, tip.1.round() as i32 - GRASP / 2);
            self.put(Tex::Art(Id::Grasps), [GRASP, 0, GRASP, GRASP], at.0, at.1, false, 255);
        }
        self.light(tip.0, tip.1, 84.0, 0.75);
        self.light(x, y - 40.0, 90.0, 0.7);
        self.foam(f, 20.0);
        if f.act == Act::Spent(Blow::Lash) && f.time < 0.5 {
            self.dust(x + f.facing * 80.0, y, f.time / 0.5, 80.0, 20);
        }
        if f.struck < 0.45 {
            self.chaff(tip.0.clamp(x - 50.0, x + 50.0), y - 30.0, f.struck, 12, 0.45);
        }
    }

    fn head(&mut self, f: &Foe) {
        let (x, y, tip) = (f.x, f.y, f.tip);
        let flinch = if f.struck < 0.12 && !self.view.calm { ((f.struck * 90.0) as i32 % 3 - 1) * 3 } else { 0 };
        let back = (tip.0 - f.facing * 34.0, tip.1 + 14.0);
        let p =
            [(x, y + ROOT + 30.0), (x - f.facing * 60.0, y - 10.0), (back.0 - f.facing * 46.0, back.1 + 26.0), back];
        self.strand(Id::Segments, p, 29.0, 21.0, 1.0);
        let face = match f.act {
            Act::Strike(_) => 2,
            Act::Waking if f.time > 0.7 && f.time < 2.2 => 1,
            Act::Wind(Blow::Breath | Blow::Bite) => 1,
            Act::Spent(_) | Act::Beaten => 3,
            _ => 0,
        };
        let left = f.facing < 0.0;
        let dx = if left { HEAD_W - HEAD_AT.0 } else { HEAD_AT.0 };
        let at = (tip.0.round() as i32 - dx + flinch, tip.1.round() as i32 - HEAD_AT.1);
        self.put(Tex::Art(Id::Leviathan), [face * HEAD_W, 0, HEAD_W, HEAD_H], at.0, at.1, left, 255);
        self.light(tip.0, tip.1, 170.0, 0.9);
        self.light(x, y - 30.0, 110.0, 0.7);
        if face == 1 || face == 2 {
            let (mx, my) = (tip.0 + f.facing * 34.0, tip.1 + 16.0);
            let glow = if face == 2 { 230.0 } else { 90.0 + 130.0 * f.share() };
            self.shine(Id::Firelight, mx as i32, my as i32, glow as u8, 150.0);
        }
        self.foam(f, 44.0);
        if f.struck < 0.5 {
            self.chaff(tip.0, tip.1, f.struck, 18, 0.5);
        }
        if let Some(h) = self.hero.filter(|_| f.rang < 0.2) {
            self.chaff(h.x + h.facing * 34.0, h.y - 22.0, f.rang, 7, 0.2);
        }
    }

    /// Water broken by whatever comes up through it.
    fn foam(&mut self, f: &Foe, wide: f32) {
        for i in 0..(wide / 3.0) as i32 {
            let t = (self.view.time * (0.9 + 0.5 * rnd(i, 0, 57)) + rnd(i, 1, 57)).fract();
            let dx = (rnd(i, 2, 57) - 0.5) * wide * 2.4;
            let up = 9.0 + 12.0 * rnd(i, 3, 57);
            self.mote(9, f.x + dx * (0.6 + 0.4 * t), f.y + 2.0 - up * 4.0 * t * (1.0 - t), false, 210.0 * (1.0 - t));
        }
    }
}
