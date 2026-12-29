use crate::{Kind, Level, Tile};

/// Mistakes that can be seen without playing the level.
pub fn lint(lv: &Level) -> Vec<String> {
    let mut out = vec![];
    if lv.spawn().is_none() {
        out.push("no spawn: add one with `place spawn X Y`".into());
    }
    for e in &lv.entities {
        let (n, x, y) = (e.kind.name(), e.x, e.y);
        if lv.solid(x, y) {
            out.push(format!("{n} at {x} {y} is buried"));
        } else if e.kind != Kind::Wisp && !lv.floor(x, y + 1) {
            out.push(format!("{n} at {x} {y} is floating: nothing to stand on at {x} {}", y + 1));
        }
        if e.kind == Kind::Spawn && (lv.solid(x, y - 1) || lv.get(x, y) == Tile::Thorn) {
            out.push(format!("spawn at {x} {y} needs two clear cells"));
        }
    }
    out
}
