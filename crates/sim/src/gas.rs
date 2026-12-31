//! Marsh gas. Each vent keeps its own slow rhythm: quiet, then bubbling as a
//! warning, then a burst of fire on the surface.

use crate::tune::*;
use world::{Entity, Kind, Level, TILE};

/// Progress through each stage runs from 0 to 1.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Gas {
    Quiet,
    Stirring(f32),
    Burning(f32),
}

/// What the vent in column `x` is doing. Neighbours are out of step.
pub fn gas(x: i32, clock: f32) -> Gas {
    let period = 7.0 + (x * 7 % 5) as f32 * 0.8;
    let t = (clock + (x * 13 % 7) as f32 * 0.9) % period;
    let (warn, burn) = (period - GAS_BURN - GAS_WARNING, period - GAS_BURN);
    match t {
        _ if clock < 0.0 || t < warn => Gas::Quiet,
        _ if t < burn => Gas::Stirring((t - warn) / GAS_WARNING),
        _ => Gas::Burning((t - burn) / GAS_BURN),
    }
}

/// Gas rises through water before it burns: the centre and foot of the fire.
pub fn vent_surface(lv: &Level, e: &Entity) -> (f32, f32) {
    let y = match lv.water_top(e.x, e.y) {
        Some(row) => row * TILE + 3,
        None => (e.y + 1) * TILE,
    };
    ((e.x * TILE + TILE / 2) as f32, y as f32)
}

fn vents(lv: &Level) -> impl Iterator<Item = &Entity> {
    lv.entities.iter().filter(|e| e.kind == Kind::Vent)
}

/// The middle of every fire that burns a hero here.
pub fn fires(lv: &Level, x: f32, y: f32, clock: f32) -> impl Iterator<Item = (f32, f32)> + '_ {
    vents(lv).filter_map(move |e| {
        let (fx, fy) = vent_surface(lv, e);
        let touching = (x - fx).abs() < FLAME_HALF_W + HALF_W && y > fy - FLAME_H && y - HEIGHT < fy;
        // The first and last flickers are harmless.
        let hot = matches!(gas(e.x, clock), Gas::Burning(p) if (0.12..0.85).contains(&p));
        (touching && hot).then_some((fx, fy - FLAME_H / 2.0))
    })
}

pub fn near_vent(lv: &Level, x: f32, y: f32) -> bool {
    vents(lv).map(|e| vent_surface(lv, e)).any(|(fx, fy)| (x - fx).abs() < 30.0 && (y - fy).abs() < 60.0)
}
