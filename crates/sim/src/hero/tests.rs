use super::*;
use world::Power;
use world::Tile;

fn field() -> Level {
    let mut lv = Level::new("t", 40, 20);
    (0..40).for_each(|x| lv.set(x, 18, Tile::Ground));
    lv
}

fn play(lv: &Level, hero: &mut Hero, inp: Input, secs: f32) -> f32 {
    let mut top = hero.y;
    for _ in 0..(secs / DT) as i32 {
        hero.step(lv, inp);
        top = top.min(hero.y);
    }
    top
}

const JUMP: Input = Input {
    axis: 0.0,
    jump: true,
    down: false,
    act: false,
    act2: false,
    talk: false,
    dash: false,
    cast: false,
    cast2: false,
    guard: false,
};

#[test]
fn full_jump_clears_five_tiles_and_a_tap_does_not() {
    let lv = field();
    let mut a = Hero::at_cell(5, 17);
    let ground = a.y;
    let full = ground - play(&lv, &mut a, JUMP, 1.0);
    assert!((81.0..90.0).contains(&full), "{full}");
    assert!(a.grounded && a.y == ground, "holding jump must not bounce");
    let mut b = Hero::at_cell(5, 17);
    let tap = ground - play(&lv, &mut b, JUMP, 0.05).min(play(&lv, &mut b, Input::default(), 0.5));
    assert!(tap < full * 0.5, "{tap}");
}

#[test]
fn walls_stop_and_ledges_forgive() {
    let mut lv = field();
    lv.set(10, 17, Tile::Ground);
    let mut h = Hero::at_cell(7, 17);
    play(&lv, &mut h, Input { axis: 1.0, ..Default::default() }, 1.0);
    assert_eq!(h.x, 160.0 - HALF_W);

    let mut lv = Level::new("t", 40, 20);
    (0..10).for_each(|x| lv.set(x, 10, Tile::Ground));
    let mut h = Hero::at_cell(8, 9);
    while h.grounded {
        h.step(&lv, Input { axis: 1.0, ..Default::default() });
    }
    play(&lv, &mut h, Input { axis: 1.0, ..Default::default() }, 0.04);
    h.step(&lv, Input { axis: 1.0, ..JUMP });
    assert!(h.vy < 0.0, "coyote time");
}

#[test]
fn planks_are_one_way() {
    let mut lv = field();
    (0..40).for_each(|x| lv.set(x, 15, Tile::Plank));
    let mut h = Hero::at_cell(5, 17);
    play(&lv, &mut h, JUMP, 1.0);
    assert_eq!(h.y, 240.0);
    play(&lv, &mut h, Input::default(), 0.1);
    play(&lv, &mut h, Input { down: true, ..JUMP }, 0.6);
    assert_eq!(h.y, 288.0);
}

#[test]
fn brambles_return_the_hero_to_safety() {
    let mut lv = field();
    lv.set(12, 17, Tile::Thorn);
    let mut h = Hero::at_cell(5, 17);
    play(&lv, &mut h, Input { axis: 1.0, ..Default::default() }, 1.0);
    assert!(h.falls >= 1 && h.x < 192.0);
}

#[test]
fn swimmers_go_where_they_like() {
    let mut lv = field();
    (0..40).for_each(|x| (13..18).for_each(|y| lv.set(x, y, Tile::Water)));
    let mut h = Hero::at_cell(5, 17);
    h.powers.give(Power::Swim);
    play(&lv, &mut h, Input { axis: 1.0, ..Default::default() }, 1.0);
    assert!(h.wet && h.vx < RUN * 0.9);
    let up = h.y;
    play(&lv, &mut h, Input { down: true, ..Default::default() }, 0.4);
    assert!(h.y > up, "down is down");
    let mut top = h.y;
    for _ in 0..6 {
        top = top.min(play(&lv, &mut h, JUMP, 0.3));
        play(&lv, &mut h, Input::default(), 0.02);
    }
    assert!(top < 13.0 * 16.0, "kicks clear of the water, not only to {top}");
}

#[test]
fn marsh_gas_warns_then_burns() {
    let mut lv = field();
    lv.entities.push(world::Entity { kind: world::Kind::Vent, x: 8, y: 17, tag: world::Tag::None });
    let mut h = Hero::at_cell(8, 17);
    let mut warned = false;
    while h.falls == 0 {
        warned |= matches!(gas::gas(8, h.clock), gas::Gas::Stirring(_));
        h.step(&lv, Input::default());
        assert!(h.clock < 30.0, "it has to burn some time");
    }
    assert!(warned);
}

const GO: Input = Input { axis: 1.0, jump: false, ..JUMP };

fn gifted(x: i32, power: Power) -> Hero {
    let mut h = Hero::at_cell(x, 17);
    h.powers.give(power);
    h
}

#[test]
fn dash_is_quick_level_and_once_per_flight() {
    let lv = field();
    let mut h = gifted(5, Power::Dash);
    play(&lv, &mut h, JUMP, 0.2);
    let (x, y) = (h.x, h.y);
    play(&lv, &mut h, Input { dash: true, ..JUMP }, DASH_TIME);
    assert!(h.x - x > 55.0 && (h.y - y).abs() < 1.0, "{} {}", h.x - x, h.y - y);
    play(&lv, &mut h, Input::default(), 0.02);
    let x = h.x;
    h.dash_rest = 0.0;
    play(&lv, &mut h, Input { dash: true, ..Input::default() }, 0.05);
    assert!(h.x - x < 12.0, "no second dash before landing");
    let mut plain = Hero::at_cell(5, 17);
    play(&lv, &mut plain, Input { dash: true, ..Input::default() }, 0.2);
    assert_eq!(plain.x, 88.0, "nor any without the power");
}

#[test]
fn leap_reaches_what_one_jump_cannot() {
    let lv = field();
    let height = |mut h: Hero| {
        let ground = h.y;
        let a = play(&lv, &mut h, JUMP, 0.36);
        play(&lv, &mut h, Input::default(), 0.02);
        ground - a.min(play(&lv, &mut h, JUMP, 0.5))
    };
    let (once, twice) = (height(Hero::at_cell(5, 17)), height(gifted(5, Power::Leap)));
    assert!(once < 90.0 && twice > 140.0, "{once} {twice}");
}

#[test]
fn cling_climbs_between_walls() {
    let mut lv = field();
    (4..17).for_each(|y| lv.set(10, y, Tile::Ground));
    let mut h = gifted(9, Power::Cling);
    play(&lv, &mut h, Input { axis: 1.0, ..JUMP }, 0.5);
    play(&lv, &mut h, GO, 0.3);
    assert!(h.cling == 1.0 && h.vy <= CLING_FALL, "slides slowly");
    let y = h.y;
    play(&lv, &mut h, Input { axis: 1.0, ..JUMP }, 0.1);
    assert!(h.vx < 0.0 && h.y < y, "springs up and away");
}

#[test]
fn deep_water_drowns_and_shallow_water_only_slows() {
    let mut lv = field();
    (10..20).for_each(|x| lv.set(x, 17, Tile::Water));
    (20..30).for_each(|x| (13..18).for_each(|y| lv.set(x, y, Tile::Water)));
    let mut h = Hero::at_cell(5, 17);
    h.x = 200.0;
    play(&lv, &mut h, JUMP, 1.5);
    assert!(h.wet && h.falls == 0, "wading is safe");
    h.x = 400.0;
    play(&lv, &mut h, JUMP, DROWN * 0.8);
    assert!(h.deep && h.drowning > 0.0 && h.falls == 0, "there is a moment to see it coming");
    play(&lv, &mut h, JUMP, DROWN * 0.4);
    assert_eq!(h.falls, 1);
}
