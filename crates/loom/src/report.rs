use sim::{unreached, Reach};
use std::fmt::Write;
use world::{lint, Level};

/// Everything wrong with a level, one line each.
pub fn check(lv: &Level) -> Vec<String> {
    let mut out = lint(lv);
    if lv.spawn().is_some() {
        for (x, y, w) in unreached(lv, &Reach::from_spawn(lv)) {
            out.push(format!("nobody can reach x {x} to {}, y {y}", x + w - 1));
        }
    }
    out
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
        let _ = writeln!(s, "{} {} {}", e.kind.name(), e.x, e.y);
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
        for file in std::fs::read_dir(dir).unwrap() {
            let path = file.unwrap().path();
            let lv = Level::parse(&std::fs::read_to_string(&path).unwrap()).unwrap();
            assert_eq!(check(&lv), Vec::<String>::new(), "{}", path.display());
        }
    }
}
