//! Creatures, what they throw, and what flies off them.

use super::{Scene, Tex};
use crate::flare::{BALLS, BALL_H, BALL_W, BLAST, BLASTS, PUFF};
use crate::noise::rnd;
use crate::rubble::{CHIPS, HEAVES, RIPPLE_H, RIPPLE_W, ROCK, TURNS};
use crate::{scarecrow, troll, Id};
use sim::foe::{Act, Blow, Breed, Foe, Shot, Sort, SHARDS};
use sim::tune::FIREBALL_BURST;

/// The share of his waking that the troll spends still sitting, and of his
/// fall after which he is stone again.
const SITTING: f32 = 0.42;
const SETTLED: f32 = 0.86;

impl Scene<'_> {
    pub(super) fn foes(&mut self) {
        let Some(j) = self.cast.journey else { return };
        for f in &j.foes {
            match f.breed {
                Breed::Scarecrow => self.scarecrow(f),
                Breed::Troll if f.act != Act::Still => self.troll(f),
                Breed::Elder if f.act != Act::Still => self.elder(f),
                Breed::Bough => self.bough(f),
                Breed::Troll | Breed::Elder => {}
                Breed::Leviathan | Breed::Tentacle if f.act == Act::Still => {}
                Breed::Leviathan | Breed::Tentacle => {
                    // Below the bridge they have been drawn already.
                    self.clip = Some(f.y as i32);
                    self.strung(f);
                    self.clip = None;
                }
            }
        }
        j.shots.iter().for_each(|s| self.shot(s));
    }

    fn scarecrow(&mut self, f: &Foe) {
        let gone = if f.act == Act::Beaten { (f.time - scarecrow::APART - 0.8) / 0.6 } else { 0.0 };
        if gone >= 1.0 {
            return;
        }
        let alpha = (255.0 * (1.0 - gone.max(0.0))) as u8;
        let src = [scarecrow::frame(f) * scarecrow::W, 0, scarecrow::W, scarecrow::H];
        let (x, y) = (f.x.round() as i32, f.y.round() as i32);
        self.put(Tex::Art(Id::Scarecrow), src, x - scarecrow::W / 2, y - scarecrow::FOOT, f.facing < 0.0, alpha);
        if f.struck < 0.6 {
            self.chaff(f.x, f.y - 34.0, f.struck, 14, 0.6);
        }
    }

    /// Bits thrown out from a point, falling as they go.
    pub(super) fn chaff(&mut self, x: f32, y: f32, t: f32, n: i32, long: f32) {
        for i in 0..n {
            let (side, lift) = ((rnd(i, 0, 51) - 0.5) * 150.0, 40.0 + 90.0 * rnd(i, 1, 51));
            self.mote(1, x + side * t, y - lift * t + 260.0 * t * t, false, 255.0 * (1.0 - t / long));
        }
    }

    pub(super) fn dust(&mut self, x: f32, y: f32, t: f32, wide: f32, n: i32) {
        for i in 0..n {
            let way = rnd(i, 0, 52) * 2.0 - 1.0;
            let (dx, dy) = (way * wide * (0.3 + t), -26.0 * rnd(i, 1, 52) * t - 2.0);
            self.mote(5, x + dx, y + dy, false, 255.0 * (1.0 - t).max(0.0));
        }
    }

    fn troll(&mut self, f: &Foe) {
        let (t, left) = (f.share(), f.facing < 0.0);
        let (x, y) = (f.x.round() as i32, f.y.round() as i32);
        let stone = (f.act == Act::Waking && t < SITTING) || (f.act == Act::Beaten && t > SETTLED);
        // A cut shows as a flinch.
        let flinch = if f.struck < 0.12 && !self.view.calm { ((f.struck * 90.0) as i32 % 3 - 1) * 2 } else { 0 };
        if stone {
            let shake =
                if f.act == Act::Waking && !self.view.calm { (f.time * 70.0).sin() * 2.2 * t / SITTING } else { 0.0 };
            let (w, h) = (self.art.get(Id::Troll).w, self.art.get(Id::Troll).h);
            self.put(Tex::Art(Id::Troll), [0, 0, w, h], x - w / 2 + shake as i32, y - h + 2, left, 255);
        } else {
            let (cx, cy) = troll::cell(f, self.view.time, SITTING);
            let src = [cx, cy, troll::W, troll::H];
            self.put(Tex::Art(Id::TrollAwake), src, x - troll::W / 2 + flinch, y - troll::FOOT, left, 255);
        }
        match f.act {
            Act::Waking => {
                for i in 0..16 {
                    let s = (f.time * 0.9 + rnd(i, 0, 53)).fract();
                    let dx = (rnd(i, 1, 53) - 0.5) * 100.0;
                    self.mote(5, f.x + dx, f.y - 96.0 + s * 92.0, false, 230.0 * (1.0 - s));
                }
            }
            Act::Spent(Blow::Smash) if f.time < 0.7 => self.dust(f.x + 72.0 * f.facing, f.y, f.time / 0.7, 90.0, 26),
            Act::Beaten if t > 0.5 => self.dust(f.x, f.y, (t - 0.5) * 2.0, 110.0, 26),
            Act::Wind(Blow::Rock) if t > 0.45 => {
                if let Some((rx, ry)) = f.hand() {
                    self.boulder(rx - 9.0 * f.facing, ry - 12.0, 0, 255.0);
                }
            }
            _ => {}
        }
        if f.open() && f.act != Act::Beaten {
            // The one moment a blade is any use, so it has to be seen.
            let pulse = 150.0 + 70.0 * (f.time * 11.0).sin();
            self.shine(Id::Glow, x + (10.0 * f.facing) as i32, y - 70, pulse as u8, 110.0);
        }
        if f.struck < 0.5 {
            self.chaff(f.x + 14.0 * f.facing, f.y - 60.0, f.struck, 16, 0.5);
        }
        if let Some(h) = self.hero.filter(|_| f.rang < 0.2) {
            let at = h.x + h.facing * 34.0;
            self.chaff(at, h.y - 22.0, f.rang, 7, 0.2);
        }
    }

    fn boulder(&mut self, x: f32, y: f32, cell: i32, alpha: f32) {
        let src = [cell * ROCK, 0, ROCK, ROCK];
        let half = (ROCK / 2) as f32;
        self.put(Tex::Art(Id::Boulder), src, (x - half) as i32, (y - half) as i32, false, alpha as u8);
    }

    fn puff(&mut self, x: f32, y: f32, cell: i32) {
        let (x, y) = (x.round() as i32, y.round() as i32);
        self.put(Tex::Art(Id::Puff), [cell * PUFF, 0, PUFF, PUFF], x - PUFF / 2, y - PUFF / 2, false, 255);
        self.light(x as f32, y as f32, 52.0, 0.5);
    }

    /// What the hero throws at them, and how it ends.
    pub(super) fn fireballs(&mut self) {
        let Some(j) = self.cast.journey else { return };
        for b in &j.fireballs {
            let (x, y) = (b.x.round() as i32, b.y.round() as i32);
            if let Some(t) = b.burst {
                let k = t / FIREBALL_BURST;
                let cell = ((k * BLASTS as f32) as i32).min(BLASTS - 1);
                self.shine(Id::Firelight, x, y, (255.0 * (1.0 - k)).max(0.0) as u8, 260.0);
                let at = (x - BLAST / 2, y - BLAST / 2);
                self.put(Tex::Art(Id::Blast), [cell * BLAST, 0, BLAST, BLAST], at.0, at.1, false, 255);
                self.chaff(b.x, b.y, t, 18, FIREBALL_BURST);
                continue;
            }
            self.shine(Id::Firelight, x, y, 235, 200.0);
            let (cell, left) = (self.beat(16.0) % BALLS, b.leftward());
            let nose = if left { 18 } else { BALL_W - 18 };
            self.put(Tex::Art(Id::Fireball), [cell * BALL_W, 0, BALL_W, BALL_H], x - nose, y - BALL_H / 2, left, 255);
        }
    }

    fn shot(&mut self, s: &Shot) {
        if let (Some(t), Sort::Flame) = (s.broken, s.sort) {
            // It lies where it landed, and goes out.
            return self.puff(s.x, s.y - 3.0, 2 + ((t / SHARDS * 5.0) as i32).min(3));
        }
        if let (Some(t), Sort::Acorn | Sort::Root) = (s.broken, s.sort) {
            return self.chaff(s.x, s.y, t, 9, SHARDS);
        }
        if let Some(t) = s.broken {
            let fade = 255.0 * (1.0 - t / SHARDS);
            for i in 0..if s.sort == Sort::Boulder { 9 } else { 3 } {
                let (side, lift) = ((rnd(i, 0, 54) - 0.5) * 170.0, 60.0 + 100.0 * rnd(i, 1, 54));
                let dy = (420.0 * t * t - lift * t).min(6.0);
                self.boulder(s.x + side * t, s.y + dy, TURNS + i % CHIPS, fade);
            }
            return self.dust(s.x, s.y + 6.0, t / SHARDS, 30.0, 8);
        }
        match s.sort {
            Sort::Root => self.root(s),
            Sort::Acorn => self.acorn(s),
            Sort::Flame => self.puff(s.x, s.y, ((s.time * 9.0) as i32).min(3)),
            Sort::Boulder => self.boulder(s.x, s.y, (s.time * 14.0) as i32 % TURNS, 255.0),
            Sort::Ripple => {
                let src = [(s.time * 16.0) as i32 % HEAVES * RIPPLE_W, 0, RIPPLE_W, RIPPLE_H];
                let (x, y) = (s.x as i32 - RIPPLE_W / 2, s.y as i32 - RIPPLE_H + 3);
                self.put(Tex::Art(Id::Ripple), src, x, y, false, 255);
            }
        }
    }
}
