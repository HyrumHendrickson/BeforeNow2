//! One sheet with every key on it.

use super::{
    editor::Editor,
    gui::{label, wide},
};
use art::palette as pal;
use macroquad::prelude::*;
use stage::color;

const LEFT_SIDE: [(&str, &str); 17] = [
    ("", "tools"),
    ("V", "select, move, copy"),
    ("B", "brush"),
    ("R", "box"),
    ("F", "fill"),
    ("I, or alt+click", "pick up what is there"),
    ("1 to 6", "ground, plank, thorn, water, erase, hollow"),
    ("[  ]", "smaller or larger brush"),
    ("right button", "erase"),
    ("", "looking round"),
    ("wheel", "zoom"),
    ("space or middle + drag", "move the view (WASD too)"),
    ("0", "see the whole level"),
    ("G", "grid"),
    ("L", "how dark it will be"),
    ("K", "ledges that need a power"),
    ("click the small map", "go there"),
];
const RIGHT_SIDE: [(&str, &str); 17] = [
    ("", "with something selected"),
    ("drag, or arrows", "move it (shift: five at a time)"),
    ("ctrl + drag", "leave a copy behind"),
    ("shift + click", "add or take away"),
    ("shift + drag a box", "only the things in it, not the tiles"),
    ("T", "next ghost, item or letter"),
    ("Delete", "take it away"),
    ("ctrl + C  X  V  D", "copy, cut, paste, duplicate"),
    ("ctrl + A", "select everything"),
    ("", "the level"),
    ("N", "rename"),
    ("P", "play and stop"),
    ("shift + P", "play from the pointer"),
    ("ctrl + Z  Y", "undo, redo"),
    ("ctrl + S", "save"),
    ("M", "how the rooms join"),
    ("Esc", "let go, then back to the list"),
];

pub fn show(ed: &mut Editor) {
    if !ed.help {
        return;
    }
    let (w, h) = (960.0f32.min(screen_width() - 20.0), 440.0f32.min(screen_height() - 20.0));
    let (x, y) = ((screen_width() - w) / 2.0, (screen_height() - h) / 2.0);
    draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(0.05, 0.04, 0.10, 0.6));
    draw_rectangle(x - 3.0, y - 3.0, w + 6.0, h + 6.0, color(pal::BARK[3]));
    draw_rectangle(x, y, w, h, color(pal::DEEP));
    let title = "every key";
    label(title, x + (w - wide(title, 26.0)) / 2.0, y + 32.0, 26.0, pal::LIGHT);
    for (side, rows) in [LEFT_SIDE, RIGHT_SIDE].iter().enumerate() {
        let left = x + 24.0 + side as f32 * w / 2.0;
        for (i, (key, what)) in rows.iter().enumerate() {
            let line = y + 62.0 + i as f32 * 21.0;
            if key.is_empty() {
                label(what, left, line, 18.0, pal::GOLD[1]);
            } else {
                label(key, left, line, 16.0, pal::GOLD[2]);
                label(what, left + 185.0, line, 16.0, pal::ROCK[5]);
            }
        }
    }
    // Any click puts the sheet away, save the one that brought it.
    if is_mouse_button_pressed(MouseButton::Left) && ed.gui.asleep {
        ed.help = false;
    }
}
