//! What happens when somebody plays by the lake.

use super::{fights::until, *};
use crate::foe::{Act, Blow, Breed, Foe};
use crate::Saved;

/// A bridge over deep water, and what lives under it.
fn lake() -> Level {
    let mut lv = Level::new("t", 110, 40);
    let lines = [
        "fill ground 0 18 110 22",
        "fill water 30 19 50 14",
        "fill plank 30 18 50 1",
        "place campfire 5 17",
        "place spawn 7 17",
        "place leviathan 55 17",
        "place vent 34 32",
    ];
    lines.iter().for_each(|l| Cmd::parse(l).unwrap().apply(&mut lv).unwrap());
    lv
}

fn before_the_lake(lv: &Level) -> Journey {
    let mut j = laden(lv, "a");
    j.roused.insert(("a".into(), 55, 17));
    j.muster(lv);
    j
}

#[test]
fn music_by_the_lake_is_answered() {
    let lv = lake();
    let mut j = laden(&lv, "a");
    j.take(Item::Pipes);
    j.hero.x = 700.0;
    assert_eq!(hold(&mut j, &lv, ACT, TUNE + 0.2), [Event::Roused(Breed::Leviathan)]);
    hold(&mut j, &lv, NONE, 3.0);
    assert_eq!(j.foes.len(), 5);
    assert!(j.foes.iter().all(|f| f.tip.1 < f.y - 50.0), "a head and four arms stand out of the water");
}

#[test]
fn an_arm_drags_them_under_or_throws_them() {
    let lv = lake();
    for (turns, how) in [(0, Event::Smothered), (1, Event::Struck)] {
        let mut j = before_the_lake(&lv);
        hold(&mut j, &lv, NONE, 0.3);
        j.hero.x = j.foes[1].x - 60.0;
        j.foes[1].facing = -1.0;
        j.foes[1].begin(Act::Wind(Blow::Grab));
        j.foes[1].set_turns(turns);
        assert_eq!(until(&mut j, &lv, NONE, 3.0, |j| j.doing(Deed::Gripped).is_some()), [Event::Seized]);
        let mut low = 0.0f32;
        let mut seen = j.step(&lv, NONE);
        while !j.hero.grounded {
            seen.extend(j.step(&lv, NONE));
            low = low.max(j.hero.y);
        }
        assert_eq!((seen, j.hearts), (vec![how], HEARTS - 1), "either way it costs one heart");
        let ground = 18.0 * TILE as f32;
        assert!(j.hero.y == ground && (low > ground + 60.0) == (how == Event::Smothered), "{low}");
        assert_eq!(j.hero.drowning, 0.0);
    }
}

#[test]
fn the_head_is_safe_until_every_arm_is_gone_and_then_it_burns() {
    let lv = lake();
    let mut j = before_the_lake(&lv);
    hold(&mut j, &lv, NONE, 0.3);
    j.foes[0].hit(0.0, 9, true);
    assert_eq!(j.foes[0].health, HEAD_HEALTH, "not even fire gets through");
    for f in &mut j.foes[1..] {
        f.hit(0.0, 99, false);
    }
    j.hero.x = j.foes[0].x - 170.0;
    let k = j.clone();
    let seen = until(&mut j, &lv, NONE, 8.0, |j| j.hearts < HEARTS);
    assert_eq!(seen, [Event::Struck], "whoever stands there is burnt");
    j = k;
    until(&mut j, &lv, NONE, 8.0, |j| j.foes[0].act == Act::Strike(Blow::Breath));
    // In under it, ahead of the fire, and there is its throat.
    hold(&mut j, &lv, RIGHT, 1.0);
    until(&mut j, &lv, NONE, 3.0, |j| matches!(j.foes[0].act, Act::Spent(_)));
    assert_eq!(j.hearts, HEARTS);
}

/// All of it, with a sword and a few more hearts than one sets out with.
#[test]
fn the_leviathan_can_be_beaten_and_the_fires_go_out() {
    let lv = lake();
    let mut j = before_the_lake(&lv);
    (j.hearts, j.life) = (6, 6);
    j.hero.x = j.foes[0].x - 60.0;
    let mut seen = vec![];
    for i in 0..(300.0 / DT) as i32 {
        let x = j.hero.x;
        let arms = j.foes[1..].iter().any(|f| f.act != Act::Beaten);
        // Something about to land, and which way is out from under it.
        let threat = j.foes.iter().find(|f| match f.act {
            Act::Wind(Blow::Lash | Blow::Grab) | Act::Strike(Blow::Lash | Blow::Grab) => (f.x - x).abs() < 190.0,
            Act::Wind(Blow::Bite) | Act::Strike(Blow::Bite) => true,
            _ => false,
        });
        let prey = if arms {
            let near = |f: &&Foe| (f.x - x).abs();
            j.foes[1..].iter().filter(|f| f.open()).min_by(|a, b| near(a).total_cmp(&near(b)))
        } else {
            Some(&j.foes[0]).filter(|f| matches!(f.act, Act::Spent(_)))
        };
        let breath = matches!(j.foes[0].act, Act::Wind(Blow::Breath) | Act::Strike(Blow::Breath));
        let lash = j.foes[1..].iter().any(|f| {
            matches!(f.act, Act::Wind(Blow::Lash) if f.share() > 0.80) || matches!(f.act, Act::Strike(Blow::Lash))
        });
        let go = |to: f32| Input { axis: (to - x).signum(), ..NONE };
        let inp = if lash || !j.hero.grounded {
            Input { jump: true, ..NONE }
        } else if breath {
            go(j.foes[0].x)
        } else if let Some(f) = threat {
            let away = if x < f.x { -1.0 } else { 1.0 };
            Input { axis: away, ..NONE }
        } else if let Some(f) = prey {
            let to = if arms { f.x } else { f.tip.0 };
            if (to - x).abs() > 40.0 || j.hero.facing != (to - x).signum() {
                go(to)
            } else {
                Input { act: i % 44 < 4, ..NONE }
            }
        } else {
            go(j.foes[0].x - 90.0)
        };
        seen.extend(j.step(&lv, inp));
        if j.hearts == 0 || seen.iter().any(|e| matches!(e, Event::Learned(_))) {
            break;
        }
    }
    let left: Vec<i32> = j.foes.iter().map(|f| f.health).collect();
    assert!(j.hearts > 0, "lost, with {left:?} to go");
    assert!(seen.ends_with(&[Event::Found(Find::Life), Event::Learned(world::Spell::Heartfire)]), "{left:?}");
    assert!(j.hero.hushed, "nothing feeds the fires now");
    let k = Saved::parse(&Saved::of(&j).to_text()).unwrap().resume(&lv);
    assert!(k.hero.hushed && k.foes.is_empty() && k.chant[0] == Some(world::Spell::Heartfire));
}
