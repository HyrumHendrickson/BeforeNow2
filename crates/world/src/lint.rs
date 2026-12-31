use crate::{Kind, Level, Tile};

/// Something wrong with a level, and where to look for it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Issue {
    pub at: Option<(i32, i32)>,
    pub text: String,
}

/// Mistakes that can be seen without playing the level.
pub fn lint(lv: &Level) -> Vec<Issue> {
    let mut out = vec![];
    // Nobody has to rest indoors.
    let house = lv.find(Kind::Doorway).is_some();
    for kind in [Kind::Spawn, Kind::Campfire].into_iter().filter(|&k| !house || k == Kind::Spawn) {
        if lv.find(kind).is_none() {
            let text = format!("no {0}: every room has one; add it with `place {0} X Y`", kind.name());
            out.push(Issue { at: None, text });
        }
    }
    for e in &lv.entities {
        let mut fault = |text| out.push(Issue { at: Some((e.x, e.y)), text });
        // The wide things look wrong, or are walked past, over an edge.
        let reach = match e.kind {
            Kind::Grave => 1,
            Kind::Well => 1,
            Kind::Waterfall => 2,
            _ => 0,
        };
        if (e.x - reach..=e.x + reach).any(|x| lv.solid(x, e.y) || !lv.floor(x, e.y + 1)) && reach > 0 {
            fault(format!("{} at {} {} needs {} level tiles to stand on", e.kind.name(), e.x, e.y, reach * 2 + 1));
            continue;
        }
        let (n, x, y) = (e.kind.name(), e.x, e.y);
        let headroom = match e.kind {
            Kind::Well => 4,
            Kind::Waterfall => 7,
            _ => 0,
        };
        if (y - headroom + 1..=y).any(|y| lv.solid(x, y)) {
            fault(format!("{n} at {x} {y} needs {headroom} clear cells, from its foot up"));
        }
        if lv.solid(x, y) {
            fault(format!("{n} at {x} {y} is buried"));
        } else if !matches!(e.kind, Kind::Wisp | Kind::Item) && !lv.floor(x, y + 1) {
            fault(format!("{n} at {x} {y} is floating: nothing to stand on at {x} {}", y + 1));
        }
        if e.kind == Kind::Spawn && (lv.solid(x, y - 1) || lv.get(x, y) == Tile::Thorn) {
            fault(format!("spawn at {x} {y} needs two clear cells"));
        }
    }
    out
}
