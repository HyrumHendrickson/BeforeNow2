//! The live view of the level, and what lies under the pointer in it.

use super::{editor::Editor, overlay, BAR, LEFT, RIGHT, TOP};
use art::{
    scene::{compose, Cast, View},
    Id, GHOST_H, HEART, ICON, MIDDLE,
};
use macroquad::prelude::*;
use sim::{Event, Find, Wisp};
use stage::keys;
use world::{Entity, Kind, Tag, TILE};

pub const T: f32 = TILE as f32;

/// The room there is for the canvas, in screen pixels.
pub fn size() -> Vec2 {
    vec2(screen_width() - LEFT - RIGHT, screen_height() - TOP - BAR).max(vec2(64.0, 64.0))
}

pub fn over_canvas() -> bool {
    let (p, s) = (Vec2::from(mouse_position()), size());
    Rect::new(LEFT, TOP, s.x, s.y).contains(p)
}

/// The game pixel under a screen position.
pub fn under(ed: &Editor, (x, y): (f32, f32)) -> Vec2 {
    ed.cam.floor() + vec2(x - LEFT, y - TOP) / ed.scale
}

/// Where the corner of a cell is on the screen.
pub fn at(ed: &Editor, x: i32, y: i32) -> Vec2 {
    (vec2(x as f32, y as f32) * T - ed.cam.floor()) * ed.scale + vec2(LEFT, TOP)
}

pub fn cell(ed: &Editor) -> (i32, i32) {
    let p = under(ed, mouse_position()) / T;
    (p.x.floor() as i32, p.y.floor() as i32)
}

/// The cell under the pointer, or the middle of the view if it is elsewhere.
pub fn pointed(ed: &Editor) -> (i32, i32) {
    if over_canvas() {
        return cell(ed);
    }
    let p = (ed.cam + size() / ed.scale / 2.0) / T;
    (p.x as i32, p.y as i32)
}

/// The picture of a thing: which sheet, and which part of it.
pub fn picture_of(ed: &Editor, kind: Kind, tag: Tag) -> (Id, Rect) {
    let id = Id::of(kind).unwrap_or(Id::Hero);
    let img = ed.art.get(id);
    let (w, h) = id.frame().unwrap_or((img.w, img.h));
    let column = match (kind, tag) {
        (_, Tag::Item(i)) => i as i32,
        (Kind::Grave | Kind::Well | Kind::Waterfall, _) => ed.lv.biome as i32,
        _ => 0,
    };
    (id, Rect::new((column * w) as f32, 0.0, w as f32, h as f32))
}

/// The hood of the ghost in a grave, to know it by.
pub fn portrait(p: world::Power) -> (Id, Rect) {
    let (mid, row) = (MIDDLE[p as usize] as f32, p as i32 * GHOST_H);
    (Id::Ghost, Rect::new(mid - 22.0, row as f32 + 10.0, 50.0, 50.0))
}

/// The part of the level a thing's picture covers, in game pixels.
pub fn bounds(ed: &Editor, e: &Entity) -> Rect {
    let (_, src) = picture_of(ed, e.kind, e.tag);
    let (cx, foot) = (e.x as f32 * T + T / 2.0, (e.y + 1) as f32 * T);
    match e.kind {
        Kind::Item | Kind::Wisp => {
            let side = ICON as f32;
            Rect::new(cx - side / 2.0, foot - 14.0 - side / 2.0, side, side)
        }
        _ => Rect::new(cx - src.w / 2.0, foot - src.h + 2.0, src.w, src.h),
    }
}

/// The thing under the pointer. Of several, the smallest is meant.
pub fn hit(ed: &Editor) -> Option<Entity> {
    let p = under(ed, mouse_position());
    let area = |e: &Entity| bounds(ed, e).w * bounds(ed, e).h;
    let (x, y) = cell(ed);
    // Whatever stands in the very cell comes first.
    let here = ed.lv.at(x, y).copied();
    here.or_else(|| {
        let under = ed.lv.entities.iter().filter(|e| bounds(ed, e).contains(p));
        under.min_by(|a, b| area(a).total_cmp(&area(b))).copied()
    })
}

pub fn draw(ed: &mut Editor) {
    let room = size();
    // Far out, the scene is painted small and only then shrunk further.
    let (w, h) = ((room.x / ed.scale).ceil() as i32, (room.y / ed.scale).ceil() as i32);
    let (mut hero, mut time) = (None, get_time() as f32);
    let (mut wisps, mut journey) = (Wisp::all(&ed.lv), None);
    let ways: Vec<char> = ed.lv.ways().map(|w| w.0).collect();
    if let Some(play) = &mut ed.play {
        for event in play.update(&ed.lv, keys(), get_frame_time()) {
            if let Some(text) = told(event) {
                ed.message = text;
            }
        }
        let (x, y) = play.corner(&ed.lv, w, h);
        ed.cam = vec2(x as f32, y as f32);
        time = play.journey.hero.clock;
        wisps.clone_from(&play.journey.wisps);
        journey = Some(play.journey.clone());
        hero = Some(play.shown());
        // There is nobody here to talk to a ghost, so it gives what it has.
        if play.journey.ghost.is_some_and(|g| g.time > sim::tune::RISE + 0.6) {
            play.journey.absorb();
        }
    } else if let Some((x, y)) = ed.lv.spawn() {
        hero = Some(sim::Hero::at_cell(x, y));
    }
    ed.screen.sync(&ed.terrain);
    let bright = ed.play.is_none() && !ed.dark;
    let view = View { x: ed.cam.x.floor() as i32, y: ed.cam.y.floor() as i32, w, h, time, calm: false, bright };
    let cast = Cast { hero: hero.as_ref(), wisps: &wisps, journey: journey.as_ref(), open: &ways };
    let frame = compose(&ed.art, &ed.terrain, &ed.lv, view, cast);
    ed.screen.show(&frame, w, h, LEFT, TOP, ed.scale);
    if let Some(play) = &ed.play {
        overlay::hearts(ed, play.journey.hearts, play.journey.life, HEART);
    } else {
        overlay::draw(ed);
    }
}

/// What to say of an event while trying a level out.
fn told(event: Event) -> Option<String> {
    Some(match event {
        Event::Found(Find::Item(i)) => format!("found the {}", i.name()),
        Event::Found(Find::Life) => "one more heart".into(),
        Event::GhostRises => "a ghost rises".into(),
        Event::GhostTaken(p) => format!("the ghost gave: {}", p.name()),
        Event::Well(c) => format!("well {c}: in the game this leads on"),
        Event::FireLit => "the fire is lit".into(),
        Event::Hurt | Event::Struck => "hurt".into(),
        Event::Seized => "caught".into(),
        Event::Smothered => "dragged under".into(),
        Event::Roused(_) => "something great wakes".into(),
        Event::Learned(s) => format!("learned: {}", s.name()),
        Event::Unable(s) => format!("cannot say {} now", s.name()),
        Event::Unlocked => "unlocked".into(),
        Event::Door(c) => format!("door {c}: in the game this leads on"),
        Event::Fall => "the last heart is gone".into(),
        _ => return None,
    })
}
