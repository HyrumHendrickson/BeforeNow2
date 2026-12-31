//! Works out where the hero can actually get to, by playing the real physics
//! from every foothold with many different inputs. It never drifts out of step
//! with `tune.rs`, because it does not model jumps: it performs them.

use crate::{tune::*, Hero, Input};
use world::{Level, Power, Powers, Tile, TILE};

/// Footholds are cells the hero stands in.
pub struct Reach {
    w: i32,
    seen: Vec<bool>,
    /// Every way found from one foothold to another, as places in `seen`.
    ways: Vec<(usize, usize)>,
}

impl Reach {
    /// Everywhere a hero with these powers can stand.
    pub fn from_spawn(lv: &Level, powers: Powers) -> Reach {
        let mut r = Reach { w: lv.w, seen: vec![false; (lv.w * lv.h) as usize], ways: vec![] };
        let mut queue: Vec<_> = lv.spawn().into_iter().collect();
        while let Some((x, y)) = queue.pop() {
            for plan in plans().chain(gifted(powers)) {
                r.play(lv, x, y, plan, powers, &mut queue);
            }
        }
        r
    }

    pub fn has(&self, x: i32, y: i32) -> bool {
        self.seen.get((y * self.w + x) as usize).copied().unwrap_or(false)
    }

    /// Footholds the hero can get to, but from there to none of these cells.
    pub fn stuck(&self, goals: &[(i32, i32)]) -> Vec<(i32, i32)> {
        let mut back = vec![vec![]; self.seen.len()];
        self.ways.iter().for_each(|&(from, to)| back[to].push(from));
        let mut free = vec![false; self.seen.len()];
        let mut queue: Vec<usize> = goals.iter().map(|&(x, y)| (y * self.w + x) as usize).collect();
        while let Some(at) = queue.pop() {
            if !std::mem::replace(&mut free[at], true) {
                queue.extend(&back[at]);
            }
        }
        let cells = (0..self.seen.len()).filter(|&i| self.seen[i] && !free[i]);
        cells.map(|i| (i as i32 % self.w, i as i32 / self.w)).collect()
    }

    fn play(&mut self, lv: &Level, x: i32, y: i32, plan: Plan, powers: Powers, queue: &mut Vec<(i32, i32)>) {
        // Before time zero no gas burns, so fires never count as walls.
        let mut hero = Hero::at_cell(x, y);
        hero.clock = -99.0;
        hero.powers = powers;
        for i in 0..if plan.climb || plan.dive != NEVER { 720 } else { 240 } {
            let t = i as f32 * DT;
            hero.step(lv, plan.input(t));
            if hero.falls > 0 {
                return;
            }
            if hero.grounded {
                if let Some(cell) = foothold(lv, &hero) {
                    let at = (cell.1 * self.w + cell.0) as usize;
                    let way = ((y * self.w + x) as usize, at);
                    if way.0 != at && self.ways.last() != Some(&way) {
                        self.ways.push(way);
                    }
                    if !self.seen[at] {
                        self.seen[at] = true;
                        queue.push(cell);
                    }
                }
                if t > 0.2 && t > plan.dash + 0.2 {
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

/// Jump for `hold` seconds, steering `dir` between `from` and `until`. The
/// gifted may also jump `again`, `dash`, press into a wall and `climb` it, or
/// `dive` and come up elsewhere.
#[derive(Clone, Copy)]
struct Plan {
    dir: f32,
    hold: f32,
    from: f32,
    until: f32,
    down: bool,
    again: f32,
    dash: f32,
    climb: bool,
    /// Swim downwards until then, and up from then on.
    dive: f32,
}

const NEVER: f32 = -1.0;

impl Plan {
    fn new(dir: f32, hold: f32, from: f32, until: f32) -> Plan {
        Plan { dir, hold, from, until, down: false, again: NEVER, dash: NEVER, climb: false, dive: NEVER }
    }

    fn input(&self, t: f32) -> Input {
        let steer = t >= self.from && t < self.until;
        let second = self.again > 0.0 && t >= self.again;
        // Let go just before pressing again, or it would count as holding.
        let first = t < self.hold && !(self.again > 0.0 && t >= self.again - 0.03);
        if self.dive != NEVER {
            let down = t < self.dive;
            return Input { axis: if steer { self.dir } else { 0.0 }, jump: !down, down, ..Input::default() };
        }
        let rung = self.climb && t > 0.3 && t % 0.42 < 0.30;
        Input {
            axis: if steer { self.dir } else { 0.0 },
            jump: if self.climb && t > 0.3 { rung } else { first || second },
            down: self.down,
            dash: self.dash >= 0.0 && t >= self.dash && t < self.dash + 0.1,
            ..Input::default()
        }
    }
}

fn plans() -> impl Iterator<Item = Plan> {
    let steer = [(0.0, 9.0), (0.0, 0.12), (0.0, 0.25), (0.0, 0.4), (0.15, 9.0), (0.3, 9.0), (0.3, 0.45)];
    let jumps = [-1.0, 1.0].into_iter().flat_map(move |dir| {
        [0.0, 0.08, 0.2, 9.0]
            .into_iter()
            .flat_map(move |hold| steer.into_iter().map(move |(from, until)| Plan::new(dir, hold, from, until)))
    });
    jumps.chain([Plan { down: true, ..Plan::new(0.0, 0.05, 0.0, 0.0) }])
}

/// What else can be tried with powers: every pairing of a late second jump
/// and a dash that the hero is able to make.
fn gifted(powers: Powers) -> impl Iterator<Item = Plan> {
    let some = |p: Power, times: &[f32]| if powers.has(p) { times.to_vec() } else { vec![NEVER] };
    let (leaps, dashes) = (some(Power::Leap, &[NEVER, 0.35, 0.6]), some(Power::Dash, &[NEVER, 0.1, 0.35, 0.65]));
    let mut out = vec![];
    for dir in [-1.0, 1.0] {
        for (&again, from) in leaps.iter().flat_map(|a| [(a, 0.0), (a, 0.3), (a, 0.6)]) {
            for &dash in dashes.iter().filter(|&&d| d != NEVER || again != NEVER) {
                out.push(Plan { again, dash, ..Plan::new(dir, 9.0, from, 9.0) });
            }
        }
        // The same strokes climb a wall and swim to the surface.
        if powers.has(Power::Cling) || powers.has(Power::Swim) {
            out.extend([0.0, 0.2].map(|from| Plan { climb: true, ..Plan::new(dir, 0.3, from, 9.0) }));
        }
        if powers.has(Power::Swim) {
            let dives = [0.35, 0.7, 1.2, 1.8, 6.0];
            out.extend(
                dives
                    .into_iter()
                    .flat_map(|dive| [0.0, 0.4, 0.9].map(|from| Plan { dive, ..Plan::new(dir, 0.0, from, 9.0) })),
            );
        }
    }
    out.into_iter()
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
        let r = Reach::from_spawn(&lv, Powers::default());
        assert!(r.has(11, 13) && !r.has(21, 8));
        assert_eq!(unreached(&lv, &r), vec![(20, 8, 4)]);
        assert_eq!(unreached(&lv, &Reach::from_spawn(&lv, Powers::EVERY)), vec![]);
    }

    #[test]
    fn finds_pits_with_no_way_out() {
        let mut lv = Level::new("t", 30, 20);
        for line in ["fill ground 0 10 30 10", "place spawn 2 9", "fill air 12 10 6 8"] {
            Cmd::parse(line).unwrap().apply(&mut lv).unwrap();
        }
        let stuck = |powers| Reach::from_spawn(&lv, powers).stuck(&[(4, 9)]);
        assert!(stuck(Powers::default()).contains(&(14, 17)));
        assert!(!stuck(Powers::EVERY).contains(&(14, 17)));
    }
}
