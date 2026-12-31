//! The panel on the right: what is selected, then the level itself, what is
//! wrong with it, and a small map to get about by.

use super::{
    canvas,
    editor::{count, ctrl, shift, Chosen, Editor, Leave},
    gui::{fit, heading, label, wrap, Look},
    palette::thumbnail,
    room, BAR, RIGHT, TOP,
};
use art::palette as pal;
use macroquad::prelude::*;
use stage::color;
use world::{Cmd, End, Entity, Kind, Tag, TILE};

const PAD: f32 = 10.0;
const WIDE: f32 = RIGHT - PAD * 2.0;

pub fn show(ed: &mut Editor) {
    let left = screen_width() - RIGHT;
    draw_rectangle(left, TOP, RIGHT, screen_height() - TOP, color(pal::DEEP));
    draw_rectangle(left, TOP, 1.0, screen_height(), color(pal::BARK[2]));
    let x = left + PAD;
    if ed.play.is_some() {
        return playing(x, TOP + 6.0);
    }
    let map_top = small_map(ed, x);
    let mut y = TOP + 5.0;
    let things = ed.things();
    y = match (&ed.chosen, &things[..]) {
        (Chosen::Nothing, _) => y,
        (Chosen::Things(_), [one]) => one_thing(ed, x, y, *one),
        _ => several(ed, x, y, things.len()),
    };
    y = level(ed, x, y);
    problems(ed, x, y, map_top);
}

fn playing(x: f32, y: f32) {
    let mut y = heading("trying it out", x, y);
    let lines = [
        "You start with nothing, as a new player would.",
        "1 to 5 put an item in hand. T gives every power, and takes them back.",
        "X uses what you hold, V what is in the other hand.",
        "P or Esc goes back to editing.",
    ];
    for text in lines {
        for part in wrap(text, 15.0, WIDE) {
            label(&part, x, y + 13.0, 15.0, pal::ROCK[5]);
            y += 17.0;
        }
        y += 6.0;
    }
}

/// Copy, duplicate and delete, for whatever is selected.
fn actions(ed: &mut Editor, x: f32, y: f32) -> f32 {
    let row = [
        ("copy", Look::Ready, "ctrl+C, then ctrl+V to paste. works between rooms too, while Loom is open"),
        ("double", Look::Ready, "ctrl+D  another just beside it"),
        ("delete", Look::Ready, "Delete"),
    ];
    match ed.gui.row(x, y, WIDE, &row) {
        Some(0) => ed.copy(),
        Some(1) => ed.duplicate(),
        Some(_) => ed.delete(),
        None => {}
    }
    y + 34.0
}

fn several(ed: &mut Editor, x: f32, y: f32, things: usize) -> f32 {
    let mut y = heading("selected", x, y);
    let text = match ed.chosen {
        Chosen::Area([_, _, w, h]) => format!("{w} x {h} tiles, {}", count(things)),
        _ => count(things),
    };
    label(&text, x, y + 13.0, 16.0, pal::LIGHT);
    y += 22.0;
    if let Chosen::Area([ax, ay, w, h]) = ed.chosen {
        let name = format!("fill with {}", ed.tile.name());
        if ed.gui.button(Rect::new(x, y, WIDE, 24.0), &name, Look::Ready, "the tile chosen in the palette") {
            ed.once(Cmd::Fill { tile: ed.tile, x: ax, y: ay, w, h });
        }
        y += 28.0;
    }
    actions(ed, x, y)
}

fn one_thing(ed: &mut Editor, x: f32, y: f32, e: Entity) -> f32 {
    let y = heading("selected", x, y);
    thumbnail(ed, e.kind, e.tag, Rect::new(x, y, 44.0, 44.0));
    label(e.kind.name(), x + 54.0, y + 16.0, 19.0, pal::LIGHT);
    label(&format!("at {} {}", e.x, e.y), x + 54.0, y + 34.0, 15.0, pal::ROCK[4]);
    let y = y + 50.0;
    let y = match e.kind {
        Kind::Grave => choices(ed, x, y, e, "whose ghost"),
        Kind::Item => choices(ed, x, y, e, "which item"),
        Kind::Well => well(ed, x, y, e),
        Kind::Waterfall => waterfall(ed, x, y, e),
        k if k.building() && e.letter().is_none() => locked(ed, x, y, e),
        k if k.building() || k == Kind::Doorway => well(ed, x, y, e),
        _ => y,
    };
    actions(ed, x, y)
}

/// A button for everything this thing could be, and where else it is found.
fn choices(ed: &mut Editor, x: f32, y: f32, e: Entity, title: &str) -> f32 {
    let mut y = heading(title, x, y);
    let all = Tag::choices(e.kind);
    let each = (WIDE + 3.0) / all.len() as f32;
    for (i, &tag) in all.iter().enumerate() {
        let r = Rect::new(x + i as f32 * each, y, each - 3.0, 44.0);
        if ed.gui.plate(r, Look::on(e.tag == tag), &format!("{tag}  (T goes to the next)")) {
            ed.once(Cmd::Set { x: e.x, y: e.y, tag: tag.to_string() });
        }
        thumbnail(ed, e.kind, tag, Rect::new(r.x + 2.0, r.y + 2.0, r.w - 4.0, r.h - 4.0));
    }
    y += 50.0;
    let here = ed.lv.entities.iter().filter(|o| o.tag == e.tag).count() - 1;
    let mut places: Vec<String> = ed.near.copies(e.tag).into_iter().map(|(room, n)| format!("{room} ({n})")).collect();
    if here > 0 {
        places.insert(0, format!("this room ({here} more)"));
    }
    let text = match places.is_empty() {
        true => format!("{}: the only one there is", e.tag),
        false => format!("{} also in {}. once one is found, the others become lives", e.tag, places.join(", ")),
    };
    for line in wrap(&text, 14.0, WIDE) {
        label(&line, x, y + 11.0, 14.0, pal::ROCK[4]);
        y += 15.0;
    }
    y + 8.0
}

/// The letter of a well or waterfall, with buttons to change it.
fn letter(ed: &mut Editor, x: f32, y: f32, e: Entity) -> f32 {
    let Some(c) = e.letter() else { return y };
    label(&format!("letter  {c}"), x, y + 17.0, 17.0, pal::LIGHT);
    for (i, (text, step)) in [("<", 25), (">", 1)].into_iter().enumerate() {
        let r = Rect::new(x + WIDE - 60.0 + i as f32 * 32.0, y, 28.0, 24.0);
        if ed.gui.button(r, text, Look::Ready, "another letter. passages go by letter, so check where it leads after") {
            let to = (b'a' + (c as u8 - b'a' + step) % 26) as char;
            ed.once(Cmd::Set { x: e.x, y: e.y, tag: to.to_string() });
        }
    }
    y + 30.0
}

fn well(ed: &mut Editor, x: f32, y: f32, e: Entity) -> f32 {
    let mut y = letter(ed, x, y, e);
    let me = End::new(&ed.near.room, e.letter().unwrap_or('a'));
    let to = ed.near.links.beyond(&me).cloned();
    y = heading("comes out at", x, y);
    let falls = ed.near.beyond(&ed.lv, e.kind);
    if falls.is_empty() {
        label("nowhere it could lead yet", x, y + 13.0, 15.0, pal::ROCK[4]);
        y += 20.0;
    }
    let mut pressed = None;
    for (i, fall) in falls.iter().enumerate() {
        let r = Rect::new(x + (i % 2) as f32 * (WIDE / 2.0 + 2.0), y + (i / 2) as f32 * 27.0, WIDE / 2.0 - 2.0, 24.0);
        let look = Look::on(to.as_ref() == Some(fall));
        if ed.gui.button(r, &fall.to_string(), look, "lead here. once more closes it") {
            pressed = Some(fall.clone());
        }
    }
    y += falls.len().div_ceil(2) as f32 * 27.0 + 2.0;
    if let Some(fall) = pressed {
        ed.message = if ed.changed() {
            "save first (ctrl+S), so that both ends are really there".into()
        } else {
            ed.near.lead(&me, &fall).unwrap_or_else(|e| e)
        };
    }
    go(ed, x, y, to.into_iter().collect())
}

/// A building that is only to be looked at, and a button to change that.
fn locked(ed: &mut Editor, x: f32, y: f32, e: Entity) -> f32 {
    let r = Rect::new(x, y, WIDE, 24.0);
    if ed.gui.button(
        r,
        "let it be entered",
        Look::Ready,
        "gives it a letter, which can lead to a doorway in a room of its own",
    ) {
        if let Some(c) = ('a'..='z').find(|&c| ed.lv.way(c).is_none()) {
            ed.once(Cmd::Set { x: e.x, y: e.y, tag: c.to_string() });
        }
    }
    y + 32.0
}

fn waterfall(ed: &mut Editor, x: f32, y: f32, e: Entity) -> f32 {
    let y = letter(ed, x, y, e);
    let me = End::new(&ed.near.room, e.letter().unwrap_or('a'));
    let from: Vec<End> = ed.near.links.pairs().iter().filter(|p| p[1] == me).map(|p| p[0].clone()).collect();
    let y = heading("wells that lead here", x, y);
    if from.is_empty() {
        label("none yet", x, y + 13.0, 15.0, pal::ROCK[4]);
        return y + 24.0;
    }
    go(ed, x, y, from)
}

/// Opens the room at the other end.
fn go(ed: &mut Editor, x: f32, y: f32, ends: Vec<End>) -> f32 {
    let mut y = y;
    for end in ends.iter().filter(|e| e.room != ed.near.room) {
        if ed.gui.button(Rect::new(x, y, WIDE, 24.0), &format!("open {end} >"), Look::Ready, "edit that room") {
            ed.leave = ed.near.open(&end.room).map(|(path, lv)| Leave::Room(path, Box::new(lv)));
        }
        y += 27.0;
    }
    y + 6.0
}

fn level(ed: &mut Editor, x: f32, y: f32) -> f32 {
    let mut y = heading("level", x, y + 2.0);
    let name = match &ed.typing {
        Some(t) => format!("{t}_"),
        None => ed.lv.name.clone(),
    };
    let look = Look::on(ed.typing.is_some());
    if ed.gui.button(Rect::new(x, y, WIDE, 24.0), &name, look, "N  rename. enter keeps it, esc forgets it") {
        ed.start_typing();
    }
    y = heading("background", x, y + 30.0);
    let each = (WIDE + 4.0) / ed.backgrounds.len() as f32;
    for (i, (biome, view)) in ed.backgrounds.clone().into_iter().enumerate() {
        let r = Rect::new(x + i as f32 * each, y, each - 4.0, 52.0);
        let on = ed.lv.biome == biome;
        if ed.gui.plate(r, Look::on(on), &format!("{}: its sky, earth, plants and light", biome.name())) && !on {
            ed.once(Cmd::Biome(biome));
        }
        let params = DrawTextureParams { dest_size: Some(vec2(r.w - 6.0, 32.0)), ..Default::default() };
        draw_texture_ex(&view, r.x + 3.0, r.y + 3.0, WHITE, params);
        label(biome.name(), r.x + 5.0, r.y + 47.0, 14.0, if on { pal::GOLD[2] } else { pal::ROCK[4] });
    }
    y = heading(&format!("size  {} x {}", ed.lv.w, ed.lv.h), x, y + 57.0);
    for (i, side) in ["left", "top", "right", "bottom"].into_iter().enumerate() {
        let (bx, by) = (x + (i % 2) as f32 * (WIDE / 2.0 + 3.0), y + (i / 2) as f32 * 25.0);
        label(side, bx, by + 15.0, 14.0, pal::ROCK[4]);
        for (k, (text, way)) in [("-", -1), ("+", 1)].into_iter().enumerate() {
            let r = Rect::new(bx + 48.0 + k as f32 * 27.0, by, 24.0, 21.0);
            let tip = format!("{} at the {side}. shift does ten", if way > 0 { "add" } else { "take away" });
            if ed.gui.button(r, text, Look::Ready, &tip) {
                let mut by = [0; 4];
                by[i] = way * if shift() { 10 } else { 1 };
                grow(ed, by);
            }
        }
    }
    y += 53.0;
    let tip = "saves a copy of this room under a new name, and opens it";
    if ed.gui.button(Rect::new(x, y, WIDE, 24.0), "copy this room", Look::Ready, tip) {
        match room::save_new(&ed.lv) {
            Ok((path, lv)) => ed.leave = Some(Leave::Room(path.to_string_lossy().into_owned(), Box::new(lv))),
            Err(e) => ed.message = e,
        }
    }
    y + 30.0
}

/// Adds or takes away at an edge, and keeps the view where it was.
fn grow(ed: &mut Editor, by: [i32; 4]) {
    if ed.once(Cmd::Grow(by)) {
        ed.chosen = Chosen::Nothing;
        ed.cam += vec2((by[0] * TILE) as f32, (by[1] * TILE) as f32);
    }
}

/// Each problem is a button that shows where it is.
fn problems(ed: &mut Editor, x: f32, y: f32, bottom: f32) {
    if ed.issues.is_empty() {
        let (text, tint) = match ed.looking() {
            true => ("looking it over...", pal::ROCK[4]),
            false => ("nothing wrong, all in reach", pal::GRASS[4]),
        };
        label(text, x, y + 15.0, 15.0, tint);
        return;
    }
    let mut y = heading(&format!("problems  ({})", ed.issues.len()), x, y);
    let mut go = None;
    for issue in &ed.issues {
        if y + 26.0 > bottom {
            break;
        }
        let r = Rect::new(x, y, WIDE, 22.0);
        if ed.gui.plate(r, Look::Ready, &issue.text) {
            go = issue.at;
        }
        label(&fit(&issue.text, 14.0, WIDE - 8.0), x + 4.0, y + 15.0, 14.0, pal::CLOAK[5]);
        y += 24.0;
    }
    if let Some((cx, cy)) = go {
        ed.look_at(cx, cy);
        if ed.lv.at(cx, cy).is_some() {
            ed.chosen = Chosen::Things(vec![(cx, cy)]);
        }
    }
}

/// The whole level, small, with the view marked. Says where it begins.
fn small_map(ed: &mut Editor, x: f32) -> f32 {
    let (lw, lh) = (ed.lv.w as f32, ed.lv.h as f32);
    let k = (WIDE / lw).min(110.0 / lh);
    let (w, h) = (lw * k, lh * k);
    let r = Rect::new(x + (WIDE - w) / 2.0, screen_height() - BAR - h + 14.0, w, h);
    let params = DrawTextureParams { dest_size: Some(vec2(w, h)), ..Default::default() };
    draw_rectangle(r.x - 2.0, r.y - 2.0, w + 4.0, h + 4.0, color(pal::BARK[2]));
    draw_texture_ex(&ed.mini, r.x, r.y, WHITE, params);
    let step = k / canvas::T;
    let seen = canvas::size() / ed.scale * step;
    let (vx, vy) = (r.x + ed.cam.x * step, r.y + ed.cam.y * step);
    let (x0, y0) = (vx.clamp(r.x, r.x + w), vy.clamp(r.y, r.y + h));
    let (x1, y1) = ((vx + seen.x).clamp(r.x, r.x + w), (vy + seen.y).clamp(r.y, r.y + h));
    draw_rectangle_lines(x0, y0, x1 - x0, y1 - y0, 3.0, color(pal::GOLD[2]));
    if ed.gui.over(r) && is_mouse_button_down(MouseButton::Left) && ed.drag.is_none() && !ctrl() {
        let (mx, my) = mouse_position();
        ed.look_at(((mx - r.x) / k) as i32, ((my - r.y) / k) as i32);
    }
    r.y - 8.0
}
