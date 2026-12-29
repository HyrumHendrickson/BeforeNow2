use super::*;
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

const JUMP: Input = Input { axis: 0.0, jump: true, down: false };

#[test]
fn full_jump_clears_four_tiles_and_a_tap_does_not() {
    let lv = field();
    let mut a = Hero::at_cell(5, 17);
    let ground = a.y;
    let full = ground - play(&lv, &mut a, JUMP, 1.0);
    assert!((64.0..80.0).contains(&full), "{full}");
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
fn water_slows_but_never_traps() {
    let mut lv = field();
    (0..40).for_each(|x| (13..18).for_each(|y| lv.set(x, y, Tile::Water)));
    let mut h = Hero::at_cell(5, 17);
    play(&lv, &mut h, Input { axis: 1.0, ..Default::default() }, 1.0);
    assert!(h.wet && h.vx < RUN * 0.7);
    for _ in 0..6 {
        play(&lv, &mut h, JUMP, 0.3);
        play(&lv, &mut h, Input::default(), 0.02);
    }
    assert!(h.y < 13.0 * 16.0 + 12.0, "kicked up to the surface, not {}", h.y);
}

#[test]
fn marsh_gas_warns_then_burns() {
    let mut lv = field();
    lv.entities.push(world::Entity { kind: world::Kind::Vent, x: 8, y: 17 });
    let mut h = Hero::at_cell(8, 17);
    let mut warned = false;
    while h.falls == 0 {
        warned |= matches!(gas::gas(8, h.clock), gas::Gas::Stirring(_));
        h.step(&lv, Input::default());
        assert!(h.clock < 30.0, "it has to burn some time");
    }
    assert!(warned);
}
