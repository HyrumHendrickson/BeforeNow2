//! Lettering, buttons and lists, for mouse, keys and fingers alike.

use crate::{color, pressed};
use art::palette as pal;
use macroquad::prelude::*;

/// What the player asked of a menu this frame.
#[derive(Default)]
pub struct Nav {
    pub dx: i32,
    pub dy: i32,
    pub choose: bool,
    pub back: bool,
    pub pause: bool,
    pub click: bool,
    pub mouse: Vec2,
    /// The pointer moved, so hovering may take over from the keys.
    pub moved: bool,
}

pub struct Ui {
    font: Font,
    mouse: Vec2,
    pub nav: Nav,
}

impl Ui {
    pub fn new() -> Ui {
        let mut font = load_ttf_font_from_bytes(include_bytes!("../../../assets/Jersey10-Regular.ttf"))
            .expect("the built-in font loads");
        font.set_filter(FilterMode::Nearest);
        Ui { font, mouse: Vec2::ZERO, nav: Nav::default() }
    }

    /// Reads input for this frame. Call once, before drawing any menu.
    pub fn listen(&mut self) {
        use KeyCode::*;
        let mouse = Vec2::from(mouse_position());
        let way = |plus: &[KeyCode], minus: &[KeyCode]| i32::from(pressed(plus)) - i32::from(pressed(minus));
        self.nav = Nav {
            dx: way(&[Right, D], &[Left, A]),
            dy: way(&[Down, S], &[Up, W]),
            choose: pressed(&[Enter, KpEnter, Space, Z, E]),
            back: pressed(&[Escape, Backspace]),
            pause: pressed(&[Escape, P]),
            click: is_mouse_button_pressed(MouseButton::Left),
            // Windows report a first position without anyone touching the mouse.
            moved: mouse != self.mouse && get_time() > 1.0,
            mouse,
        };
        self.mouse = mouse;
    }

    /// One menu unit: a game pixel at a comfortable size for this window.
    pub fn unit() -> f32 {
        (screen_height() / 360.0).min(screen_width() / 360.0).round().max(1.0)
    }

    pub fn width(&self, text: &str, size: f32) -> f32 {
        measure_text(text, Some(&self.font), size as u16, 1.0).width
    }

    /// Text with its baseline at `y`, and a shadow so it reads on anything.
    pub fn text(&self, text: &str, x: f32, y: f32, size: f32, c: [u8; 4]) {
        let drop = (size / 12.0).round().max(1.0);
        for (d, tint) in [(drop, pal::INK), (0.0, c)] {
            let params =
                TextParams { font: Some(&self.font), font_size: size as u16, color: color(tint), ..Default::default() };
            draw_text_ex(text, x.round() + d, y.round() + d, params);
        }
    }

    pub fn centred(&self, text: &str, x: f32, y: f32, size: f32, c: [u8; 4]) {
        self.text(text, x - self.width(text, size) / 2.0, y, size, c);
    }

    /// Splits text into lines no wider than `room`.
    pub fn wrap(&self, text: &str, size: f32, room: f32) -> Vec<String> {
        let mut lines = vec![String::new()];
        for word in text.split_whitespace() {
            let line = lines.last_mut().unwrap();
            let longer = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
            if self.width(&longer, size) <= room || line.is_empty() {
                *line = longer;
            } else {
                lines.push(word.into());
            }
        }
        lines
    }

    /// A column of choices around `x`. Returns the one chosen, and the way it
    /// was pushed: 1 for onward, -1 for left.
    pub fn list(&self, items: &[String], at: &mut usize, x: f32, top: f32) -> Option<(usize, i32)> {
        let (u, count) = (Ui::unit(), items.len() as i32);
        let (size, step) = (22.0 * u, 25.0 * u);
        *at = (*at as i32 + self.nav.dy).rem_euclid(count) as usize;
        let mut chosen = None;
        for (i, item) in items.iter().enumerate() {
            let (y, wide) = (top + i as f32 * step, self.width(item, size) + 40.0 * u);
            let row = Rect::new(x - wide / 2.0, y, wide, step);
            if row.contains(self.nav.mouse) {
                if self.nav.moved || self.nav.click {
                    *at = i;
                }
                if self.nav.click {
                    chosen = Some((i, 1));
                }
            }
            let on = *at == i;
            self.centred(item, x, y + step * 0.76, size, if on { pal::GOLD[2] } else { pal::ROCK[5] });
            if on {
                // Two sparks tend the current choice.
                let bob = (get_time() as f32 * 4.0).sin().round() * u;
                for side in [-1.0, 1.0] {
                    let (sx, sy) = (x + side * (wide / 2.0 - 8.0 * u), y + step * 0.55 + bob * side);
                    draw_rectangle(sx - 1.5 * u, sy - 1.5 * u, 3.0 * u, 3.0 * u, color(pal::GOLD[1]));
                    draw_rectangle(sx - 0.5 * u, sy - 0.5 * u, u, u, color(pal::LIGHT));
                }
            }
        }
        if self.nav.choose || self.nav.dx != 0 {
            chosen = Some((*at, if self.nav.dx < 0 { -1 } else { 1 }));
        }
        // Left and right only mean something to rows that hold a value.
        chosen.filter(|&(i, _)| self.nav.dx == 0 || self.nav.click || items[i].contains(':'))
    }

    /// A dark board with a wooden rim, centred on `x`, for lettering to sit on.
    pub fn plate(x: f32, y: f32, w: f32, h: f32) {
        let (u, x) = (Ui::unit(), (x - w / 2.0).round());
        for (grow, c) in [(3.0, pal::INK), (2.0, pal::BARK[3]), (1.0, pal::BARK[1])] {
            draw_rectangle(x - grow * u, y - grow * u, w + grow * 2.0 * u, h + grow * 2.0 * u, color(c));
        }
        draw_rectangle(x, y, w, h, color(pal::DEEP));
        for (cx, cy) in [(x, y), (x + w, y), (x, y + h), (x + w, y + h)] {
            draw_rectangle(cx - 3.0 * u, cy - 3.0 * u, 6.0 * u, 6.0 * u, color(pal::INK));
            draw_rectangle(cx - 2.0 * u, cy - 2.0 * u, 4.0 * u, 4.0 * u, color(pal::GOLD[1]));
        }
    }

    /// Dims the scene so that lettering can be read over it.
    pub fn shade(strength: f32) {
        let c = color(pal::DEEP);
        draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(c.r, c.g, c.b, strength));
    }
}

impl Default for Ui {
    fn default() -> Ui {
        Ui::new()
    }
}
