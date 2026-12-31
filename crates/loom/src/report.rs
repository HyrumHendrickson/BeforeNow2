use sim::{unreached, Reach};
use std::fmt::Write;
use world::{lint, Entity, Issue, Kind, Level, Power, Powers, Tile};

/// Everything wrong with a level, one line each. The fire and the ways in and
/// out have to be within reach of a hero without any powers. A find may ask for
/// some, and a grave for any but the one its own ghost gives.
pub fn check(lv: &Level) -> Vec<Issue> {
    let mut out = lint(lv);
    if lv.spawn().is_none() {
        return out;
    }
    let plain = Reach::from_spawn(lv, Powers::default());
    let far = |e: &&Entity| !plain.has(e.x, e.y) && lv.floor(e.x, e.y + 1);
    for e in lv.entities.iter().filter(far) {
        let (means, how) = match e.kind {
            Kind::Campfire | Kind::Well | Kind::Doorway => (None, "without powers".to_string()),
            Kind::Item => (Some(Powers::EVERY), "even with every power".into()),
            Kind::Grave => {
                let mut others = Powers::default();
                let own = e.ghost();
                Power::ALL.into_iter().filter(|&p| Some(p) != own).for_each(|p| others.give(p));
                (Some(others), format!("without {}, which only it gives", e.tag))
            }
            _ => continue,
        };
        if means.is_none_or(|p| !Reach::from_spawn(lv, p).has(e.x, e.y)) {
            let text = format!("nobody can reach the {} at {} {} {how}", e.kind.name(), e.x, e.y);
            out.push(Issue { at: Some((e.x, e.y)), text });
        }
    }
    out.extend(traps(lv, &plain, false, ""));
    for p in Power::ALL.into_iter().filter(|p| p.moves()) {
        let mut one = Powers::default();
        one.give(p);
        out.extend(traps(lv, &Reach::from_spawn(lv, one), p == Power::Swim, &format!(" with only {}", p.name())));
    }
    if !unreached(lv, &plain).is_empty() {
        for (x, y, w) in unreached(lv, &Reach::from_spawn(lv, Powers::EVERY)) {
            let text = format!("nobody can reach x {x} to {}, y {y}, even with every power", x + w - 1);
            out.push(Issue { at: Some((x, y)), text });
        }
    }
    out
}

/// Places a hero can get into, but not from there out of the room.
fn traps(lv: &Level, reach: &Reach, swims: bool, how: &str) -> Vec<Issue> {
    let wells: Vec<_> =
        lv.entities.iter().filter(|e| matches!(e.kind, Kind::Well | Kind::Doorway)).map(|e| (e.x, e.y)).collect();
    if wells.is_empty() {
        return vec![];
    }
    let mut stuck = reach.stuck(&wells);
    // Whoever cannot swim is put back on the bank.
    stuck.retain(|&(x, y)| swims || lv.get(x, y) != Tile::Water);
    stuck.sort_by_key(|&(x, y)| (y, x));
    let joined = |a: &(i32, i32), b: &(i32, i32)| a.1 == b.1 && a.0 + 1 == b.0;
    let runs = stuck.chunk_by(joined).map(|run| {
        let ((x, y), (last, _)) = (run[0], run[run.len() - 1]);
        Issue {
            at: Some((x, y)),
            text: format!("a hero{how} is stuck at x {x} to {last}, y {y}: no way on to a way out"),
        }
    });
    runs.collect()
}

/// Ledges that ask for a power, and the least that will do. Not mistakes:
/// this is how a designer sees that a secret is really shut, and to what.
pub fn gated(lv: &Level) -> Vec<String> {
    let plain = unreached(lv, &Reach::from_spawn(lv, Powers::default()));
    if lv.spawn().is_none() || plain.is_empty() {
        return vec![];
    }
    let one = |p: Power| {
        let mut one = Powers::default();
        one.give(p);
        (p, Reach::from_spawn(lv, one))
    };
    let with: Vec<_> = Power::ALL.into_iter().filter(|p| p.moves()).map(one).collect();
    plain
        .into_iter()
        .map(|(x, y, w)| {
            let enough: Vec<&str> =
                with.iter().filter(|(_, r)| (x..x + w).any(|tx| r.has(tx, y))).map(|(p, _)| p.name()).collect();
            let need = if enough.is_empty() { "several powers together".into() } else { enough.join(" or ") };
            format!("x {x} to {}, y {y} needs {need}", x + w - 1)
        })
        .collect()
}

/// The map as text. Rulers count tiles; letters mark things, listed below.
pub fn map(lv: &Level, area: Option<[i32; 4]>) -> String {
    let [x, y, w, h] = area.unwrap_or([0, 0, lv.w, lv.h]);
    let (x0, y0, x1, y1) = (x.max(0), y.max(0), (x + w).min(lv.w), (y + h).min(lv.h));
    let mut s = format!("{} ({}, {} x {})\n", lv.name, lv.biome.name(), lv.w, lv.h);
    let ruler = |f: &dyn Fn(i32) -> char| (x0..x1).map(f).collect::<String>();
    let digit = |n: i32| char::from(b'0' + (n % 10) as u8);
    let _ = writeln!(s, "     {}", ruler(&|x| if x % 10 == 0 { digit(x / 10) } else { ' ' }));
    let _ = writeln!(s, "     {}", ruler(&digit));
    for y in y0..y1 {
        let row = (x0..x1).map(|x| match lv.entities.iter().find(|e| (e.x, e.y) == (x, y)) {
            Some(e) => e.kind.name().chars().next().unwrap_or('?').to_ascii_uppercase(),
            None => lv.get(x, y).glyph(),
        });
        let _ = writeln!(s, "{y:4} {}", row.collect::<String>());
    }
    for e in lv.entities.iter().filter(|e| (x0..x1).contains(&e.x) && (y0..y1).contains(&e.y)) {
        let _ = writeln!(s, "{}", format!("{} {} {} {}", e.kind.name(), e.x, e.y, e.tag).trim_end());
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every level that ships must be finished: no mistakes, nothing sealed off.
    #[test]
    fn shipped_levels_are_sound() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../levels");
        let files = std::fs::read_dir(dir).unwrap().map(|f| f.unwrap().path());
        for path in files.filter(|p| p.extension().is_some_and(|e| e == "level")) {
            let lv = Level::parse(&std::fs::read_to_string(&path).unwrap()).unwrap();
            assert_eq!(check(&lv), Vec::<Issue>::new(), "{}", path.display());
        }
    }

    /// Every room that ships rewards every way of moving: it has somewhere to
    /// stand that this one opens by itself, and all the others by themselves
    /// do not.
    #[test]
    fn shipped_rooms_have_a_place_for_each_way_of_moving() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../levels");
        for room in ["meadow", "fen", "fjord"] {
            let lv = Level::parse(&std::fs::read_to_string(format!("{dir}/{room}.level")).unwrap()).unwrap();
            let notes = gated(&lv);
            for p in [Power::Dash, Power::Leap, Power::Cling, Power::Swim] {
                let only = format!("needs {}", p.name());
                assert!(notes.iter().any(|n| n.ends_with(&only)), "{room} has nothing for {}: {notes:?}", p.name());
            }
        }
    }
}
