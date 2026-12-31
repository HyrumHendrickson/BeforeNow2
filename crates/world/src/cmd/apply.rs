//! What each edit does to a level. An edit that fails changes nothing.

use super::*;

fn sides(w: i32, h: i32) -> Result<(), String> {
    let ok = 1..=Level::MAX_SIDE;
    if ok.contains(&w) && ok.contains(&h) {
        Ok(())
    } else {
        Err(format!("sides must be 1 to {}", Level::MAX_SIDE))
    }
}

impl Cmd {
    pub fn apply(&self, lv: &mut Level) -> Result<(), String> {
        let within = |x: i32, y: i32| match lv.contains(x, y) {
            true => Ok(()),
            false => Err(format!("{x} {y} is outside the level ({} x {})", lv.w, lv.h)),
        };
        let nothing = |x: i32, y: i32| format!("nothing stands at {x} {y}");
        match *self {
            Cmd::Fill { tile, x, y, w, h } => {
                if w < 1 || h < 1 {
                    return Err("width and height must be at least 1".into());
                }
                let (x1, y1) = (x.saturating_add(w).min(lv.w), y.saturating_add(h).min(lv.h));
                if x1 <= 0 || y1 <= 0 || x >= lv.w || y >= lv.h {
                    return within(x, y);
                }
                for ty in y.max(0)..y1 {
                    for tx in x.max(0)..x1 {
                        lv.set(tx, ty, tile);
                    }
                }
            }
            Cmd::Flood { tile, x, y } => {
                within(x, y)?;
                let was = lv.get(x, y);
                let mut next = if was == tile { vec![] } else { vec![(x, y)] };
                while let Some((x, y)) = next.pop() {
                    if lv.contains(x, y) && lv.get(x, y) == was {
                        lv.set(x, y, tile);
                        next.extend([(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)]);
                    }
                }
            }
            Cmd::Place { kind, x, y, tag } => {
                within(x, y)?;
                // One thing in a cell, one use of a letter, and only one of
                // some things in a level.
                let lettered = matches!(tag, Some(Tag::Letter(_)));
                let clash = |e: &Entity| {
                    (e.x, e.y) == (x, y) || (kind.single() && e.kind == kind) || (lettered && Some(e.tag) == tag)
                };
                let mut next = lv.clone();
                next.entities.retain(|e| !clash(e));
                let tag = tag.or_else(|| Tag::usual(kind, &next)).ok_or("all 26 letters are in use")?;
                next.entities.push(Entity { kind, x, y, tag });
                *lv = next;
            }
            Cmd::Set { x, y, ref tag } => {
                let kind = lv.at(x, y).ok_or_else(|| nothing(x, y))?.kind;
                let to = Tag::parse(kind, tag).ok_or_else(|| {
                    let all: Vec<String> = Tag::choices(kind).iter().map(Tag::to_string).collect();
                    match all.is_empty() {
                        true => format!("there is only one sort of {}", kind.name()),
                        false => format!("a {} can be: {}", kind.name(), all.join(", ")),
                    }
                })?;
                // Two ways that want the same letter trade.
                let was = lv.at(x, y).map_or(Tag::None, |e| e.tag);
                for e in &mut lv.entities {
                    if (e.x, e.y) == (x, y) {
                        e.tag = to;
                    } else if e.tag == to && matches!(to, Tag::Letter(_)) {
                        e.tag = was;
                    }
                }
            }
            Cmd::Move { from, to } => {
                within(to.0, to.1)?;
                if lv.at(from.0, from.1).is_none() {
                    return Err(nothing(from.0, from.1));
                }
                if from != to && lv.at(to.0, to.1).is_some() {
                    return Err(format!("something already stands at {} {}", to.0, to.1));
                }
                lv.entities.iter_mut().filter(|e| (e.x, e.y) == from).for_each(|e| (e.x, e.y) = to);
            }
            Cmd::Remove { x, y } => {
                lv.at(x, y).ok_or_else(|| nothing(x, y))?;
                lv.entities.retain(|e| (e.x, e.y) != (x, y));
            }
            Cmd::Clear { area: [x, y, w, h] } => {
                Cmd::Fill { tile: Tile::Air, x, y, w, h }.apply(lv)?;
                lv.entities.retain(|e| !(x..x + w).contains(&e.x) || !(y..y + h).contains(&e.y));
            }
            Cmd::Copy { area, to } => {
                if area[2] < 1 || area[3] < 1 || area[2] > Level::MAX_SIDE || area[3] > Level::MAX_SIDE {
                    return sides(area[2], area[3]);
                }
                let clip = Clip::area(lv, area);
                // One by one, so that each letter used is seen by the next.
                let tiles = Clip { things: vec![], ..clip.clone() };
                tiles.put(lv, to.0, to.1).iter().try_for_each(|c| c.apply(lv))?;
                for e in clip.things {
                    let one = Clip { tiles: None, things: vec![e], ..tiles.clone() };
                    one.put(lv, to.0, to.1).iter().try_for_each(|c| c.apply(lv))?;
                }
            }
            Cmd::Name(ref n) => lv.name = n.clone(),
            Cmd::Biome(b) => lv.biome = b,
            Cmd::Resize { w, h } => {
                sides(w, h)?;
                lv.resize(w, h);
            }
            Cmd::Grow(by) => {
                let wide = |a: i32, b: i32, c: i32| a.saturating_add(b).saturating_add(c);
                sides(wide(lv.w, by[0], by[2]), wide(lv.h, by[1], by[3]))?;
                lv.grow(by);
            }
        }
        Ok(())
    }
}
