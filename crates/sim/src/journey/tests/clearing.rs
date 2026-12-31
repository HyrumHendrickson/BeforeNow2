//! The elder tree, and what it teaches.

use super::{fights::until, *};
use crate::foe::{Act, Blow, Breed, Sort};
use world::Spell;

fn clearing() -> Level {
    let mut lv = Level::new("t", 90, 40);
    for line in ["fill ground 0 28 90 12", "place campfire 5 27", "place spawn 7 27", "place elder 45 27"] {
        Cmd::parse(line).unwrap().apply(&mut lv).unwrap();
    }
    lv
}

fn before_the_tree(lv: &Level) -> Journey {
    let mut j = laden(lv, "a");
    j.roused.insert(("a".into(), 45, 27));
    j.muster(lv);
    j.hero.x = j.foes[0].x - 60.0;
    j
}

#[test]
fn music_wakes_the_tree() {
    let lv = clearing();
    let mut j = laden(&lv, "a");
    let e = *lv.at(45, 27).unwrap();
    assert!(!j.astir(&e), "it is a tree");
    j.take(Item::Pipes);
    j.hero.x = 660.0;
    assert_eq!(hold(&mut j, &lv, ACT, TUNE + 0.2), [Event::Roused(Breed::Elder)]);
    assert!(j.astir(&e) && j.foes.len() == 3);
}

#[test]
fn roots_come_up_where_the_earth_stirred() {
    let lv = clearing();
    let mut j = before_the_tree(&lv);
    until(&mut j, &lv, NONE, 4.0, |j| j.shots.iter().any(|s| s.sort == Sort::Root));
    let mut k = j.clone();
    assert_eq!(until(&mut j, &lv, NONE, 1.0, |j| j.hearts < HEARTS), [Event::Struck], "under whoever stood still");
    // There is time to leave.
    let from = k.hero.x;
    hold(&mut k, &lv, RIGHT, 0.5);
    assert!(k.hearts == HEARTS && k.hero.x > from + 40.0);
}

#[test]
fn a_bough_rakes_the_ground_and_is_jumped() {
    let lv = clearing();
    let mut j = before_the_tree(&lv);
    j.hero.x = j.foes[0].x - 120.0;
    j.foes[0].facing = -1.0;
    j.foes[0].begin(Act::Wind(Blow::Rake));
    let mut k = j.clone();
    assert_eq!(until(&mut j, &lv, NONE, 3.0, |j| j.hearts < HEARTS), [Event::Struck]);
    let near = |k: &Journey| {
        k.foes
            .iter()
            .any(|f| f.act == Act::Strike(Blow::Rake) && f.tip.1 > f.y - 30.0 && (f.tip.0 - k.hero.x).abs() < 52.0)
    };
    until(&mut k, &lv, NONE, 3.0, near);
    hold(&mut k, &lv, JUMP, 0.7);
    assert_eq!(k.hearts, HEARTS);
}

#[test]
fn six_cuts_ripen_a_heart_and_harm_does_not_undo_them() {
    let lv = clearing();
    let mut j = before_the_tree(&lv);
    j.hearts = 1;
    j.ripen(1);
    assert_eq!(j.sap, 0.0, "not before it is learned");
    j.learn(Spell::Ripening);
    j.ripen(4);
    assert_eq!((j.hearts, j.sap), (1, 4.0));
    j.hearts = 3;
    j.harm(&mut vec![], Event::Struck);
    assert_eq!((j.hearts, j.sap), (2, 4.0), "a heart is lost, and what had ripened is kept");
    j.ripen(1);
    assert_eq!((j.hearts, j.sap), (2, 5.0));
    j.ripen(1);
    assert_eq!((j.hearts, j.sap), (3, 0.0));
    j.ripen(1);
    assert_eq!(j.sap, 0.0, "whole, there is nothing to ripen");
    // And it is the sword that does it.
    j.hearts = 1;
    (j.hero.x, j.hero.facing) = (j.foes[0].x - 50.0, 1.0);
    hold(&mut j, &lv, ACT, SWING);
    assert_eq!(j.sap, 1.0);
}

/// With three hearts and a sword, staying close and minding the ground.
#[test]
fn the_tree_can_be_felled() {
    let lv = clearing();
    let mut j = before_the_tree(&lv);
    let mut seen = vec![];
    let mut fled = 0.0;
    for i in 0..(240.0 / DT) as i32 {
        let (x, tree) = (j.hero.x, j.foes[0].clone());
        let under = |s: &&crate::foe::Shot| s.broken.is_none() && (s.x - x).abs() < 24.0;
        let danger = j.shots.iter().find(under).map(|s| s.x);
        let rake = j.foes[1..].iter().any(|f| matches!(f.act, Act::Strike(Blow::Rake)) && (f.tip.0 - x).abs() < 62.0);
        let side = if x < tree.x { -1.0 } else { 1.0 };
        let post = tree.x + side * 62.0;
        let inp = if rake || !j.hero.grounded {
            Input { jump: true, ..NONE }
        } else if let Some(d) = danger {
            if fled == 0.0 {
                fled = if (d - x).abs() < 3.0 { side } else { (x - d).signum() };
            }
            Input { axis: fled, ..NONE }
        } else {
            fled = 0.0;
            if (x - post).abs() > 14.0 {
                Input { axis: (post - x).signum(), ..NONE }
            } else if j.hero.facing != -side {
                Input { axis: -side, ..NONE }
            } else {
                Input { act: i % 44 < 4, ..NONE }
            }
        };
        seen.extend(j.step(&lv, inp));
        if j.hearts == 0 || seen.iter().any(|e| matches!(e, Event::Learned(_))) {
            break;
        }
    }
    assert!(j.hearts > 0, "lost, with {} to go", j.foes[0].health);
    assert!(seen.ends_with(&[Event::Found(Find::Life), Event::Learned(Spell::Ripening)]));
    assert!(j.beaten(lv.at(45, 27).unwrap()));
}
