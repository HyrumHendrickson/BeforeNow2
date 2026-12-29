//! Every number that shapes the feel of movement. Pixels and seconds.

/// Fixed simulation step.
pub const DT: f32 = 1.0 / 120.0;

/// Collision box. The painted hero is a little larger, which feels fair.
pub const HALF_W: f32 = 5.0;
pub const HEIGHT: f32 = 30.0;

pub const RUN: f32 = 158.0;
pub const ACCEL: f32 = 1500.0;
pub const BRAKE: f32 = 2100.0;
pub const AIR_ACCEL: f32 = 1150.0;
pub const AIR_BRAKE: f32 = 700.0;

/// A full jump rises just over five tiles.
pub const JUMP_HEIGHT: f32 = 83.0;
pub const JUMP_TIME: f32 = 0.402;
pub const GRAVITY: f32 = 2.0 * JUMP_HEIGHT / (JUMP_TIME * JUMP_TIME);
pub const JUMP_SPEED: f32 = GRAVITY * JUMP_TIME;
/// Releasing jump early keeps this share of the upward speed.
pub const JUMP_CUT: f32 = 0.42;
/// Falling is quicker than rising, and the top of the arc hangs.
pub const FALL_GRAVITY: f32 = 1.45;
pub const APEX_GRAVITY: f32 = 0.55;
pub const APEX_SPEED: f32 = 42.0;
pub const MAX_FALL: f32 = 410.0;

/// Forgiveness: jump slightly late, jump slightly early, clip a corner.
pub const COYOTE: f32 = 0.09;
pub const BUFFER: f32 = 0.11;
pub const CORNER: i32 = 5;
/// How long planks are ignored after dropping through one.
pub const DROP: f32 = 0.16;

/// Wading: everything is slower, and a jump leaves the water with less.
pub const WET_RUN: f32 = 0.58;
pub const WET_GRAVITY: f32 = 0.62;
pub const WET_FALL: f32 = 95.0;
pub const WET_JUMP: f32 = 0.86;

/// Marsh gas: seconds of warning, then seconds of fire.
pub const GAS_WARNING: f32 = 1.5;
pub const GAS_BURN: f32 = 1.7;
/// The part of the flame that hurts, smaller than the flame looks.
pub const FLAME_HALF_W: f32 = 10.0;
pub const FLAME_H: f32 = 44.0;

/// Wisps fly from the hero inside `WISP_FEAR`, and none is ever visible
/// inside `WISP_NEAR`.
pub const WISP_FEAR: f32 = 120.0;
pub const WISP_NEAR: f32 = 46.0;

/// Dash: a short, level burst of five tiles. One in the air until the hero lands again.
pub const DASH_SPEED: f32 = 400.0;
pub const DASH_TIME: f32 = 0.20;
pub const DASH_REST: f32 = 0.32;

/// The second jump rises a little less than the first.
pub const LEAP: f32 = 0.90;

/// Clinging slows a fall to a slide. Springing off pushes away from the wall,
/// and steering is ignored for a moment so that the push is felt.
pub const CLING_FALL: f32 = 38.0;
pub const SPRING_X: f32 = 205.0;
pub const SPRING_Y: f32 = 0.94;
pub const SPRING_LOCK: f32 = 0.15;

/// How much harm the hero can take, and how long they show it.
pub const HEARTS: i32 = 5;
pub const DAZE: f32 = 1.1;

/// Seconds for one swing of the sword, and for one tune on the pipes.
pub const SWING: f32 = 0.34;
pub const TUNE: f32 = 1.7;
/// How near a grave the pipes have to be played.
pub const EARSHOT: f32 = 120.0;
/// How long a ghost takes to rise before it can be spoken to.
pub const RISE: f32 = 1.2;
