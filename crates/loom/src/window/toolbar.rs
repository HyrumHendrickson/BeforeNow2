//! The tools along the top, and the line along the bottom.

use super::{
    canvas,
    editor::{Editor, Leave, Tool},
    gui::{fit, label, wide, Look},
    BAR, LEFT, RIGHT, TOP,
};
use art::palette as pal;
use macroquad::prelude::*;
use stage::color;

const TOOLS: [(Tool, &str, &str); 5] = [
    (
        Tool::Select,
        "select",
        "V  click a thing or drag a box round some. drag to move, ctrl+drag to copy, shift to add",
    ),
    (Tool::Brush, "brush", "B  paint tiles. the right button erases. [ and ] change the size"),
    (Tool::Box, "box", "R  drag out a rectangle of tiles"),
    (Tool::Flood, "fill", "F  change every joined tile of one kind"),
    (Tool::Pick, "pick", "I  go on with whatever you click. alt+click does the same with any tool"),
];

/// Lays buttons out from left to right, each as wide as its word.
struct Line {
    x: f32,
}

impl Line {
    fn button(&mut self, ed: &mut Editor, text: &str, look: Look, tip: &str) -> bool {
        let w = wide(text, 15.0) + 15.0;
        let r = Rect::new(self.x, 6.0, w, TOP - 12.0);
        self.x += w + 3.0;
        ed.gui.button(r, text, look, tip)
    }

    fn gap(&mut self) {
        draw_rectangle(self.x + 5.0, 9.0, 1.0, TOP - 18.0, color(pal::BARK[2]));
        self.x += 13.0;
    }
}

pub fn show(ed: &mut Editor) {
    draw_rectangle(0.0, 0.0, screen_width(), TOP, color(pal::DEEP));
    draw_rectangle(0.0, TOP - 1.0, screen_width(), 1.0, color(pal::BARK[2]));
    let mut line = Line { x: 8.0 };
    if line.button(ed, "< levels", Look::Ready, "back to the list of levels") {
        ed.leave = Some(Leave::List);
    }
    if line.button(ed, "map", Look::Ready, "M  how all the rooms join") {
        ed.leave = Some(Leave::Map);
    }
    line.gap();
    let editing = ed.play.is_none();
    for (tool, name, tip) in TOOLS {
        let look = if editing { Look::on(ed.tool == tool) } else { Look::Off };
        if line.button(ed, name, look, tip) {
            ed.tool = tool;
        }
    }
    let size = format!("{} wide", ed.brush);
    if line.button(ed, "-", Look::able(editing && ed.brush > 1), "[  a smaller brush") {
        ed.brush -= 1;
    }
    label(&size, line.x + 3.0, TOP / 2.0 + 5.0, 15.0, pal::ROCK[4]);
    line.x += wide("12 wide", 15.0) + 9.0;
    if line.button(ed, "+", Look::able(editing && ed.brush < 12), "]  a larger brush") {
        ed.brush += 1;
    }
    line.gap();
    let steps = [("undo", false, "ctrl+Z"), ("redo", true, "ctrl+Y")];
    for (name, forward, tip) in steps {
        let look = Look::able(editing && ed.can_step(forward));
        if line.button(ed, name, look, tip) {
            ed.step_back(forward);
        }
    }
    line.gap();
    if line.button(ed, "grid", Look::on(ed.grid), "G  lines at every tile") {
        ed.grid = !ed.grid;
    }
    if line.button(ed, "dark", Look::on(ed.dark), "L  show a dark place as dark as it will be") {
        ed.dark = !ed.dark;
    }
    if line.button(
        ed,
        "reach",
        Look::on(ed.reach),
        "K  gold ledges need a power. red ones are out of reach for everyone",
    ) {
        ed.reach = !ed.reach;
    }
    if line.button(ed, "fit", Look::able(editing), "0  see the whole level") {
        ed.look_at_all();
    }
    let zoom = if ed.scale < 1.0 { format!("1/{}", (1.0 / ed.scale).round()) } else { format!("{}x", ed.scale) };
    label(&zoom, line.x + 4.0, TOP / 2.0 + 5.0, 15.0, pal::ROCK[4]);
    ends(ed);
}

/// Saving and playing keep to the right, where they are always found.
fn ends(ed: &mut Editor) {
    let star = if ed.changed() { "save *" } else { "saved" };
    let (w, y, h) = (screen_width(), 6.0, TOP - 12.0);
    if ed.gui.button(Rect::new(w - 34.0, y, 26.0, h), "?", Look::on(ed.help), "F1  every key") {
        ed.help = !ed.help;
    }
    let (text, look) = if ed.play.is_some() { ("stop", Look::On) } else { ("play", Look::Bold) };
    let tip = "P  play from the spawn. shift+P plays from where the pointer is";
    if ed.gui.button(Rect::new(w - 102.0, y, 64.0, h), text, look, tip) {
        ed.toggle_play(None);
    }
    if ed.gui.button(Rect::new(w - 170.0, y, 64.0, h), star, Look::able(ed.changed()), "ctrl+S") {
        ed.save();
    }
}

/// Where the pointer is, and the last edit as a command.
pub fn status(ed: &Editor) {
    let (w, y) = (screen_width(), screen_height() - BAR);
    draw_rectangle(LEFT, y, w - LEFT - RIGHT, BAR, color(pal::DEEP));
    let (x, cy) = canvas::cell(ed);
    let place = if canvas::over_canvas() && ed.lv.contains(x, cy) {
        let what = ed.lv.at(x, cy).map_or(ed.lv.get(x, cy).name(), |e| e.kind.name());
        format!("{x} {cy}  {what}")
    } else {
        "-".into()
    };
    label(&place, LEFT + 10.0, y + 17.0, 16.0, pal::LIGHT);
    let room = w - LEFT - RIGHT - 190.0;
    label(&fit(&ed.message, 16.0, room), LEFT + 170.0, y + 17.0, 16.0, pal::ROCK[5]);
}
