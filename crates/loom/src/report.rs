use sim::{unreached, Reach};
use std::fmt::Write;
use world::{lint, Kind, Level, Power, Powers};

/// Everything wrong with a level, one line each. What a room holds has to be
/// within reach of a hero without any powers.
pub fn check(lv: &Level) -> Vec<String> {
    let mut out = lint(lv);
    if lv.spawn().is_none() {
        return out;
    }
    let plain = Reach::from_spawn(lv, Powers::default());
    for e in lv.entities.iter().filter(|e| matches!(e.kind, Kind::Campfire | Kind::Grave | Kind::Door)) {
        if !plain.has(e.x, e.y) && lv.floor(e.x, e.y + 1) {
            out.push(format!("nobody can reach the {} at {} {} without powers", e.kind.name(), e.x, e.y));
        }
    }
    if !unreached(lv, &plain).is_empty() {
        for (x, y, w) in unreached(lv, &Reach::from_spawn(lv, Powers::EVERY)) {
            out.push(format!("nobody can reach x {x} to {}, y {y}, even with every power", x + w - 1));
        }
    }
    out
}

/// Ledges that ask for a power, and the least that will do. Not mistakes:
/// this is how a designer sees that a secret is really shut, and to what.
pub fn gated(lv: &Level) -> Vec<String> {
    let plain = unreached(lv, &Reach::from_spawn(lv, Powers::default()));
    if lv.spawn().is_none() || plain.is_empty() {
        return vec![];
    }
    let with = Power::ALL.map(|p| {
        let mut one = Powers::default();
        one.give(p);
        (p, Reach::from_spawn(lv, one))
    });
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
    if let Some(p) = lv.ghost {
        let _ = writeln!(s, "its ghost gives {}", p.name());
    }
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
        let letter = e.letter.map(|c| format!(" {c}")).unwrap_or_default();
        let _ = writeln!(s, "{} {} {}{letter}", e.kind.name(), e.x, e.y);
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
            assert_eq!(check(&lv), Vec::<String>::new(), "{}", path.display());
        }
    }
}
