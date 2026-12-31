//! Incantations, the relic, and doors.

use super::*;
use crate::foe::Act;
use world::Spell;

const CAST_IT: Input = Input { cast: true, ..NONE };

fn caster(lv: &Level, spell: Spell) -> Journey {
    let mut j = laden(lv, "a");
    j.take(Item::Candle);
    assert!(j.learn(spell) && j.chant == [Some(spell), None]);
    j
}

#[test]
fn a_fireball_spends_the_flame_and_goes_through_stone() {
    let lv = room(&["place troll 25 9", "place scarecrow 24 9"]);
    let mut j = caster(&lv, Spell::Fireball);
    (j.hero.x, j.hero.facing) = (290.0, 1.0);
    assert_eq!(hold(&mut j, &lv, CAST_IT, 0.1), [Event::Unable(Spell::Fireball)], "the candle has to be lit");
    j.flame = true;
    j.foes.iter_mut().for_each(|f| f.begin(Act::Ready));
    assert_eq!(hold(&mut j, &lv, CAST_IT, 0.1), []);
    assert!(!j.flame && j.fireballs.len() == 1);
    hold(&mut j, &lv, NONE, 1.0);
    let health: Vec<i32> = j.foes.iter().map(|f| f.health).collect();
    assert_eq!(health, [TROLL_HEALTH - FIREBALL_CUTS, CROW_HEALTH - FIREBALL_CUTS]);
    assert_eq!(j.foes[1].act, Act::Beaten);
}

#[test]
fn heartfire_costs_a_heart_and_never_the_last() {
    let lv = room(&[]);
    let mut j = caster(&lv, Spell::Heartfire);
    assert_eq!(hold(&mut j, &lv, CAST_IT, 0.1), [Event::CandleLit]);
    assert_eq!((j.flame, j.hearts, j.life), (true, HEARTS - 1, HEARTS));
    (j.flame, j.hearts) = (false, 1);
    hold(&mut j, &lv, NONE, 1.0);
    assert_eq!(hold(&mut j, &lv, CAST_IT, 0.1), [Event::Unable(Spell::Heartfire)]);
    assert_eq!(j.hearts, 1);
}

#[test]
fn a_second_incantation_needs_the_ghost_that_makes_room() {
    let lv = room(&[]);
    let mut j = caster(&lv, Spell::Fireball);
    j.learn(Spell::Heartfire);
    assert_eq!(j.chant, [Some(Spell::Fireball), None]);
    j.ready(Spell::Heartfire);
    assert_eq!(j.chant, [Some(Spell::Heartfire), None]);
    j.hero.powers.give(Power::Chant);
    j.ready(Spell::Fireball);
    assert_eq!(j.chant, [Some(Spell::Fireball), Some(Spell::Heartfire)]);
    // One lights what the other throws.
    let seen = hold(&mut j, &lv, Input { cast2: true, ..NONE }, 0.6);
    assert_eq!(seen, [Event::CandleLit]);
    hold(&mut j, &lv, CAST_IT, 0.1);
    assert_eq!(j.fireballs.len(), 1);
}

#[test]
fn the_relic_mends_a_heart_every_five_seconds_while_held() {
    let lv = room(&[]);
    let mut j = laden(&lv, "a");
    j.pack.give(Item::Relic);
    j.hearts = 1;
    hold(&mut j, &lv, NONE, 6.0);
    assert_eq!(j.hearts, 1, "in the pack it does nothing");
    j.take(Item::Relic);
    hold(&mut j, &lv, NONE, 2.5);
    assert!((j.sap / RIPE - 0.5).abs() < 0.02, "half grown at half the time");
    hold(&mut j, &lv, NONE, 2.4);
    assert_eq!(j.hearts, 1);
    hold(&mut j, &lv, NONE, 0.2);
    assert_eq!(j.hearts, 2);
    // Put away, it stops, and what has grown stays.
    let grown = j.sap;
    j.held = [None; 2];
    hold(&mut j, &lv, NONE, 3.0);
    assert_eq!((j.hearts, j.sap), (2, grown));
    j.take(Item::Relic);
    hold(&mut j, &lv, NONE, 30.0);
    assert_eq!(j.hearts, j.life);
}

#[test]
fn a_key_opens_a_building_for_good() {
    let lv = room(&["place cottage 25 9 c", "place cottage 33 9"]);
    let inside = room(&["place doorway 12 9 a"]);
    let mut j = laden(&lv, "a");
    j.hero.x = 408.0;
    assert_eq!(j.near(&lv), Some(Near::Shut));
    assert_eq!(hold(&mut j, &lv, TALK, 1.0), []);
    j.pack.give(Item::Key);
    j.take(Item::Key);
    assert_eq!(j.near(&lv), Some(Near::Lock));
    assert_eq!(hold(&mut j, &lv, ACT, 1.0), [Event::Unlocked, Event::Door('c')]);
    j.enter(&inside, "b", 'a');
    assert!(j.hero.grounded && j.deed.is_none() && (j.hero.x - 200.0).abs() < 1.0);
    assert_eq!(hold(&mut j, &inside, TALK, 1.0), [Event::Door('a')], "nobody is locked in");
    j.enter(&lv, "a", 'c');
    j.take(Item::Sword);
    assert_eq!(hold(&mut j, &lv, TALK, 1.0), [Event::Door('c')], "and it stays open");
    j.hero.x = 33.5 * TILE as f32;
    assert_eq!(j.near(&lv), None, "without a letter it is only a picture");
}
