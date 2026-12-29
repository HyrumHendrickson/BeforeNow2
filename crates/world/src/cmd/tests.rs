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
        "place door 3 4 b",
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
fn doors_take_the_next_free_letter() {
    let mut lv = Level::new("t", 9, 4);
    for line in ["place door 0 0", "place door 2 0 c", "place door 4 0", "place door 6 0 a"] {
        Cmd::parse(line).unwrap().apply(&mut lv).unwrap();
    }
    assert_eq!(lv.doors().collect::<Vec<_>>(), [('c', 2, 0), ('b', 4, 0), ('a', 6, 0)]);
}
