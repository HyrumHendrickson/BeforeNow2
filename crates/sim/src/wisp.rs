//! Will o' the wisps. They drift about their haunt and show themselves only
//! now and then. Walk towards one and it glides away, then goes out.

use crate::tune::*;
use world::{Kind, Level, TILE};

/// Seconds a frightened wisp stays dark.
const SULK: f32 = 5.0;

#[derive(Clone, Debug)]
pub struct Wisp {
    pub x: f32,
    pub y: f32,
    /// 0 unseen, 1 bright.
    pub glow: f32,
    home: (f32, f32),
    pub vx: f32,
    pub vy: f32,
    sulk: f32,
    seed: f32,
}

impl Wisp {
    pub fn all(lv: &Level) -> Vec<Wisp> {
        let haunts = lv.entities.iter().filter(|e| e.kind == Kind::Wisp);
        haunts
            .map(|e| {
                let (x, y) = ((e.x * TILE + TILE / 2) as f32, (e.y * TILE + TILE / 2) as f32);
                Wisp { x, y, glow: 1.0, home: (x, y), vx: 0.0, vy: 0.0, sulk: 0.0, seed: (e.x * 5 + e.y * 3) as f32 }
            })
            .collect()
    }

    /// Lit for a little over half of a long, slow cycle.
    fn abroad(&self, clock: f32) -> bool {
        (clock * 0.34 + self.seed * 1.7).sin() > -0.15
    }

    pub fn step(&mut self, hero: (f32, f32), clock: f32) {
        let (dx, dy) = (self.x - hero.0, self.y - (hero.1 - HEIGHT / 2.0));
        let dist = (dx * dx + dy * dy).sqrt().max(1.0);
        let fear = (1.0 - dist / WISP_FEAR).max(0.0);
        let t = clock * 0.7 + self.seed;
        let goal = (self.home.0 + (t * 0.8).sin() * 26.0, self.home.1 + (t * 1.7).sin() * 9.0);
        // Pulled gently home, pushed hard away from the hero and a little up.
        let ax = (goal.0 - self.x) * 1.6 + dx / dist * fear * 900.0;
        let ay = (goal.1 - self.y) * 1.6 + (dy / dist - 0.5) * fear * 620.0;
        self.vx += (ax - self.vx * 2.4) * DT;
        self.vy += (ay - self.vy * 2.4) * DT;
        self.x += self.vx * DT;
        self.y += self.vy * DT;

        self.sulk = if dist < WISP_NEAR * 1.5 { SULK } else { self.sulk - DT };
        let lit = self.sulk <= 0.0 && self.abroad(clock);
        self.glow = (self.glow + if lit { 0.5 } else { -2.2 } * DT).clamp(0.0, 1.0);
        // However fast the hero comes, the light is out before they arrive.
        self.glow = self.glow.min(((dist - WISP_NEAR) / 36.0).max(0.0));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use world::Entity;

    #[test]
    fn nobody_ever_gets_close_to_a_light() {
        let mut lv = Level::new("t", 60, 20);
        lv.entities.push(Entity { kind: Kind::Wisp, x: 30, y: 10, tag: world::Tag::None });
        let mut w = Wisp::all(&lv).remove(0);
        let (mut x, mut y, mut seen) = (0.0f32, 160.0f32, 0);
        for i in 0..(60.0 / DT) as i32 {
            // Six seconds of chase at running speed, even through the air, then
            // six of walking off home, over and over.
            let chase = i as f32 * DT % 12.0 > 6.0;
            let goal = if chase { (w.x, w.y) } else { (0.0, 160.0) };
            let (dx, dy) = (goal.0 - x, goal.1 - (y - HEIGHT / 2.0));
            let d = (dx * dx + dy * dy).sqrt().max(1.0);
            x += dx / d * RUN * DT;
            y += dy / d * RUN * DT;
            w.step((x, y), i as f32 * DT);
            let now = ((w.x - x).powi(2) + (w.y - (y - HEIGHT / 2.0)).powi(2)).sqrt();
            seen += i32::from(w.glow > 0.3);
            assert!(w.glow == 0.0 || now >= WISP_NEAR - 4.0, "glow {} at {now}", w.glow);
        }
        assert!(seen > 100, "it does show itself");
    }
}
