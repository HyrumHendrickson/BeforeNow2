//! Works out where the hero can actually get to, by playing the real physics
//! from every foothold with many different inputs. It never drifts out of step
//! with `tune.rs`, because it does not model jumps: it performs them.

use crate::{tune::*, Hero, Input};
use world::{Level, Tile, TILE};

/// Footholds are cells the hero stands in.
pub struct Reach {
    w: i32,
    seen: Vec<bool>,
}

impl Reach {
    pub fn from_spawn(lv: &Level) -> Reach {
        let mut r = Reach { w: lv.w, seen: vec![false; (lv.w * lv.h) as usize] };
        let mut queue: Vec<_> = lv.spawn().into_iter().collect();
        while let Some((x, y)) = queue.pop() {
            for plan in plans() {
                r.play(lv, x, y, plan, &mut queue);
            }
        }
        r
    }

    pub fn has(&self, x: i32, y: i32) -> bool {
        self.seen.get((y * self.w + x) as usize).copied().unwrap_or(false)
    }

    fn play(&mut self, lv: &Level, x: i32, y: i32, plan: Plan, queue: &mut Vec<(i32, i32)>) {
        // Before time zero no gas burns, so fires never count as walls.
        let mut hero = Hero::at_cell(x, y);
        hero.clock = -99.0;
        for i in 0..240 {
            let t = i as f32 * DT;
            hero.step(lv, plan.input(t));
            if hero.falls > 0 {
                return;
            }
            if hero.grounded {
                if let Some(cell) = foothold(lv, &hero) {
                    let at = (cell.1 * self.w + cell.0) as usize;
                    if !self.seen[at] {
                        self.seen[at] = true;
                        queue.push(cell);
                    }
                }
                if t > 0.2 {
                    return;
                }
            }
        }
    }
}

/// The supported cell under the hero's box, nearest its centre.
fn foothold(lv: &Level, h: &Hero) -> Option<(i32, i32)> {
    let row = h.y as i32 / TILE;
    [h.x, h.x - HALF_W + 0.1, h.x + HALF_W - 0.1]
        .into_iter()
        .map(|x| x as i32 / TILE)
        .find(|&x| lv.floor(x, row) && row > 0)
        .map(|x| (x, row - 1))
}

/// Jump for `hold` seconds, steering `dir` between `from` and `until`.
#[derive(Clone, Copy)]
struct Plan {
    dir: f32,
    hold: f32,
    from: f32,
    until: f32,
    down: bool,
}

impl Plan {
    fn input(&self, t: f32) -> Input {
        let steer = t >= self.from && t < self.until;
        Input { axis: if steer { self.dir } else { 0.0 }, jump: t < self.hold, down: self.down }
    }
}

fn plans() -> impl Iterator<Item = Plan> {
    let steer = [(0.0, 9.0), (0.0, 0.12), (0.0, 0.25), (0.0, 0.4), (0.15, 9.0), (0.3, 9.0), (0.3, 0.45)];
    let jumps = [-1.0, 1.0].into_iter().flat_map(move |dir| {
        [0.0, 0.08, 0.2, 9.0].into_iter().flat_map(move |hold| {
            steer.into_iter().map(move |(from, until)| Plan { dir, hold, from, until, down: false })
        })
    });
    jumps.chain([Plan { dir: 0.0, hold: 0.05, from: 0.0, until: 0.0, down: true }])
}

/// Runs of standable cells the hero can never stand on: (x, y, width).
pub fn unreached(lv: &Level, reach: &Reach) -> Vec<(i32, i32, i32)> {
    let open = |x, y| !lv.solid(x, y) && lv.get(x, y) != Tile::Thorn;
    let missed = |x: i32, y: i32| lv.floor(x, y + 1) && open(x, y) && open(x, y - 1) && !reach.has(x, y);
    let mut out = vec![];
    for y in 0..lv.h {
        let mut x = 0;
        while x < lv.w {
            let start = x;
            while x < lv.w && missed(x, y) {
                x += 1;
            }
            if x > start {
                out.push((start, y, x - start));
            }
            x += 1;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use world::Cmd;

    #[test]
    fn finds_ledges_that_are_too_high() {
        let mut lv = Level::new("t", 30, 20);
        for line in ["fill ground 0 18 30 2", "place spawn 2 17", "fill ground 10 14 4 1", "fill ground 20 9 4 1"] {
            Cmd::parse(line).unwrap().apply(&mut lv).unwrap();
        }
        let r = Reach::from_spawn(&lv);
        assert!(r.has(11, 13) && !r.has(21, 8));
        assert_eq!(unreached(&lv, &r), vec![(20, 8, 4)]);
    }
}
