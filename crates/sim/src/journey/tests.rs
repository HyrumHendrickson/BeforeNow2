use super::*;
use world::{Cmd, Power};

fn room(lines: &[&str]) -> Level {
    let mut lv = Level::new("t", 40, 12);
    let base = ["fill ground 0 10 40 2", "place spawn 5 9", "place campfire 5 9", "place grave 20 9", "ghost dash"];
    for line in base.iter().chain(lines) {
        Cmd::parse(line).unwrap().apply(&mut lv).unwrap();
    }
    // The fire takes the spawn's cell, so put the spawn back beside it.
    Cmd::parse("place spawn 6 9").unwrap().apply(&mut lv).unwrap();
    lv
}

const TALK: Input = Input { axis: 0.0, jump: false, down: false, act: false, talk: true, dash: false };
const ACT: Input = Input { act: true, talk: false, ..TALK };
const RIGHT: Input = Input { axis: 1.0, talk: false, ..TALK };

/// Holds an input for a while, after letting go of everything for a moment.
fn hold(j: &mut Journey, lv: &Level, inp: Input, secs: f32) -> Vec<Event> {
    let mut seen = j.step(lv, Input::default());
    (0..(secs / DT) as i32).for_each(|_| seen.extend(j.step(lv, inp)));
    seen
}

fn walk_to(j: &mut Journey, lv: &Level, x: f32) -> Vec<Event> {
    let mut seen = vec![];
    while (j.hero.x - x).abs() > 3.0 {
        let axis = (x - j.hero.x).signum();
        seen.extend(j.step(lv, Input { axis, ..Input::default() }));
    }
    seen.extend(hold(j, lv, Input::default(), 0.3));
    seen
}

#[test]
fn a_flame_is_carried_from_fire_to_fire() {
    let (a, b) = (room(&["place door 36 9 a"]), room(&["place door 2 9 a"]));
    let mut j = Journey::begin(&a, "a");
    assert_eq!(hold(&mut j, &a, TALK, 0.1), [Event::Rest]);
    j.take(Item::Candle);
    assert_eq!(hold(&mut j, &a, TALK, 0.1), [Event::CandleLit]);
    assert!(j.flame);
    assert_eq!(hold(&mut j, &a, RIGHT, 6.0), [Event::Door('a')], "a door fires once");
    j.enter(&b, "b", 'a');
    walk_to(&mut j, &b, 88.0);
    assert_eq!(j.near(&b), Some(Near::Kindling));
    assert_eq!(hold(&mut j, &b, TALK, 0.1), [Event::FireLit]);
    assert!(j.fire_burns() && j.rest == "b" && j.flame);
    j.take(Item::Sword);
    assert!(!j.flame, "put away, it goes out");
}

#[test]
fn harm_puts_out_the_candle_and_five_wounds_end_it() {
    let lv = room(&["place spawn 6 9", "fill thorn 12 9"]);
    let mut j = Journey::begin(&lv, "a");
    j.take(Item::Candle);
    hold(&mut j, &lv, TALK, 0.1);
    assert!(j.flame);
    let mut seen = vec![];
    while j.hearts > 0 {
        seen.extend(hold(&mut j, &lv, RIGHT, 0.05));
        assert!(j.flame == (j.hearts == HEARTS));
    }
    assert_eq!(seen, [Event::Hurt, Event::Hurt, Event::Hurt, Event::Hurt, Event::Fall]);
    j.wake(&lv);
    assert_eq!((j.hearts, j.near(&lv)), (HEARTS, Some(Near::Flame)));
}

#[test]
fn pipes_wake_the_ghost_and_its_gift_is_kept() {
    let lv = room(&[]);
    let mut j = Journey::begin(&lv, "a");
    j.take(Item::Pipes);
    assert_eq!(hold(&mut j, &lv, ACT, TUNE + 0.2), [], "too far to be heard");
    walk_to(&mut j, &lv, 300.0);
    hold(&mut j, &lv, ACT, 0.5);
    hold(&mut j, &lv, RIGHT, 0.05);
    assert!(j.tune.is_none(), "walking breaks off the tune");
    assert_eq!(hold(&mut j, &lv, ACT, TUNE + 0.2), [Event::GhostRises]);
    assert_eq!(j.near(&lv), None, "still rising");
    hold(&mut j, &lv, Input::default(), RISE);
    assert_eq!(hold(&mut j, &lv, TALK, 0.1), [Event::Speak]);
    j.absorb(&lv);
    assert!(j.hero.powers.has(Power::Dash) && j.ghost.is_none());
    assert_eq!(hold(&mut j, &lv, ACT, TUNE + 0.2), [], "the grave is empty now");
}

#[test]
fn only_what_is_held_can_be_used() {
    let lv = room(&[]);
    let mut j = Journey::begin(&lv, "a");
    hold(&mut j, &lv, ACT, 0.1);
    assert!(j.swing.is_some() && j.tune.is_none());
    hold(&mut j, &lv, ACT, SWING + 0.1);
    assert!(j.swing.is_none(), "one swing for each press");
    j.take(Item::Candle);
    hold(&mut j, &lv, ACT, 0.1);
    assert!(j.swing.is_none() && j.tune.is_none());
}
