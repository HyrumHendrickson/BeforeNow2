//! What the pointer does on the canvas, for each tool.

use super::{
    canvas::{cell, hit, over_canvas, under},
    editor::{ctrl, shift, Chosen, Drag, Editor, Tool},
};
use macroquad::prelude::*;
use world::{Cmd, Tag, Tile};

pub fn listen(ed: &mut Editor) {
    if ed.play.is_some() || ed.help {
        return;
    }
    look_round(ed);
    let here = cell(ed);
    let panning = is_mouse_button_down(MouseButton::Middle) || is_key_down(KeyCode::Space);
    if over_canvas() && !panning && ed.drag.is_none() {
        for (button, erase) in [(MouseButton::Left, false), (MouseButton::Right, true)] {
            if is_mouse_button_pressed(button) {
                press(ed, here, erase);
            }
        }
    }
    if ed.drag.is_none() {
        return;
    }
    if is_mouse_button_down(MouseButton::Left) || is_mouse_button_down(MouseButton::Right) {
        if let Some(Drag::Paint { last, erase }) = ed.drag.clone() {
            line(last, here).for_each(|c| paint(ed, c, erase));
            ed.drag = Some(Drag::Paint { last: here, erase });
        }
    } else if let Some(drag) = ed.drag.take() {
        release(ed, drag, here);
    }
}

/// Zooming round the pointer, and dragging the view.
fn look_round(ed: &mut Editor) {
    let wheel = mouse_wheel().1;
    if over_canvas() && wheel != 0.0 {
        zoom(ed, wheel > 0.0, mouse_position());
    }
    if over_canvas() && (is_mouse_button_down(MouseButton::Middle) || is_key_down(KeyCode::Space)) {
        ed.cam += mouse_delta_position() * vec2(screen_width(), screen_height()) / 2.0 / ed.scale;
    }
}

/// Whole steps while large, so that pixels stay square; halves while small.
pub fn zoom(ed: &mut Editor, closer: bool, around: (f32, f32)) {
    let at = under(ed, around);
    ed.scale = match (closer, ed.scale) {
        (true, s) if s < 1.0 => (s * 2.0).min(1.0),
        (true, s) => (s.floor() + 1.0).min(6.0),
        (false, s) if s > 1.0 => (s.ceil() - 1.0).max(1.0),
        (false, s) => (s / 2.0).max(0.25),
    };
    ed.cam += at - under(ed, around);
}

fn press(ed: &mut Editor, here: (i32, i32), erase: bool) {
    if is_key_down(KeyCode::LeftAlt) || is_key_down(KeyCode::RightAlt) || ed.tool == Tool::Pick {
        return pick(ed, here);
    }
    match ed.tool {
        Tool::Select => choose(ed, here),
        Tool::Brush | Tool::Thing => {
            ed.mark();
            paint(ed, here, erase);
            ed.drag = Some(Drag::Paint { last: here, erase });
        }
        Tool::Box => ed.drag = Some(Drag::Box { from: here, erase }),
        Tool::Flood => {
            let tile = if erase { Tile::Air } else { ed.tile };
            ed.once(Cmd::Flood { tile, x: here.0, y: here.1 });
        }
        Tool::Pick => {}
    }
}

/// Clicking takes hold of a thing, or of the area already chosen, or else
/// starts a new rectangle. Shift adds and takes away.
fn choose(ed: &mut Editor, here: (i32, i32)) {
    if let Some(e) = hit(ed) {
        let at = (e.x, e.y);
        let mut cells = if let Chosen::Things(c) = &ed.chosen { c.clone() } else { vec![] };
        if shift() && cells.contains(&at) {
            cells.retain(|&c| c != at);
            ed.chosen = Chosen::Things(cells);
            return ed.settle();
        }
        if shift() {
            cells.push(at);
        } else if !cells.contains(&at) {
            cells = vec![at];
        }
        ed.chosen = Chosen::Things(cells);
    } else {
        let inside = matches!(ed.chosen, Chosen::Area([x, y, w, h])
            if (x..x + w).contains(&here.0) && (y..y + h).contains(&here.1));
        if !inside {
            ed.chosen = Chosen::Nothing;
            ed.drag = Some(Drag::Band { from: here });
            return;
        }
    }
    ed.drag = ed.lift().map(|(clip, _)| Drag::Carry { from: here, clip });
}

/// Goes on with whatever lies under the pointer.
fn pick(ed: &mut Editor, here: (i32, i32)) {
    if let Some(e) = hit(ed) {
        // A copied letter would only be taken from its owner.
        let tag = if e.letter().is_some() { Tag::None } else { e.tag };
        (ed.thing, ed.tool) = ((e.kind, tag), Tool::Thing);
    } else if ed.lv.contains(here.0, here.1) {
        ed.tool = Tool::Brush;
        ed.tile = ed.lv.get(here.0, here.1);
    }
}

fn paint(ed: &mut Editor, (x, y): (i32, i32), erase: bool) {
    if ed.tool == Tool::Thing {
        let (kind, tag) = ed.thing;
        if !ed.lv.contains(x, y) {
        } else if erase {
            if ed.lv.at(x, y).is_some() {
                ed.apply(Cmd::Remove { x, y });
            }
        } else if ed.lv.at(x, y).is_none_or(|e| e.kind != kind || (tag != Tag::None && e.tag != tag)) {
            ed.apply(Cmd::Place { kind, x, y, tag: Some(tag).filter(|&t| t != Tag::None) });
        }
        return;
    }
    let (n, tile) = (ed.brush, if erase { Tile::Air } else { ed.tile });
    let (x, y) = (x - (n - 1) / 2, y - (n - 1) / 2);
    let (x0, y0, x1, y1) = (x.max(0), y.max(0), (x + n).min(ed.lv.w), (y + n).min(ed.lv.h));
    if x1 > x0 && y1 > y0 {
        ed.apply(Cmd::Fill { tile, x: x0, y: y0, w: x1 - x0, h: y1 - y0 });
    }
}

fn release(ed: &mut Editor, drag: Drag, here: (i32, i32)) {
    match drag {
        Drag::Paint { .. } => {}
        Drag::Box { from, erase } => {
            let [x, y, w, h] = span(from, here);
            ed.once(Cmd::Fill { tile: if erase { Tile::Air } else { ed.tile }, x, y, w, h });
        }
        Drag::Band { from } if from == here => {}
        Drag::Band { from } => {
            let [x, y, w, h] = span(from, here);
            let (x0, y0, x1, y1) = (x.max(0), y.max(0), (x + w).min(ed.lv.w), (y + h).min(ed.lv.h));
            if x1 > x0 && y1 > y0 {
                ed.chosen = Chosen::Area([x0, y0, x1 - x0, y1 - y0]);
            }
            if shift() {
                // Only what stands there, and not the ground.
                ed.chosen = Chosen::Things(ed.things().iter().map(|e| (e.x, e.y)).collect());
                ed.settle();
            }
        }
        Drag::Carry { from, clip } => {
            let (dx, dy) = (here.0 - from.0, here.1 - from.1);
            if (dx, dy) == (0, 0) {
                return;
            }
            if !ctrl() {
                return ed.move_by(dx, dy);
            }
            if let Some((_, (x, y))) = ed.lift() {
                ed.mark();
                ed.put(&clip, (x + dx, y + dy));
            }
        }
    }
}

pub fn span(a: (i32, i32), b: (i32, i32)) -> [i32; 4] {
    [a.0.min(b.0), a.1.min(b.1), (a.0 - b.0).abs() + 1, (a.1 - b.1).abs() + 1]
}

/// Every cell between two, so quick strokes leave no gaps.
fn line(a: (i32, i32), b: (i32, i32)) -> impl Iterator<Item = (i32, i32)> {
    let n = (b.0 - a.0).abs().max((b.1 - a.1).abs());
    let at = move |p: i32, q: i32, i: i32| p + ((q - p) as f32 * i as f32 / n as f32).round() as i32;
    (1..=n).map(move |i| (at(a.0, b.0, i), at(a.1, b.1, i)))
}
