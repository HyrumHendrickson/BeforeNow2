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
        "ghost dash",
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
