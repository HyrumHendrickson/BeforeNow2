use macroquad::prelude::*;
use sim::Input;

const LEFT: [KeyCode; 2] = [KeyCode::Left, KeyCode::A];
const RIGHT: [KeyCode; 2] = [KeyCode::Right, KeyCode::D];
const DOWN: [KeyCode; 2] = [KeyCode::Down, KeyCode::S];
const JUMP: [KeyCode; 4] = [KeyCode::Space, KeyCode::Z, KeyCode::Up, KeyCode::W];
const ACT: [KeyCode; 2] = [KeyCode::X, KeyCode::J];
const ACT2: [KeyCode; 2] = [KeyCode::V, KeyCode::L];
const CAST: [KeyCode; 1] = [KeyCode::Q];
const CAST2: [KeyCode; 1] = [KeyCode::R];
const TALK: [KeyCode; 1] = [KeyCode::E];
const DASH: [KeyCode; 4] = [KeyCode::C, KeyCode::K, KeyCode::LeftShift, KeyCode::RightShift];

/// What the player is holding down right now.
pub fn keys() -> Input {
    let any = |set: &[KeyCode]| set.iter().any(|&k| is_key_down(k));
    let axis = f32::from(any(&RIGHT)) - f32::from(any(&LEFT));
    Input {
        axis,
        jump: any(&JUMP),
        down: any(&DOWN),
        act: any(&ACT),
        act2: any(&ACT2),
        cast: any(&CAST),
        cast2: any(&CAST2),
        talk: any(&TALK),
        dash: any(&DASH),
        guard: false,
    }
}

pub fn pressed(set: &[KeyCode]) -> bool {
    set.iter().any(|&k| is_key_pressed(k))
}
