use crate::{Kind, Level, Tile};

/// Mistakes that can be seen without playing the level.
pub fn lint(lv: &Level) -> Vec<String> {
    let mut out = vec![];
    if lv.spawn().is_none() {
        out.push("no spawn: add one with `place spawn X Y`".into());
    }
    for kind in [Kind::Campfire, Kind::Grave] {
        if lv.find(kind).is_none() {
            out.push(format!("no {0}: every room has one; add it with `place {0} X Y`", kind.name()));
        }
    }
    if lv.find(Kind::Grave).is_some() && lv.ghost.is_none() {
        out.push("the grave is empty: say what its ghost gives with `ghost dash`, `leap` or `cling`".into());
    }
    for e in &lv.entities {
        // The wide things look wrong, or are walked past, over an edge.
        let reach = match e.kind {
            Kind::Grave => 1,
            Kind::Well => 1,
            Kind::Waterfall => 2,
            _ => 0,
        };
        if (e.x - reach..=e.x + reach).any(|x| lv.solid(x, e.y) || !lv.floor(x, e.y + 1)) && reach > 0 {
            out.push(format!("{} at {} {} needs {} level tiles to stand on", e.kind.name(), e.x, e.y, reach * 2 + 1));
            continue;
        }
        let (n, x, y) = (e.kind.name(), e.x, e.y);
        let headroom = match e.kind {
            Kind::Well => 4,
            Kind::Waterfall => 7,
            _ => 0,
        };
        if (y - headroom + 1..=y).any(|y| lv.solid(x, y)) {
            out.push(format!("{n} at {x} {y} needs {headroom} clear cells, from its foot up"));
        }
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
