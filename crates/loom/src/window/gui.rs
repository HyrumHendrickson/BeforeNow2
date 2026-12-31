//! Buttons, headings and tips for Loom's panels.

use art::palette as pal;
use macroquad::prelude::*;
use stage::color;

/// How a button stands: ready, chosen, or not to be pressed now.
#[derive(Clone, Copy, PartialEq)]
pub enum Look {
    Ready,
    On,
    Off,
    /// The one thing on a panel most likely to be wanted.
    Bold,
}

impl Look {
    pub fn on(yes: bool) -> Look {
        if yes {
            Look::On
        } else {
            Look::Ready
        }
    }

    pub fn able(yes: bool) -> Look {
        if yes {
            Look::Ready
        } else {
            Look::Off
        }
    }
}

#[derive(Default)]
pub struct Gui {
    tip: Option<String>,
    /// Set while a sheet lies over everything, so that nothing under it answers.
    pub asleep: bool,
}

pub fn wide(text: &str, size: f32) -> f32 {
    measure_text(text, None, size as u16, 1.0).width
}

pub fn label(text: &str, x: f32, y: f32, size: f32, c: [u8; 4]) {
    draw_text(text, x.round(), y.round(), size, color(c));
}

/// Cuts a line short to fit, and says so with dots.
pub fn fit(text: &str, size: f32, room: f32) -> String {
    if wide(text, size) <= room {
        return text.into();
    }
    let mut cut: String = text.into();
    while !cut.is_empty() && wide(&format!("{cut}..."), size) > room {
        cut.pop();
    }
    cut + "..."
}

/// Breaks a text into lines no wider than `room`.
pub fn wrap(text: &str, size: f32, room: f32) -> Vec<String> {
    let mut lines = vec![String::new()];
    for word in text.split_whitespace() {
        let line = lines.last_mut().expect("there is always a line");
        if !line.is_empty() && wide(&format!("{line} {word}"), size) > room {
            lines.push(word.into());
        } else {
            *line = format!("{line} {word}").trim_start().into();
        }
    }
    lines
}

pub fn heading(text: &str, x: f32, y: f32) -> f32 {
    label(text, x, y + 13.0, 17.0, pal::GOLD[1]);
    y + 19.0
}

impl Gui {
    pub fn over(&self, r: Rect) -> bool {
        !self.asleep && r.contains(mouse_position().into())
    }

    /// Draws the face of a button. Returns whether it was pressed.
    pub fn plate(&mut self, r: Rect, look: Look, tip: &str) -> bool {
        let over = self.over(r);
        let face = match look {
            Look::On => pal::EARTH[2],
            Look::Bold => pal::GRASS[2],
            Look::Ready if over => pal::EARTH[1],
            Look::Ready | Look::Off => pal::EARTH[0],
        };
        draw_rectangle(r.x, r.y, r.w, r.h, color(face));
        if look == Look::On || (over && look != Look::Off) {
            draw_rectangle_lines(r.x, r.y, r.w, r.h, 3.0, color(pal::GOLD[if look == Look::On { 1 } else { 0 }]));
        }
        if over && !tip.is_empty() {
            self.tip = Some(tip.into());
        }
        over && look != Look::Off && is_mouse_button_pressed(MouseButton::Left)
    }

    pub fn button(&mut self, r: Rect, text: &str, look: Look, tip: &str) -> bool {
        let hit = self.plate(r, look, tip);
        let tint = if look == Look::Off { pal::EARTH[3] } else { pal::LIGHT };
        let text = fit(text, 15.0, r.w - 6.0);
        label(&text, r.x + (r.w - wide(&text, 15.0)) / 2.0, r.y + r.h / 2.0 + 5.0, 15.0, tint);
        hit
    }

    /// Several buttons of one width in a line. Returns which was pressed.
    pub fn row(&mut self, x: f32, y: f32, w: f32, items: &[(&str, Look, &str)]) -> Option<usize> {
        let each = (w + 4.0) / items.len() as f32;
        let mut hit = None;
        for (i, &(text, look, tip)) in items.iter().enumerate() {
            if self.button(Rect::new(x + i as f32 * each, y, each - 4.0, 24.0), text, look, tip) {
                hit = Some(i);
            }
        }
        hit
    }

    /// Draws the tip for whatever the pointer rests on. Call last.
    pub fn finish(&mut self) {
        let Some(tip) = self.tip.take() else { return };
        let lines = wrap(&tip, 15.0, 300.0);
        let w = lines.iter().map(|l| wide(l, 15.0)).fold(0.0, f32::max) + 14.0;
        let h = lines.len() as f32 * 17.0 + 9.0;
        let (mx, my) = mouse_position();
        let x = (mx + 14.0).min(screen_width() - w - 4.0).max(4.0);
        let y = if my + 20.0 + h > screen_height() { my - h - 8.0 } else { my + 20.0 };
        draw_rectangle(x - 1.0, y - 1.0, w + 2.0, h + 2.0, color(pal::GOLD[0]));
        draw_rectangle(x, y, w, h, color(pal::DEEP));
        for (i, line) in lines.iter().enumerate() {
            label(line, x + 7.0, y + 16.0 + i as f32 * 17.0, 15.0, pal::LIGHT);
        }
    }
}
