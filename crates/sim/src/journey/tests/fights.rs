//! Fights, played out.

use super::*;
use crate::foe::{Act, Blow, Breed, Sort};
use crate::Saved;

/// A long level room with somebody in the middle of it, far from the fire.
fn arena(who: &str) -> Level {
    let mut lv = Level::new("t", 90, 20);
    for line in ["fill ground 0 18 90 2", "place campfire 5 17", "place spawn 7 17", who] {
        Cmd::parse(line).unwrap().apply(&mut lv).unwrap();
    }
    lv
}

/// Beside a troll who has been awake for a while.
fn before_the_troll(lv: &Level) -> Journey {
    let mut j = laden(lv, "a");
    j.roused.insert(("a".into(), 45, 17));
    j.muster(lv);
    j
}

pub(super) fn until(j: &mut Journey, lv: &Level, inp: Input, most: f32, done: impl Fn(&Journey) -> bool) -> Vec<Event> {
    let mut seen = vec![];
    for _ in 0..(most / DT) as i32 {
        if done(j) {
            return seen;
        }
        seen.extend(j.step(lv, inp));
    }
    panic!("it never happened: {:?} at {} and the hero at {}", j.foes[0].act, j.foes[0].x, j.hero.x);
}

#[test]
fn a_scarecrow_moves_only_behind_your_back() {
    let lv = arena("place scarecrow 45 17");
    let mut j = laden(&lv, "a");
    j.hero.x = 600.0;
    let home = j.foes[0].x;
    j.hero.facing = 1.0;
    hold(&mut j, &lv, NONE, 3.0);
    assert_eq!(j.foes[0].x, home, "looked at, it is a scarecrow");
    j.hero.facing = -1.0;
    let seen = until(&mut j, &lv, NONE, 6.0, |j| j.hearts < HEARTS);
    assert_eq!(seen, [Event::Struck]);
    assert!(j.hero.vx < 0.0, "thrown back by it");
    // Caught with its arm up, it stops.
    j.hearts = HEARTS;
    hold(&mut j, &lv, NONE, 1.2);
    j.hero.x = 640.0;
    let away = (j.hero.x - j.foes[0].x).signum();
    j.hero.facing = away;
    until(&mut j, &lv, NONE, 6.0, |j| matches!(j.foes[0].act, Act::Wind(_)));
    j.hero.facing = -away;
    hold(&mut j, &lv, NONE, 2.0);
    assert_eq!((j.foes[0].act, j.hearts), (Act::Still, HEARTS));
}

#[test]
fn three_cuts_are_enough_for_straw() {
    let lv = arena("place scarecrow 45 17");
    let mut j = laden(&lv, "a");
    j.hero.x = j.foes[0].x - 40.0;
    for left in [2, 1, 0] {
        until(&mut j, &lv, NONE, 5.0, |j| (j.foes[0].x - j.hero.x).abs() < 46.0 && j.foes[0].act != Act::Reel);
        hold(&mut j, &lv, ACT, SWING + 0.05);
        assert_eq!(j.foes[0].health, left, "one swing is one cut");
    }
    assert_eq!(j.foes[0].act, Act::Beaten);
    let hearts = j.hearts;
    hold(&mut j, &lv, NONE, 3.0);
    assert_eq!(j.hearts, hearts, "it does nothing more");
}

#[test]
fn a_shield_stops_a_swipe() {
    let lv = arena("place scarecrow 45 17");
    let mut j = laden(&lv, "a");
    j.pack.give(Item::Shield);
    j.take(Item::Shield);
    j.hero.x = j.foes[0].x - 30.0;
    j.foes[0].facing = -1.0;
    j.foes[0].begin(Act::Strike(Blow::Swipe));
    j.step(&lv, ACT);
    assert_eq!(hold(&mut j, &lv, ACT, 0.1), []);
    assert!(j.hero.parried < 0.2 && j.hearts == HEARTS);
}

#[test]
fn music_wakes_the_troll_and_he_stays_awake() {
    let lv = arena("place troll 45 17");
    let mut j = laden(&lv, "a");
    j.hero.x = 640.0;
    hold(&mut j, &lv, ACT, 1.0);
    assert_eq!(j.foes[0].act, Act::Still, "a sword only taps on him");
    j.take(Item::Pipes);
    assert_eq!(hold(&mut j, &lv, ACT, TUNE + 0.2), [Event::Roused(Breed::Troll)]);
    assert!(j.astir(lv.at(45, 17).unwrap()));
    // Whoever has to go and fetch a sword finds him still up.
    let j = Saved::parse(&Saved::of(&j).to_text()).unwrap().resume(&lv);
    assert_eq!(j.foes[0].act, Act::Ready);
}

#[test]
fn he_smashes_and_the_ground_answers() {
    let lv = arena("place troll 45 17");
    let mut j = before_the_troll(&lv);
    j.hero.x = j.foes[0].x - 90.0;
    until(&mut j, &lv, NONE, 3.0, |j| j.foes[0].act == Act::Wind(Blow::Smash));
    // Stepping back out of reach of his fists is not enough.
    let seen = until(&mut j, &lv, Input { axis: -1.0, ..NONE }, 0.45, |j| j.foes[0].x - j.hero.x > 150.0);
    assert_eq!(seen, []);
    until(&mut j, &lv, NONE, 1.5, |j| j.shots.iter().any(|s| s.sort == Sort::Ripple));
    let k = j.clone();
    let seen = until(&mut j, &lv, NONE, 2.0, |j| j.hearts < HEARTS);
    assert_eq!(seen, [Event::Struck], "a ripple finds whoever stands still");
    j = k;
    until(&mut j, &lv, NONE, 2.0, |j| j.shots.iter().any(|s| (s.x - j.hero.x).abs() < 34.0));
    hold(&mut j, &lv, JUMP, 0.8);
    assert_eq!(j.hearts, HEARTS, "and is jumped over");
}

#[test]
fn his_hand_closes_and_he_throws_what_he_caught() {
    let lv = arena("place troll 45 17");
    let mut j = before_the_troll(&lv);
    j.pack.give(Item::Shield);
    j.take(Item::Shield);
    (j.hero.x, j.hero.facing) = (j.foes[0].x - 70.0, 1.0);
    j.foes[0].facing = -1.0;
    j.foes[0].begin(Act::Wind(Blow::Grab));
    let seen = until(&mut j, &lv, ACT, 1.5, |j| j.doing(Deed::Gripped).is_some());
    assert_eq!(seen, [Event::Seized], "a shield is no help");
    hold(&mut j, &lv, NONE, 0.5);
    assert!(j.hero.y < 17.0 * TILE as f32 - 60.0 && j.hearts == HEARTS, "held up high");
    let from = j.hero.x;
    let seen = until(&mut j, &lv, NONE, 3.0, |j| j.hero.grounded);
    assert_eq!((seen, j.hearts), (vec![Event::Struck], HEARTS - 1));
    assert!((j.hero.x - from).abs() > 100.0, "a long way");
}

#[test]
fn he_throws_boulders_at_whoever_keeps_away() {
    let lv = arena("place troll 45 17");
    let mut j = before_the_troll(&lv);
    j.hero.x = j.foes[0].x - 260.0;
    until(&mut j, &lv, NONE, 4.0, |j| !j.shots.is_empty());
    let mut k = j.clone();
    let seen = until(&mut j, &lv, NONE, 2.0, |j| j.hearts < HEARTS);
    assert_eq!(seen, [Event::Struck], "standing still is a mistake");
    let run = Input { axis: 1.0, ..NONE };
    until(&mut k, &lv, run, 2.0, |k| k.shots.iter().all(|s| s.broken.is_some()));
    assert_eq!(k.hearts, HEARTS, "running in under it is not");
}

/// Plays him the way he is meant to be played: away from what is coming, and
/// in while he is spent. It has to be enough, with three hearts and a sword.
#[test]
fn he_can_be_beaten_and_leaves_a_life() {
    let lv = arena("place troll 45 17");
    let mut j = before_the_troll(&lv);
    j.hero.x = j.foes[0].x - 120.0;
    let mut seen = vec![];
    for i in 0..(180.0 / DT) as i32 {
        let f = &j.foes[0];
        let (dx, far) = (f.x - j.hero.x, (f.x - j.hero.x).abs());
        let to = dx.signum();
        let coming = |s: &crate::foe::Shot| s.broken.is_none() && (s.x - j.hero.x).abs() < 40.0;
        let ripple = j.shots.iter().any(|s| s.sort == Sort::Ripple && coming(s));
        let boulder = j.shots.iter().any(|s| s.sort == Sort::Boulder && s.broken.is_none());
        let inp = match f.act {
            _ if ripple || !j.hero.grounded => Input { jump: true, ..NONE },
            Act::Spent(_) if far > 44.0 => Input { axis: to, ..NONE },
            Act::Spent(_) if j.hero.facing != to => Input { axis: to, ..NONE },
            Act::Spent(_) => Input { act: i % 44 < 4, ..NONE },
            Act::Wind(_) | Act::Strike(_) if far < 170.0 => Input { axis: -to, ..NONE },
            _ if boulder => Input { axis: to, ..NONE },
            _ => NONE,
        };
        seen.extend(j.step(&lv, inp));
        if seen.contains(&Event::Found(Find::Life)) || j.hearts == 0 {
            break;
        }
    }
    assert!(j.hearts > 0, "beaten with {} of his strength left", j.foes[0].health);
    assert_eq!((j.foes[0].act, j.life), (Act::Beaten, HEARTS + 1), "he had {} left", j.foes[0].health);
    let k = Saved::parse(&Saved::of(&j).to_text()).unwrap().resume(&lv);
    assert!(k.foes.is_empty() && !k.astir(lv.at(45, 17).unwrap()), "he is only stone now");
}

#[test]
fn resting_puts_every_creature_back() {
    let mut lv = arena("place troll 45 17");
    Cmd::parse("place scarecrow 25 17").unwrap().apply(&mut lv).unwrap();
    let mut j = before_the_troll(&lv);
    let of = |j: &Journey, b: Breed| j.foes.iter().find(|f| f.breed == b).map(|f| (f.act, f.health, f.x));
    let (troll, crow) = (of(&j, Breed::Troll), of(&j, Breed::Scarecrow));
    for f in &mut j.foes {
        f.health = if f.breed == Breed::Troll { 3 } else { 0 };
        f.x += 30.0;
        f.begin(if f.breed == Breed::Troll { Act::Ready } else { Act::Beaten });
    }
    j.hearts = 1;
    assert_eq!(hold(&mut j, &lv, TALK, 1.0), [Event::Rest]);
    assert_eq!(of(&j, Breed::Troll), troll, "awake, but whole again and where he began");
    assert_eq!(of(&j, Breed::Scarecrow), crow);
}
