use super::{canvas, editor::Editor, BAR, PANEL};
use art::palette as pal;
use macroquad::prelude::*;
use stage::color;

/// Where the pointer is, the last edit as a command, and the first problem.
pub fn show(ed: &Editor) {
    let (w, y) = (screen_width(), screen_height() - BAR);
    draw_rectangle(0.0, y, w, BAR, color(pal::DEEP));
    let (x, cy) = canvas::cell(ed);
    let place = if ed.lv.contains(x, cy) { format!("{x} {cy}") } else { "-".into() };
    let star = if ed.changed() { "*" } else { "" };
    let name = match &ed.typing {
        Some(t) => format!("name: {t}_   (enter keeps it, esc forgets it)"),
        None => format!("{}{star}", ed.lv.name),
    };
    draw_text(&name, 12.0, y + 19.0, 17.0, color(pal::GOLD[1]));
    if ed.typing.is_some() {
        return;
    }
    draw_text(&place, PANEL + 12.0, y + 19.0, 17.0, color(pal::LIGHT));
    draw_text(&ed.message, PANEL + 90.0, y + 19.0, 17.0, color(pal::ROCK[5]));
    let (text, tint) = match &ed.issues[..] {
        [] => ("all reachable".to_string(), pal::GRASS[4]),
        [one] => (one.clone(), pal::CLOAK[4]),
        [first, rest @ ..] => (format!("{first}  (+{} more)", rest.len()), pal::CLOAK[4]),
    };
    let wide = measure_text(&text, None, 17, 1.0).width;
    // On its own strip when it would run into the message.
    let up = if wide + ed.message.len() as f32 * 8.0 + PANEL + 120.0 > w { BAR } else { 0.0 };
    if up > 0.0 {
        draw_rectangle(w - wide - 24.0, y - up, wide + 24.0, BAR, color(pal::DEEP));
    }
    draw_text(&text, w - wide - 12.0, y - up + 19.0, 17.0, color(tint));
}
