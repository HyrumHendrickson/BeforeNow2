use super::*;
use world::{Cmd, Power};

fn room(lines: &[&str]) -> Level {
    let mut lv = Level::new("t", 40, 12);
    let base = ["fill ground 0 10 40 2", "place spawn 5 9", "place campfire 5 9", "place grave 20 9 dash"];
    for line in base.iter().chain(lines) {
        Cmd::parse(line).unwrap().apply(&mut lv).unwrap();
    }
    // The fire takes the spawn's cell, so put the spawn back beside it.
    Cmd::parse("place spawn 6 9").unwrap().apply(&mut lv).unwrap();
    lv
}

const NONE: Input = Input {
    axis: 0.0,
    jump: false,
    down: false,
    act: false,
    act2: false,
    talk: false,
    dash: false,
    cast: false,
    cast2: false,
    guard: false,
};
const TALK: Input = Input { talk: true, ..NONE };
const ACT: Input = Input { act: true, talk: false, ..TALK };
const RIGHT: Input = Input { axis: 1.0, talk: false, ..TALK };

const JUMP: Input = Input { jump: true, talk: false, ..TALK };

/// A journey with the first three items already in the pack, sword in hand.
fn laden(lv: &Level, room: &str) -> Journey {
    let mut j = Journey::begin(lv, room);
    [Item::Pipes, Item::Candle, Item::Sword].into_iter().for_each(|i| j.pack.give(i));
    j.take(Item::Sword);
    j
}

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
    let mut j = laden(&a, "a");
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
    assert!(j.fire_burns() && j.flame && j.rest == "a", "lighting it is not yet sitting by it");
    hold(&mut j, &b, TALK, 1.0);
    assert_eq!(j.rest, "b");
    j.take(Item::Sword);
    assert!(!j.flame, "put away, it goes out");
}

#[test]
fn harm_puts_out_the_candle_and_three_wounds_end_it() {
    let lv = room(&["place spawn 6 9", "fill thorn 12 9"]);
    let mut j = laden(&lv, "a");
    j.take(Item::Candle);
    hold(&mut j, &lv, TALK, 0.1);
    assert!(j.flame);
    let mut seen = vec![];
    while j.hearts > 0 {
        seen.extend(hold(&mut j, &lv, RIGHT, 0.05));
        assert!(j.flame == (j.hearts == HEARTS));
    }
    assert_eq!(seen, [Event::Hurt, Event::Hurt, Event::Fall]);
    j.wake(&lv);
    assert_eq!(j.hearts, HEARTS);
    assert!(j.doing(Deed::Sit).is_some(), "they wake where they last sat");
}

#[test]
fn pipes_wake_the_ghost_and_its_gift_is_kept() {
    let lv = room(&[]);
    let mut j = laden(&lv, "a");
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
    j.absorb();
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
    let mut j = laden(&lv, "a");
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
    let mut j = laden(&lv, "a");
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
    let mut j = laden(&lv, "a");
    walk_to(&mut j, &lv, 408.0);
    assert_eq!(hold(&mut j, &lv, JUMP, 3.0), [Event::Well('a')]);
    assert!(j.hero.grounded && j.deed.is_none() && j.hearts == HEARTS);
}

#[test]
fn they_set_out_with_nothing_and_find_each_thing_once() {
    let lines = ["place item 10 9 shield", "place item 14 9 shield", "place item 17 9 sword"];
    let lv = room(&lines);
    let mut j = Journey::begin(&lv, "a");
    assert_eq!(hold(&mut j, &lv, ACT, 0.2), []);
    assert!(j.deed.is_none(), "empty hands do nothing");
    assert_eq!(walk_to(&mut j, &lv, 168.0), [Event::Found(Find::Item(Item::Shield))]);
    assert_eq!(j.stands(lv.at(10, 9).unwrap()), Stands::Nothing);
    assert_eq!(j.stands(lv.at(14, 9).unwrap()), Stands::Life, "its copy has given way");
    j.hearts = 1;
    assert_eq!(walk_to(&mut j, &lv, 232.0), [Event::Found(Find::Life)]);
    assert_eq!((j.life, j.hearts), (HEARTS + 1, HEARTS + 1));
    assert_eq!(j.stands(lv.at(14, 9).unwrap()), Stands::Nothing, "and that is found once too");
    assert_eq!(walk_to(&mut j, &lv, 280.0), [Event::Found(Find::Item(Item::Sword))]);
    assert_eq!(j.held, [Some(Item::Shield), None], "the hand was full, so it waits in the pack");
}

#[test]
fn a_ghost_with_two_graves_leaves_both_and_one_stone_stays() {
    let lv = room(&["place grave 30 9 dash", "place grave 35 9 swim"]);
    let mut j = laden(&lv, "a");
    j.take(Item::Pipes);
    walk_to(&mut j, &lv, 328.0);
    hold(&mut j, &lv, ACT, TUNE + 0.2);
    assert_eq!(j.ghost.map(|g| (g.grave, g.power)), Some(((20, 9), Power::Dash)), "the nearest hears");
    j.absorb();
    hold(&mut j, &lv, Input::default(), TAKE + 0.1);
    let there = |x| j.stands(lv.at(x, 9).unwrap());
    assert_eq!([there(20), there(30), there(35)], [Stands::Itself, Stands::Life, Stands::Itself]);
}

#[test]
fn a_second_hand_holds_a_second_thing() {
    let lv = room(&[]);
    let mut j = laden(&lv, "a");
    j.take(Item::Candle);
    assert_eq!(j.held, [Some(Item::Candle), None]);
    j.hero.powers.give(Power::Carry);
    j.take(Item::Sword);
    j.flame = true;
    assert_eq!(j.held, [Some(Item::Sword), Some(Item::Candle)]);
    hold(&mut j, &lv, ACT, 0.1);
    assert!(j.doing(Deed::Swing).is_some() && j.flame, "light in one hand, a blade in the other");
    j.take(Item::Pipes);
    assert!(!j.flame, "put away, it goes out");
}

#[test]
fn a_shield_stops_what_is_ahead_and_nothing_else() {
    let lv = room(&["fill thorn 12 9", "fill thorn 16 9"]);
    let mut j = laden(&lv, "a");
    j.pack.give(Item::Shield);
    j.take(Item::Shield);
    // Between the two, facing the first, and touching it.
    (j.hero.x, j.hero.facing) = (211.0, -1.0);
    let mut stand = |inp: Input| (0..40).flat_map(|_| j.step(&lv, inp)).collect::<Vec<_>>();
    assert_eq!(stand(ACT), []);
    assert_eq!(stand(Input { axis: 1.0, ..ACT }), [], "backing away, still facing it");
    assert!(j.hero.facing < 0.0 && j.hero.x > 215.0 && j.hero.vx < RUN * 0.5);
    (j.hero.x, j.hero.facing) = (211.0, 1.0);
    assert_eq!(j.step(&lv, ACT), [Event::Hurt], "from behind it is no help");
}

#[test]
fn a_boomerang_comes_back_with_what_it_met() {
    let lv = room(&["place item 11 9 candle", "fill ground 24 0 1 12"]);
    let mut j = Journey::begin(&lv, "a");
    j.pack.give(Item::Boomerang);
    j.take(Item::Boomerang);
    let seen = hold(&mut j, &lv, ACT, 0.4);
    assert_eq!(seen, [Event::Found(Find::Item(Item::Candle))]);
    assert!(j.boomerang.as_ref().is_some_and(|b| b.x > 190.0));
    hold(&mut j, &lv, Input::default(), 1.2);
    assert!(j.boomerang.is_none(), "caught again");
    // Thrown at a wall it turns early, and running away does not lose it.
    j.hero.x = 370.0;
    hold(&mut j, &lv, ACT, 0.05);
    hold(&mut j, &lv, Input { axis: -1.0, ..NONE }, 1.5);
    assert!(j.boomerang.is_none());
}

mod clearing;
mod fights;
mod lake;
mod magic;
