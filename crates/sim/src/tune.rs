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

/// Whoever cannot swim goes under for this long, and is then lost.
pub const DROWN: f32 = 0.95;
/// Swimming, for whoever can.
pub const SWIM_RUN: f32 = 0.82;
pub const SWIM_UP: f32 = 135.0;
pub const SWIM_DOWN: f32 = 130.0;
pub const SWIM_DRIFT: f32 = 26.0;
pub const SWIM_ACCEL: f32 = 620.0;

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
pub const SPRING_X: f32 = 165.0;
pub const SPRING_Y: f32 = 1.02;
pub const SPRING_LOCK: f32 = 0.12;

/// How much harm the hero can take when they set out, and how long they show
/// it. Every life found adds one.
pub const HEARTS: i32 = 3;
pub const DAZE: f32 = 1.1;

/// Seconds for one swing of the sword, and for one tune on the pipes.
pub const SWING: f32 = 0.34;
pub const TUNE: f32 = 1.7;
/// Behind a raised shield: how fast they walk, as a share of running.
pub const GUARD_RUN: f32 = 0.42;
/// The boomerang: how fast it leaves, how hard it is drawn back, how fast it
/// may come home, and how close is caught. It turns about six tiles out.
pub const THROW: f32 = 0.24;
pub const HURL: f32 = 390.0;
pub const RECALL: f32 = 760.0;
pub const HOME: f32 = 420.0;
pub const CATCH: f32 = 15.0;
/// How long a find is held up to be looked at.
pub const SHOW: f32 = 1.5;
/// How near a grave the pipes have to be played.
pub const EARSHOT: f32 = 120.0;
/// How long a ghost takes to rise before it can be spoken to.
pub const RISE: f32 = 1.2;
/// How long a ghost takes to come in, once asked.
pub const TAKE: f32 = 1.9;

/// Seconds to stoop to a fire, and to sit down by one; and how far from its
/// middle the seat is.
pub const KINDLE: f32 = 0.55;
pub const SIT_DOWN: f32 = 0.40;
pub const SEAT: f32 = 32.0;

/// Wells: how high the rim stands, half the width that counts as the mouth,
/// how fast the hero moves inside, and how far down they are lost to sight.
pub const WELL_RIM: f32 = 22.0;
pub const WELL_HALF_W: f32 = 13.0;
pub const WELL_SPEED: f32 = 210.0;
pub const WELL_DEPTH: f32 = 50.0;
/// Seconds from the rim to the next room, and from arriving to being seen.
pub const SINK: f32 = 0.55;
pub const HIDDEN: f32 = 0.30;
/// Waterfalls: how high up the hero comes out, how fast they are carried down,
/// and for how long before they are thrown clear.
pub const POUR_FROM: f32 = 78.0;
pub const POUR_SPEED: f32 = 120.0;
pub const POUR: f32 = 0.16;

/// A blow from a creature throws the hero back, and they cannot steer until
/// they land or this long has passed.
pub const REEL: f32 = 0.30;
pub const KNOCK_X: f32 = 190.0;
pub const KNOCK_Y: f32 = -190.0;
/// The part of a swing that cuts, in seconds, and how far ahead it reaches.
pub const CUT: std::ops::Range<f32> = 0.06..0.20;
pub const BLADE: f32 = 50.0;

/// Scarecrows: cuts they can take, how far off they notice a turned back, how
/// fast they come, and how long an arm is raised before it falls.
pub const CROW_HEALTH: i32 = 3;
pub const CROW_SIGHT: f32 = 250.0;
pub const CROW_SPEED: f32 = 96.0;
pub const CROW_WIND: f32 = 0.50;

/// The troll: cuts he can take, how far he looks, his pace, and the seconds he
/// needs to get up and to sit down for good.
pub const TROLL_HEALTH: i32 = 12;
pub const TROLL_SIGHT: f32 = 420.0;
pub const TROLL_SPEED: f32 = 62.0;
pub const TROLL_WAKING: f32 = 2.6;
pub const TROLL_FALL: f32 = 2.4;
/// What he throws, and what runs through the ground when he strikes it.
pub const ROCK_SPEED: f32 = 290.0;
pub const ROCK_GRAVITY: f32 = 620.0;
pub const RIPPLE_SPEED: f32 = 165.0;
pub const RIPPLE_LIFE: f32 = 1.3;
/// Being thrown by one who has you in his hand.
pub const HURLED_X: f32 = 400.0;
pub const HURLED_Y: f32 = -210.0;

/// The leviathan: cuts that each arm and the head can take, and how fast its
/// breath flies.
pub const ARM_HEALTH: i32 = 6;
pub const HEAD_HEALTH: i32 = 14;
pub const FLAME_SPEED: f32 = 330.0;
/// How far into being pulled under the water does its harm, and how hard they
/// are let go.
pub const SMOTHERED: f32 = 1.35;
pub const SPAT_Y: f32 = -330.0;

/// A fireball: how fast it goes, for how long, how far its burst reaches, for
/// how long it shows, and what it is worth in cuts of a sword.
pub const FIREBALL_SPEED: f32 = 250.0;
pub const FIREBALL_LIFE: f32 = 1.5;
pub const FIREBALL_REACH: f32 = 62.0;
pub const FIREBALL_BURST: f32 = 0.5;
pub const FIREBALL_CUTS: i32 = 4;
/// Seconds to say an incantation, to go through a door, and between one heart
/// and the next while the relic is held.
pub const CAST: f32 = 0.42;
pub const ENTER: f32 = 0.45;
pub const GRACE: f32 = 5.0;

/// The elder tree: cuts it can take. And how many cuts of the hero's own ripen
/// one lost heart: each of its three berries first comes out green, then red.
pub const ELDER_HEALTH: i32 = 22;
pub const RIPE: f32 = 6.0;
