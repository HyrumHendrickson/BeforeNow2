use super::{
    editor::{Editor, Tool},
    BAR, PANEL,
};
use art::{
    palette as pal,
    scene::{compose, Cast, View},
};
use macroquad::prelude::*;
use sim::Wisp;
use stage::{color, keys};
use world::{Cmd, Kind, Tile, TILE};

const T: f32 = TILE as f32;

fn over_canvas() -> bool {
    let (x, y) = mouse_position();
    x > PANEL && y < screen_height() - BAR
}

/// The game pixel under a screen position.
fn under(ed: &Editor, (x, y): (f32, f32)) -> Vec2 {
    ed.cam.floor() + vec2(x - PANEL, y) / ed.scale
}

pub fn cell(ed: &Editor) -> (i32, i32) {
    let p = under(ed, mouse_position()) / T;
    (p.x.floor() as i32, p.y.floor() as i32)
}

pub fn mouse(ed: &mut Editor) {
    if ed.play.is_some() {
        return;
    }
    let wheel = mouse_wheel().1;
    if over_canvas() && wheel != 0.0 {
        // Zoom around the pointer.
        let at = under(ed, mouse_position());
        ed.scale = (ed.scale + wheel.signum()).clamp(1.0, 5.0);
        ed.cam += at - under(ed, mouse_position());
    }
    if is_mouse_button_down(MouseButton::Middle) || is_key_down(KeyCode::Space) {
        let slide = mouse_delta_position() * vec2(screen_width(), screen_height()) / 2.0;
        ed.cam += slide / ed.scale;
        return;
    }
    let here = cell(ed);
    let erase = is_mouse_button_down(MouseButton::Right);
    if over_canvas() && (is_mouse_button_pressed(MouseButton::Left) || is_mouse_button_pressed(MouseButton::Right)) {
        ed.mark();
        ed.drag = Some((here, here));
        if !boxing(ed) {
            touch(ed, here, erase);
        }
    }
    let Some((start, last)) = ed.drag else { return };
    if is_mouse_button_down(MouseButton::Left) || erase {
        if !boxing(ed) && here != last {
            line(last, here).for_each(|c| touch(ed, c, erase));
        }
        ed.drag = Some((start, here));
        return;
    }
    if boxing(ed) {
        let [x, y, w, h] = span(start, here);
        let tile = match ed.tool {
            Tool::Tile(t) if !is_mouse_button_released(MouseButton::Right) => t,
            _ => Tile::Air,
        };
        ed.apply(Cmd::Fill { tile, x, y, w, h });
    }
    ed.drag = None;
}

/// Shift drags a box of tiles. Things are only ever placed one at a time.
fn boxing(ed: &Editor) -> bool {
    let shift = is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift);
    shift && matches!(ed.tool, Tool::Tile(_))
}

fn span(a: (i32, i32), b: (i32, i32)) -> [i32; 4] {
    [a.0.min(b.0), a.1.min(b.1), (a.0 - b.0).abs() + 1, (a.1 - b.1).abs() + 1]
}

/// Every cell between two, so quick strokes leave no gaps.
fn line(a: (i32, i32), b: (i32, i32)) -> impl Iterator<Item = (i32, i32)> {
    let n = (b.0 - a.0).abs().max((b.1 - a.1).abs()).max(1);
    let at = move |p: i32, q: i32, i: i32| p + ((q - p) as f32 * i as f32 / n as f32).round() as i32;
    (1..=n).map(move |i| (at(a.0, b.0, i), at(a.1, b.1, i)))
}

/// Uses the current tool on one cell. Erasing takes things before tiles.
fn touch(ed: &mut Editor, (x, y): (i32, i32), erase: bool) {
    if !ed.lv.contains(x, y) {
        return;
    }
    match ed.tool {
        Tool::Thing(kind) if !erase => ed.apply(Cmd::Place { kind, x, y, letter: None }),
        Tool::Tile(tile) if !erase && tile != Tile::Air => ed.apply(Cmd::Fill { tile, x, y, w: 1, h: 1 }),
        _ if ed.lv.entities.iter().any(|e| (e.x, e.y) == (x, y)) => ed.apply(Cmd::Remove { x, y }),
        _ => ed.apply(Cmd::Fill { tile: Tile::Air, x, y, w: 1, h: 1 }),
    }
}

pub fn draw(ed: &mut Editor) {
    let (sw, sh) = (screen_width() - PANEL, screen_height() - BAR);
    let (w, h) = ((sw / ed.scale).ceil().max(1.0) as i32, (sh / ed.scale).ceil().max(1.0) as i32);
    let (mut hero, mut time) = (None, get_time() as f32);
    let (mut wisps, mut journey) = (Wisp::all(&ed.lv), None);
    let doors: Vec<char> = ed.lv.doors().map(|d| d.0).collect();
    if let Some(play) = &mut ed.play {
        play.update(&ed.lv, keys(), get_frame_time());
        let (x, y) = play.corner(&ed.lv, w, h);
        ed.cam = vec2(x as f32, y as f32);
        time = play.journey.hero.clock;
        wisps.clone_from(&play.journey.wisps);
        journey = Some(play.journey.clone());
        hero = Some(play.shown());
    } else if let Some((x, y)) = ed.lv.spawn() {
        hero = Some(sim::Hero::at_cell(x, y));
    }
    ed.screen.sync(&ed.terrain);
    let view = View {
        x: ed.cam.x.floor() as i32,
        y: ed.cam.y.floor() as i32,
        w,
        h,
        time,
        calm: false,
        bright: ed.play.is_none(),
    };
    let cast = Cast { hero: hero.as_ref(), wisps: &wisps, journey: journey.as_ref(), open: &doors };
    let frame = compose(&ed.art, &ed.terrain, &ed.lv, view, cast);
    ed.screen.show(&frame, w, h, PANEL, 0.0, ed.scale);
    if ed.play.is_none() {
        overlay(ed, sw, sh);
    }
}

fn overlay(ed: &Editor, sw: f32, sh: f32) {
    let size = T * ed.scale;
    let at = |x: i32, y: i32| (vec2(x as f32, y as f32) * T - ed.cam.floor()) * ed.scale + vec2(PANEL, 0.0);
    let (o, end) = (at(0, 0), at(ed.lv.w, ed.lv.h));
    if ed.grid {
        for x in 0..=ed.lv.w {
            let (px, a) = (at(x, 0).x, if x % 10 == 0 { 0.32 } else { 0.10 });
            if (PANEL..PANEL + sw).contains(&px) {
                draw_line(px, o.y.max(0.0), px, end.y.min(sh), 1.0, Color::new(1.0, 1.0, 1.0, a));
            }
        }
        for y in 0..=ed.lv.h {
            let (py, a) = (at(0, y).y, if y % 10 == 0 { 0.32 } else { 0.10 });
            draw_line(o.x.max(PANEL), py, end.x, py, 1.0, Color::new(1.0, 1.0, 1.0, a));
        }
    }
    // Beyond the level there is nothing, whatever the backdrop suggests.
    let shade = Color::new(0.10, 0.09, 0.16, 0.8);
    let (x0, y0) = (o.x.clamp(PANEL, PANEL + sw), o.y.clamp(0.0, sh));
    let (x1, y1) = (end.x.clamp(PANEL, PANEL + sw), end.y.clamp(0.0, sh));
    draw_rectangle(PANEL, 0.0, x0 - PANEL, sh, shade);
    draw_rectangle(x1, 0.0, PANEL + sw - x1, sh, shade);
    draw_rectangle(x0, 0.0, x1 - x0, y0, shade);
    draw_rectangle(x0, y1, x1 - x0, sh - y1, shade);
    draw_rectangle_lines(o.x, o.y, end.x - o.x, end.y - o.y, 4.0, Color::new(1.0, 0.85, 0.5, 0.8));
    // Footholds nobody can get to.
    for &(x, y, w) in &ed.missed {
        let p = at(x, y);
        draw_rectangle(p.x, p.y, w as f32 * size, size, Color::new(0.95, 0.15, 0.25, 0.35));
    }
    for (c, x, y) in ed.lv.doors() {
        let p = at(x, y - 6);
        draw_circle(p.x + size / 2.0, p.y + size / 2.0, 13.0, color(pal::INK));
        draw_text(c.to_string(), p.x + size / 2.0 - 5.0, p.y + size / 2.0 + 6.0, 24.0, color(pal::GOLD[2]));
    }
    if ed.lv.spawn().is_none() && ed.tool != Tool::Thing(Kind::Spawn) {
        draw_text("this level has no spawn yet", PANEL + 16.0, 28.0, 22.0, RED);
    }
    if over_canvas() {
        let here = cell(ed);
        let start = ed.drag.filter(|_| boxing(ed)).map_or(here, |d| d.0);
        let [x, y, w, h] = span(start, here);
        let p = at(x, y);
        draw_rectangle_lines(p.x, p.y, w as f32 * size, h as f32 * size, 3.0, Color::new(1.0, 0.95, 0.7, 0.95));
    }
}
