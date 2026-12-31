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

const JUMP: Input = Input { jump: true, talk: false, ..TALK };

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
    let (a, b) = (room(&["place well 36 9 a"]), room(&["place waterfall 3 9 a"]));
    let mut j = Journey::begin(&a, "a");
    assert_eq!(hold(&mut j, &a, TALK, 1.0), [Event::Rest]);
    j.take(Item::Candle);
    hold(&mut j, &a, RIGHT, 0.05);
    assert_eq!(hold(&mut j, &a, TALK, 0.1), [Event::CandleLit]);
    assert!(j.flame);
    assert_eq!(hold(&mut j, &a, RIGHT, 6.0), [], "a well can be walked past");
    walk_to(&mut j, &a, 584.0);
    assert_eq!(hold(&mut j, &a, JUMP, 2.0), [Event::Well('a')], "jumped into, it leads on, once");
    j.enter(&b, "b", 'a');
    assert_eq!(hold(&mut j, &b, Input::default(), 2.0), [], "and they are poured out in the next");
    assert!(j.hero.grounded && j.deed.is_none() && j.hero.x > 70.0);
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
    assert!(j.doing(Deed::Tune).is_none(), "walking breaks off the tune");
    assert_eq!(hold(&mut j, &lv, ACT, TUNE + 0.2), [Event::GhostRises]);
    assert_eq!(j.near(&lv), None, "still rising");
    hold(&mut j, &lv, Input::default(), RISE);
    assert_eq!(hold(&mut j, &lv, TALK, 0.1), [Event::Speak]);
    j.absorb(&lv);
    assert!(!j.hero.powers.has(Power::Dash), "not until it has come in");
    // Walking off does not turn it away.
    let seen = [hold(&mut j, &lv, RIGHT, 0.2), hold(&mut j, &lv, Input::default(), TAKE)].concat();
    assert_eq!(seen, [Event::GhostTaken(Power::Dash)]);
    assert!(j.hero.powers.has(Power::Dash) && j.ghost.is_none());
    assert_eq!(hold(&mut j, &lv, ACT, TUNE + 0.2), [], "the grave is empty now");
}

#[test]
fn only_what_is_held_can_be_used() {
    let lv = room(&[]);
    let mut j = Journey::begin(&lv, "a");
    hold(&mut j, &lv, ACT, 0.1);
    assert!(j.doing(Deed::Swing).is_some() && j.doing(Deed::Tune).is_none());
    hold(&mut j, &lv, ACT, SWING + 0.1);
    assert!(j.doing(Deed::Swing).is_none(), "one swing for each press");
    j.take(Item::Candle);
    hold(&mut j, &lv, ACT, 0.1);
    assert!(j.doing(Deed::Swing).is_none() && j.doing(Deed::Tune).is_none());
}

#[test]
fn sitting_heals_and_opens_the_pack_until_they_get_up() {
    let lv = room(&[]);
    let mut j = Journey::begin(&lv, "a");
    j.hearts = 1;
    assert_eq!(hold(&mut j, &lv, TALK, 1.0), [Event::Rest]);
    assert_eq!(j.hearts, HEARTS);
    let fire = 5.5 * TILE as f32;
    assert!((j.hero.x - fire).abs() > 16.0 && j.hero.facing == (fire - j.hero.x).signum(), "beside it, facing it");
    assert_eq!(hold(&mut j, &lv, TALK, 0.5), [Event::Pack]);
    assert_eq!(hold(&mut j, &lv, ACT, 0.5), [Event::Pack], "nothing is swung sitting down");
    // A key still held when the pack is closed does not count.
    j.settle();
    j.step(&lv, JUMP);
    assert!(j.doing(Deed::Sit).is_some());
    hold(&mut j, &lv, JUMP, 0.1);
    assert!(j.deed.is_none() && !j.hero.grounded, "up at once");
}

#[test]
fn a_well_that_leads_nowhere_gives_them_back() {
    let lv = room(&["place well 25 9 a"]);
    let mut j = Journey::begin(&lv, "a");
    walk_to(&mut j, &lv, 408.0);
    assert_eq!(hold(&mut j, &lv, JUMP, 3.0), [Event::Well('a')]);
    assert!(j.hero.grounded && j.deed.is_none() && j.hearts == HEARTS);
}
