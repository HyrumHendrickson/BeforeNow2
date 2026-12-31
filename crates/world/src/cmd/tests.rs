use super::*;

#[test]
fn prints_what_it_parses() {
    for line in [
        "fill ground 1 2 3 4",
        "fill air 1 2",
        "place oak 3 4",
        "remove 3 4",
        "name A B",
        "biome swamp",
        "flood water 1 2",
        "place grave 3 4 swim",
        "place item 3 4 shield",
        "set 3 4 candle",
        "move 1 2 3 4",
        "clear 1 2 3 4",
        "copy 1 2 3 4 5 6",
        "grow 1 -2 3 0",
        "place well 3 4 b",
        "place waterfall 3 4 c",
        "resize 9 9",
    ] {
        assert_eq!(Cmd::parse(line).unwrap().to_string(), line);
    }
    assert!(Cmd::parse("fill lava 1 2").is_err());
    assert!(Cmd::parse("place oak 1").is_err());
}

#[test]
fn keeps_one_spawn_and_clips_fills() {
    let mut lv = Level::new("t", 4, 4);
    for line in ["place spawn 0 0", "place spawn 2 2", "fill ground -1 3 99 1"] {
        Cmd::parse(line).unwrap().apply(&mut lv).unwrap();
    }
    assert_eq!(lv.spawn(), Some((2, 2)));
    assert_eq!(lv.entities.len(), 1);
    assert!((0..4).all(|x| lv.solid(x, 3)));
    assert!(Cmd::parse("fill ground 4 0").unwrap().apply(&mut lv).is_err());
}

#[test]
fn ways_share_their_letters_and_take_the_next_free() {
    let mut lv = Level::new("t", 9, 4);
    for line in ["place well 0 0", "place waterfall 2 0 c", "place waterfall 4 0", "place door 6 0 a"] {
        Cmd::parse(line).unwrap().apply(&mut lv).unwrap();
    }
    let ways: Vec<_> = lv.ways().map(|(c, e)| (c, e.kind, e.x)).collect();
    // `door` is what wells were called at first.
    assert_eq!(ways, [('c', Kind::Waterfall, 2), ('b', Kind::Waterfall, 4), ('a', Kind::Well, 6)]);
}

fn field(lines: &[&str]) -> Level {
    let mut lv = Level::new("t", 20, 10);
    lines.iter().for_each(|l| Cmd::parse(l).unwrap().apply(&mut lv).unwrap());
    lv
}

fn fails(lv: &Level, line: &str) -> bool {
    let mut next = lv.clone();
    Cmd::parse(line).unwrap().apply(&mut next).is_err() && next == *lv
}

#[test]
fn things_can_be_moved_and_turned_into_their_like() {
    let mut lv = field(&["place grave 2 5", "place item 4 5 sword", "place well 6 5", "place waterfall 8 5"]);
    for line in ["move 2 5 3 6", "set 3 6 swim", "set 4 5 boomerang", "set 8 5 a"] {
        Cmd::parse(line).unwrap().apply(&mut lv).unwrap();
    }
    assert_eq!(lv.at(3, 6).unwrap().ghost(), Some(crate::Power::Swim));
    assert_eq!(lv.at(4, 5).unwrap().item(), Some(crate::Item::Boomerang));
    assert_eq!((lv.at(6, 5).unwrap().letter(), lv.at(8, 5).unwrap().letter()), (Some('b'), Some('a')), "they trade");
    assert!(fails(&lv, "move 3 6 4 5") && fails(&lv, "move 0 0 1 1") && fails(&lv, "set 3 6 sword"));
}

#[test]
fn floods_stop_at_what_is_different() {
    let lv = field(&["fill ground 0 5 20 1", "flood water 3 7"]);
    assert_eq!((lv.get(19, 9), lv.get(3, 5), lv.get(3, 4)), (Tile::Water, Tile::Ground, Tile::Air));
}

#[test]
fn copies_find_free_letters_and_leave_single_things() {
    let mut lv = field(&["fill ground 0 5 4 1", "place well 1 4 a", "place spawn 2 4", "place item 3 4 pipes"]);
    Cmd::parse("copy 0 4 4 2 10 4").unwrap().apply(&mut lv).unwrap();
    assert_eq!(lv.at(11, 4).unwrap().letter(), Some('b'));
    assert_eq!((lv.spawn(), lv.get(13, 5)), (Some((2, 4)), Tile::Ground));
    assert_eq!(lv.at(13, 4).unwrap().item(), Some(crate::Item::Pipes));
    // Overlapping its own source copies what was there before.
    Cmd::parse("copy 0 4 4 2 2 4").unwrap().apply(&mut lv).unwrap();
    assert_eq!(lv.at(5, 4).unwrap().item(), Some(crate::Item::Pipes));
}

#[test]
fn growing_moves_everything_along_and_shrinking_crops() {
    let mut lv = field(&["fill ground 0 8 20 2", "place oak 0 7"]);
    Cmd::parse("grow 3 2 0 1").unwrap().apply(&mut lv).unwrap();
    assert_eq!((lv.w, lv.h, lv.get(0, 10), lv.get(0, 9)), (23, 13, Tile::Ground, Tile::Air));
    assert!(lv.at(3, 9).is_some() && lv.get(5, 12) == Tile::Ground && lv.get(5, 0) == Tile::Air);
    Cmd::parse("grow -4 0 0 0").unwrap().apply(&mut lv).unwrap();
    assert!(lv.w == 19 && lv.entities.is_empty());
    assert!(fails(&lv, "grow -19 0 0 0"));
}
