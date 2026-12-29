use super::{
    editor::{Editor, Leave, Tool},
    BAR, PANEL,
};
use art::{palette as pal, Id};
use macroquad::prelude::*;
use stage::color;
use world::{Kind, Tile};

const CELL: f32 = 76.0;
/// Buttons shrink so that every one fits, however short the window.
fn high() -> f32 {
    let rows = Tile::ALL.len().div_ceil(2) + Kind::ALL.len().div_ceil(2);
    ((screen_height() - BAR - 184.0) / rows as f32).clamp(30.0, 58.0)
}

pub fn show(ed: &mut Editor) {
    draw_rectangle(0.0, 0.0, PANEL, screen_height(), color(pal::DEEP));
    draw_rectangle(PANEL - 1.0, 0.0, 1.0, screen_height(), color(pal::BARK[2]));
    let mut y = heading("tiles", 8.0);
    let tiles = [Tile::Ground, Tile::Plank, Tile::Thorn, Tile::Water, Tile::Air];
    for (i, t) in tiles.into_iter().enumerate() {
        let r = slot(i, y);
        button(ed, r, Tool::Tile(t), if t == Tile::Air { "erase" } else { t.name() });
        swatch(t, r);
    }
    y = heading("things", y + 3.0 * high() + 4.0);
    for (i, k) in Kind::ALL.into_iter().enumerate() {
        let r = slot(i, y);
        button(ed, r, Tool::Thing(k), k.name());
        thumbnail(ed, k, r);
    }
    let playing = ed.play.is_some();
    let y = screen_height() - BAR - 118.0;
    let country = format!("{} (B)", ed.lv.biome.name());
    let ghost = format!("{} (T)", ed.lv.ghost.map_or("no ghost", |p| p.name()));
    let mut four = [&country, &ghost, "map (M)", "levels"].into_iter().enumerate();
    let place = |i: usize| Rect::new(10.0 + (i % 2) as f32 * 80.0, y + (i / 2) as f32 * 38.0, 76.0, 32.0);
    let hit = four.by_ref().filter(|&(i, text)| action(text, place(i), pal::EARTH[2])).map(|(i, _)| i).last();
    match hit {
        Some(0) if !playing => ed.next_biome(),
        Some(1) if !playing => ed.next_ghost(),
        Some(2) => ed.leave = Some(Leave::Map),
        Some(3) => ed.leave = Some(Leave::List),
        _ => {}
    }
    let (text, tint) = if playing { ("stop (P)", pal::CLOAK[3]) } else { ("play (P)", pal::GRASS[2]) };
    if action(text, Rect::new(10.0, y + 76.0, PANEL - 20.0, 34.0), tint) {
        ed.toggle_play();
    }
}

/// A button that does something. Returns whether it was clicked.
fn action(text: &str, r: Rect, tint: [u8; 4]) -> bool {
    let over = r.contains(mouse_position().into());
    draw_rectangle(r.x, r.y, r.w, r.h, color(tint));
    if over {
        draw_rectangle_lines(r.x, r.y, r.w, r.h, 3.0, color(pal::GOLD[1]));
    }
    let size = if r.w > 100.0 { 20.0 } else { 15.0 };
    centred(text, r.x + r.w / 2.0, r.y + r.h / 2.0 + 5.0, size, color(pal::LIGHT));
    over && is_mouse_button_pressed(MouseButton::Left)
}

fn slot(i: usize, y: f32) -> Rect {
    Rect::new(10.0 + (i % 2) as f32 * (CELL + 4.0), y + (i / 2) as f32 * high(), CELL, high() - 4.0)
}

fn heading(text: &str, y: f32) -> f32 {
    draw_text(text, 12.0, y + 14.0, 18.0, color(pal::GOLD[1]));
    y + 22.0
}

fn centred(text: &str, x: f32, y: f32, size: f32, c: Color) {
    let w = measure_text(text, None, size as u16, 1.0).width;
    draw_text(text, x - w / 2.0, y, size, c);
}

fn button(ed: &mut Editor, r: Rect, tool: Tool, name: &str) {
    let (on, over) = (ed.tool == tool, r.contains(mouse_position().into()));
    draw_rectangle(
        r.x,
        r.y,
        r.w,
        r.h,
        color(if on {
            pal::EARTH[2]
        } else if over {
            pal::EARTH[1]
        } else {
            pal::EARTH[0]
        }),
    );
    if on {
        draw_rectangle_lines(r.x, r.y, r.w, r.h, 3.0, color(pal::GOLD[1]));
    }
    centred(name, r.x + r.w / 2.0, r.y + r.h - 5.0, 15.0, color(if on { pal::LIGHT } else { pal::ROCK[4] }));
    if over && is_mouse_button_pressed(MouseButton::Left) && ed.play.is_none() {
        ed.tool = tool;
    }
}

fn swatch(t: Tile, r: Rect) {
    // Drawn in a box 36 by 28, squeezed when buttons are short.
    let k = ((r.h - 20.0) / 30.0).min(1.0);
    let (x, y) = (r.x + r.w / 2.0 - 18.0, r.y + 5.0);
    let block = |dy: f32, h: f32, c| draw_rectangle(x, y + dy * k, 36.0, h * k, color(c));
    match t {
        Tile::Ground => {
            block(0.0, 28.0, pal::EARTH[3]);
            block(0.0, 9.0, pal::GRASS[3]);
            block(0.0, 4.0, pal::GRASS[5]);
        }
        Tile::Plank => {
            block(8.0, 9.0, pal::BARK[3]);
            block(8.0, 3.0, pal::BARK[5]);
        }
        Tile::Thorn => {
            for i in 0..4 {
                let px = x + i as f32 * 9.0;
                draw_triangle(
                    vec2(px, y + 28.0 * k),
                    vec2(px + 9.0, y + 28.0 * k),
                    vec2(px + 4.0, y + 6.0 * k),
                    color(pal::CLOAK[2]),
                );
            }
        }
        Tile::Water => {
            block(6.0, 22.0, pal::MURK[2]);
            block(6.0, 8.0, pal::MURK[3]);
            block(6.0, 2.0, pal::MURK[5]);
        }
        Tile::Air => {
            draw_line(x + 8.0, y + 4.0 * k, x + 28.0, y + 24.0 * k, 4.0, color(pal::CLOAK[3]));
            draw_line(x + 28.0, y + 4.0 * k, x + 8.0, y + 24.0 * k, 4.0, color(pal::CLOAK[3]));
        }
    }
}

fn thumbnail(ed: &Editor, k: Kind, r: Rect) {
    let tex = ed.screen.texture(Id::of(k).unwrap_or(Id::Hero));
    let frame = Id::of(k).unwrap_or(Id::Hero).frame().map(|(w, h)| (w as f32, h as f32));
    let (w, h) = frame.unwrap_or((tex.width(), tex.height()));
    let fit = ((r.w - 8.0) / w).min((r.h - 20.0) / h).min(1.0);
    let params = DrawTextureParams {
        source: Some(Rect::new(0.0, 0.0, w, h)),
        dest_size: Some(vec2(w * fit, h * fit)),
        ..Default::default()
    };
    draw_texture_ex(tex, r.x + (r.w - w * fit) / 2.0, r.y + 4.0 + (r.h - 20.0 - h * fit) / 2.0, WHITE, params);
}
