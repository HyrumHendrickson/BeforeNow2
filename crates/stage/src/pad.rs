//! On-screen buttons, which appear once the screen has been touched.

use crate::{color, Ui};
use art::palette as pal;
use macroquad::prelude::*;
use sim::Input;

/// Fingers on the glass. The window library reports them in physical pixels,
/// unlike the mouse, so they are brought to the same scale as the drawing.
fn fingers() -> Vec<Touch> {
    let mut all = touches();
    all.iter_mut().for_each(|t| t.position /= screen_dpi_scale());
    all
}

#[derive(Default)]
pub struct Pad {
    seen: bool,
}

impl Pad {
    /// Where the buttons are: left, right, down, jump, pause, use, talk, dash,
    /// use for the second hand, and the two incantations.
    fn spots() -> [(Vec2, f32); 11] {
        let r = (screen_width().min(screen_height()) * 0.085).clamp(26.0, 46.0);
        let (w, y) = (screen_width(), screen_height() - r * 1.5);
        [
            (vec2(r * 1.5, y), r),
            (vec2(r * 3.9, y), r),
            (vec2(w - r * 3.9, y), r),
            (vec2(w - r * 1.5, y), r),
            (vec2(w - r, r), r * 0.6),
            (vec2(w - r * 1.5, y - r * 2.4), r),
            (vec2(w - r * 3.9, y - r * 2.4), r),
            (vec2(w - r * 1.5, y - r * 4.8), r),
            (vec2(w - r * 3.9, y - r * 4.8), r),
            (vec2(r * 1.5, y - r * 2.4), r),
            (vec2(r * 3.9, y - r * 2.4), r),
        ]
    }

    pub fn read(&mut self) -> Input {
        let fingers = fingers();
        self.seen |= !fingers.is_empty();
        let held = |i: usize| {
            let (at, r) = Pad::spots()[i];
            let lifted = |p: TouchPhase| matches!(p, TouchPhase::Ended | TouchPhase::Cancelled);
            fingers.iter().any(|t| !lifted(t.phase) && t.position.distance(at) < r * 1.25)
        };
        let axis = f32::from(held(1)) - f32::from(held(0));
        Input {
            axis,
            down: held(2),
            jump: held(3),
            act: held(5),
            talk: held(6),
            dash: held(7),
            act2: held(8),
            cast: held(9),
            cast2: held(10),
            guard: false,
        }
    }

    /// Asked of the mouse, which every touch also moves: unlike a touch, its
    /// press is still seen when a quick tap starts and ends in one frame.
    pub fn paused(&self) -> bool {
        let (at, r) = Pad::spots()[4];
        self.seen && is_mouse_button_pressed(MouseButton::Left) && Vec2::from(mouse_position()).distance(at) < r * 1.6
    }

    pub fn seen(&self) -> bool {
        self.seen
    }

    /// Some buttons only show once there is a use for them: the dash, the
    /// second hand, and each incantation.
    pub fn draw(&self, ui: &Ui, [dash, second, cast, cast2]: [bool; 4]) {
        if !self.seen {
            return;
        }
        let cream = color(art::color::fade(pal::LIGHT, 190));
        for (i, (c, r)) in Pad::spots().into_iter().enumerate() {
            if [(7, dash), (8, second), (9, cast), (10, cast2)].contains(&(i, false)) {
                continue;
            }
            draw_circle(c.x, c.y, r, color(art::color::fade(pal::DEEP, 110)));
            draw_circle_lines(c.x, c.y, r, 2.0, cream);
            if i > 4 {
                let size = (r * 0.62).round();
                ui.centred(
                    ["use", "talk", "dash", "use 2", "cast", "cast 2"][i - 5],
                    c.x,
                    c.y + size * 0.32,
                    size,
                    pal::LIGHT,
                );
                continue;
            }
            let (a, s) = (r * 0.42, Ui::unit());
            let arrow = |d: Vec2| {
                let side = vec2(-d.y, d.x);
                draw_triangle(c + d * a, c - d * a * 0.7 + side * a, c - d * a * 0.7 - side * a, cream);
            };
            match i {
                0 => arrow(vec2(-1.0, 0.0)),
                1 => arrow(vec2(1.0, 0.0)),
                2 => arrow(vec2(0.0, 1.0)),
                3 => arrow(vec2(0.0, -1.0)),
                _ => [-1.0, 1.0]
                    .into_iter()
                    .for_each(|k| draw_rectangle(c.x + k * 4.0 - 1.5 * s, c.y - 6.0, 3.0 * s, 12.0, cream)),
            }
        }
    }
}
