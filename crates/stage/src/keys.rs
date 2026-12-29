use macroquad::prelude::*;
use sim::Input;

const LEFT: [KeyCode; 2] = [KeyCode::Left, KeyCode::A];
const RIGHT: [KeyCode; 2] = [KeyCode::Right, KeyCode::D];
const DOWN: [KeyCode; 2] = [KeyCode::Down, KeyCode::S];
const JUMP: [KeyCode; 4] = [KeyCode::Space, KeyCode::Z, KeyCode::Up, KeyCode::W];

/// What the player is holding down right now.
pub fn keys() -> Input {
    let any = |set: &[KeyCode]| set.iter().any(|&k| is_key_down(k));
    let axis = f32::from(any(&RIGHT)) - f32::from(any(&LEFT));
    Input { axis, jump: any(&JUMP), down: any(&DOWN) }
}

pub fn pressed(set: &[KeyCode]) -> bool {
    set.iter().any(|&k| is_key_pressed(k))
}
