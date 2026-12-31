//! What is drawn over the level while it is edited: the grid, names, what is
//! chosen, and what the next click would do.

use super::{
    canvas::{at, bounds, cell, over_canvas, picture_of, portrait, size, under, T},
    editor::{frame, shift, Chosen, Drag, Editor, Tool},
    gui::{label, wide},
    mouse::span,
    LEFT, TOP,
};
use art::palette as pal;
use macroquad::prelude::*;
use stage::color;
use world::{Entity, Kind, Tile};

pub fn draw(ed: &Editor) {
    if ed.grid && ed.scale >= 1.0 {
        grid(ed);
    }
    beyond(ed);
    ledges(ed);
    signs(ed);
    chosen(ed);
    next(ed);
}

fn cells(ed: &Editor, [x, y, w, h]: [i32; 4]) -> Rect {
    let (p, q) = (at(ed, x, y), at(ed, x + w, y + h));
    Rect::new(p.x, p.y, q.x - p.x, q.y - p.y)
}

fn outline(ed: &Editor, e: &Entity) -> Rect {
    let b = bounds(ed, e);
    let p = (vec2(b.x, b.y) - ed.cam.floor()) * ed.scale + vec2(LEFT, TOP);
    Rect::new(p.x, p.y, b.w * ed.scale, b.h * ed.scale)
}

fn grid(ed: &Editor) {
    let (room, size) = (size(), T * ed.scale);
    let (o, end) = (at(ed, 0, 0), at(ed, ed.lv.w, ed.lv.h));
    let faint = |n: i32| if n % 10 == 0 { 0.32 } else { 0.10 };
    let (x0, x1) = (((LEFT - o.x) / size).max(0.0) as i32, ((LEFT + room.x - o.x) / size) as i32);
    for x in x0..=x1.min(ed.lv.w) {
        let px = at(ed, x, 0).x;
        draw_line(px, o.y.max(TOP), px, end.y.min(TOP + room.y), 1.0, Color::new(1.0, 1.0, 1.0, faint(x)));
    }
    let (y0, y1) = (((TOP - o.y) / size).max(0.0) as i32, ((TOP + room.y - o.y) / size) as i32);
    for y in y0..=y1.min(ed.lv.h) {
        let py = at(ed, 0, y).y;
        draw_line(o.x.max(LEFT), py, end.x.min(LEFT + room.x), py, 1.0, Color::new(1.0, 1.0, 1.0, faint(y)));
    }
}

/// Beyond the level there is nothing, whatever the backdrop suggests.
fn beyond(ed: &Editor) {
    let (room, shade) = (size(), Color::new(0.10, 0.09, 0.16, 0.8));
    let (o, end) = (at(ed, 0, 0), at(ed, ed.lv.w, ed.lv.h));
    let (x0, y0) = (o.x.clamp(LEFT, LEFT + room.x), o.y.clamp(TOP, TOP + room.y));
    let (x1, y1) = (end.x.clamp(LEFT, LEFT + room.x), end.y.clamp(TOP, TOP + room.y));
    draw_rectangle(LEFT, TOP, x0 - LEFT, room.y, shade);
    draw_rectangle(x1, TOP, LEFT + room.x - x1, room.y, shade);
    draw_rectangle(x0, TOP, x1 - x0, y0 - TOP, shade);
    draw_rectangle(x0, y1, x1 - x0, TOP + room.y - y1, shade);
    draw_rectangle_lines(o.x, o.y, end.x - o.x, end.y - o.y, 4.0, Color::new(1.0, 0.85, 0.5, 0.8));
}

/// Footholds nobody can get to, and those that ask for a power.
fn ledges(ed: &Editor) {
    let mark = |&(x, y, w): &(i32, i32, i32), c: Color| {
        let r = cells(ed, [x, y, w, 1]);
        draw_rectangle(r.x, r.y, r.w, r.h, c);
    };
    if ed.reach {
        ed.gated.iter().for_each(|l| mark(l, Color::new(0.98, 0.78, 0.25, 0.38)));
    }
    ed.missed.iter().for_each(|l| mark(l, Color::new(0.95, 0.15, 0.25, 0.40)));
}

/// Letters over wells and waterfalls, and whose grave each grave is.
fn signs(ed: &Editor) {
    for e in &ed.lv.entities {
        let r = outline(ed, e);
        let mid = r.x + r.w / 2.0;
        if let Some(c) = e.letter() {
            let y = r.y - 16.0;
            draw_circle(mid, y, 13.0, color(pal::INK));
            draw_circle(mid, y, 11.0, color(if e.kind == Kind::Well { pal::GRASS[1] } else { pal::FALLS[0] }));
            label(&c.to_string(), mid - 5.0, y + 6.0, 24.0, pal::GOLD[2]);
        }
        if let Some(p) = e.ghost() {
            let (id, src) = portrait(p);
            let side = 25.0 * ed.scale.max(1.0);
            let params =
                DrawTextureParams { source: Some(src), dest_size: Some(vec2(side, side)), ..Default::default() };
            draw_texture_ex(
                ed.screen.texture(id),
                mid - side / 2.0,
                r.y - side,
                Color::new(1.0, 1.0, 1.0, 0.9),
                params,
            );
            let w = wide(p.name(), 16.0);
            draw_rectangle(mid - w / 2.0 - 4.0, r.y - 8.0, w + 8.0, 15.0, color(pal::INK));
            label(p.name(), mid - w / 2.0, r.y + 4.0, 16.0, pal::WISP[2]);
        }
    }
}

fn chosen(ed: &Editor) {
    match &ed.chosen {
        Chosen::Nothing => {}
        Chosen::Area(area) => {
            let r = cells(ed, *area);
            draw_rectangle(r.x, r.y, r.w, r.h, Color::new(1.0, 0.88, 0.5, 0.10));
            frame(r, pal::GOLD[2]);
        }
        Chosen::Things(_) => ed.things().iter().for_each(|e| frame(outline(ed, e), pal::GOLD[2])),
    }
}

/// A thing's picture, faintly, where it would come to stand.
fn ghostly(ed: &Editor, e: &Entity) {
    let ((id, src), r) = (picture_of(ed, e.kind, e.tag), outline(ed, e));
    let params = DrawTextureParams { source: Some(src), dest_size: Some(vec2(r.w, r.h)), ..Default::default() };
    draw_texture_ex(ed.screen.texture(id), r.x, r.y, Color::new(1.0, 1.0, 1.0, 0.6), params);
}

fn next(ed: &Editor) {
    let here = cell(ed);
    match &ed.drag {
        Some(Drag::Box { from, erase }) => {
            let empty = *erase || ed.tile == Tile::Air;
            return sized(ed, span(*from, here), if empty { pal::CLOAK[4] } else { pal::LIGHT });
        }
        Some(Drag::Band { from }) => return sized(ed, span(*from, here), pal::GOLD[2]),
        Some(Drag::Carry { from, clip }) if *from != here => {
            let Some((_, (x, y))) = ed.lift() else { return };
            let (x, y) = (x + here.0 - from.0, y + here.1 - from.1);
            for e in &clip.things {
                ghostly(ed, &Entity { x: e.x + x, y: e.y + y, ..*e });
            }
            return frame(cells(ed, [x, y, clip.w, clip.h]), pal::WISP[2]);
        }
        Some(Drag::Carry { .. }) => return,
        _ => {}
    }
    if !over_canvas() || ed.help {
        return;
    }
    match ed.tool {
        Tool::Select => {
            let p = under(ed, mouse_position());
            if let Some(e) = super::canvas::hit(ed).filter(|e| bounds(ed, e).contains(p) || (e.x, e.y) == here) {
                let r = outline(ed, &e);
                draw_rectangle_lines(r.x, r.y, r.w, r.h, 2.0, color(art::color::fade(pal::LIGHT, 150)));
            }
        }
        Tool::Thing => {
            let (kind, tag) = ed.thing;
            ghostly(ed, &Entity { kind, x: here.0, y: here.1, tag });
            frame(cells(ed, [here.0, here.1, 1, 1]), pal::LIGHT);
        }
        Tool::Brush => {
            let (n, back) = (ed.brush, (ed.brush - 1) / 2);
            frame(cells(ed, [here.0 - back, here.1 - back, n, n]), pal::LIGHT);
        }
        _ => frame(cells(ed, [here.0, here.1, 1, 1]), if shift() { pal::GOLD[2] } else { pal::LIGHT }),
    }
}

/// A rectangle being drawn, with its size beside it.
fn sized(ed: &Editor, area: [i32; 4], c: [u8; 4]) {
    let r = cells(ed, area);
    frame(r, c);
    let text = format!("{} x {}", area[2], area[3]);
    let (x, y) = (r.x + r.w + 6.0, r.y + r.h);
    draw_rectangle(x, y - 16.0, wide(&text, 17.0) + 8.0, 20.0, color(pal::INK));
    label(&text, x + 4.0, y - 1.0, 17.0, pal::LIGHT);
}

/// The hearts left, while a level is tried out.
pub fn hearts(ed: &Editor, left: i32, all: i32, whole: usize) {
    let side = art::ICON as f32;
    for i in 0..all {
        let cell = whole + usize::from(i >= left);
        let params = DrawTextureParams {
            source: Some(Rect::new(cell as f32 * side, 0.0, side, side)),
            dest_size: Some(vec2(side, side) * 1.5),
            ..Default::default()
        };
        draw_texture_ex(ed.screen.texture(art::Id::Icons), LEFT + 8.0 + i as f32 * 32.0, TOP + 6.0, WHITE, params);
    }
}
