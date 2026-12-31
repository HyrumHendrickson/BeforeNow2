//! A wall of framed views to choose from: levels, or journeys.

use crate::{color, pressed, Book, Ui};
use art::{
    palette as pal,
    scene::{compose, Cast, View},
    soft, Art, Terrain,
};
use macroquad::prelude::*;
use sim::{Hero, Wisp};
use world::{Kind, Level, TILE};

/// Size of each view, in game pixels.
const VIEW: (i32, i32) = (224, 126);

pub struct Card {
    pub title: String,
    pub note: String,
    pub view: Option<Texture2D>,
    pub broken: bool,
    /// Whether there is something here that can be deleted.
    pub delete: bool,
}

impl Card {
    pub fn of(art: &Art, book: &Book) -> Card {
        match &book.level {
            Ok(lv) => Card {
                title: lv.name.clone(),
                note: book.file.clone(),
                view: Some(portrait(art, lv, lv.spawn())),
                broken: false,
                delete: false,
            },
            Err(e) => Card { title: book.file.clone(), note: e.clone(), view: None, broken: true, delete: false },
        }
    }

    /// The level around its campfire, for a journey resting there.
    pub fn resting(art: &Art, lv: &Level, title: String, note: String) -> Card {
        let view = portrait(art, lv, lv.find(Kind::Campfire).map(|(x, y)| (x - 2, y)));
        Card { title, note, view: Some(view), broken: false, delete: true }
    }
}

/// The level around one cell, exactly as it will look.
fn portrait(art: &Art, lv: &Level, at: Option<(i32, i32)>) -> Texture2D {
    let (w, h) = VIEW;
    let (sx, sy) = at.unwrap_or((0, lv.h - 1));
    let hero = Hero::at_cell(sx, sy);
    let x = (sx * TILE - w / 4).clamp(0, (lv.w * TILE - w).max(0));
    let y = (sy * TILE - h * 3 / 4).clamp(0, (lv.h * TILE - h).max(0));
    let view = View { x, y, w, h, time: 2.0, calm: false, bright: false };
    let terrain = Terrain::new(lv);
    let frame =
        compose(art, &terrain, lv, view, Cast { hero: Some(&hero), wisps: &Wisp::all(lv), journey: None, open: &[] });
    let img = soft::render(art, &terrain, &frame, w, h);
    let tex = Texture2D::from_rgba8(w as u16, h as u16, &img.bytes());
    tex.set_filter(FilterMode::Nearest);
    tex
}

pub enum Pick {
    Card(usize),
    Delete(usize),
    Back,
}

pub struct Picker {
    pub cards: Vec<Card>,
    at: usize,
    scroll: f32,
}

impl Picker {
    pub fn new(cards: Vec<Card>) -> Picker {
        Picker { cards, at: 0, scroll: 0.0 }
    }

    /// Draws everything and says what was picked, if anything.
    pub fn show(&mut self, ui: &Ui, heading: &str, back: Option<&str>) -> Option<Pick> {
        let (u, nav) = (Ui::unit(), &ui.nav);
        let (sw, sh) = (screen_width(), screen_height());
        let (w, h) = (VIEW.0 as f32 * u, VIEW.1 as f32 * u);
        // Two abreast on most screens; smaller frames where there is room for few.
        let shrink = ((sw - 24.0 * u) / (w + 16.0 * u)).min(1.0) * if sh < 420.0 * u { 0.80 } else { 1.0 };
        let (w, h) = ((w * shrink).round(), (h * shrink).round());
        let (cw, ch) = (w + 18.0 * u, h + 46.0 * u);
        let across = (((sw - 16.0 * u) / cw) as usize).clamp(1, 4).min(self.cards.len().max(1));
        let (top, foot) = (58.0 * u, sh - if back.is_some() { 34.0 * u } else { 8.0 * u });
        let left = (sw - across as f32 * cw + 18.0 * u) / 2.0;

        self.steer(ui, across, ch, foot - top);
        let mut pick = nav.choose.then_some(Pick::Card(self.at));
        if pressed(&[KeyCode::Delete, KeyCode::X]) && self.cards.get(self.at).is_some_and(|c| c.delete) {
            pick = Some(Pick::Delete(self.at));
        }
        for (i, card) in self.cards.iter().enumerate() {
            let (x, y) = (left + (i % across) as f32 * cw, top + (i / across) as f32 * ch - self.scroll);
            let frame = Rect::new(x, y, w, h + 38.0 * u);
            if frame.contains(nav.mouse) && nav.mouse.y > top - 8.0 * u && nav.mouse.y < foot {
                if nav.moved || nav.click {
                    self.at = i;
                }
                if nav.click {
                    let bin = card.delete && Picker::bin(ui, Rect::new(x, y, w, h)).contains(nav.mouse);
                    pick = Some(if bin { Pick::Delete(i) } else { Pick::Card(i) });
                }
            }
            if y < sh && y + ch > 0.0 {
                Picker::card(ui, card, Rect::new(x, y, w, h), i == self.at);
            }
        }
        let bar = |y: f32, h: f32| draw_rectangle(0.0, y, sw, h, color(art::color::fade(pal::DEEP, 235)));
        bar(0.0, 46.0 * u);
        ui.centred(heading, sw / 2.0, 33.0 * u, 30.0 * u, pal::LIGHT);
        if let Some(back) = back {
            bar(foot, sh - foot);
            let over = nav.mouse.y > foot;
            ui.centred(back, sw / 2.0, sh - 11.0 * u, 20.0 * u, if over { pal::GOLD[2] } else { pal::ROCK[5] });
            if nav.back || (over && nav.click) {
                pick = Some(Pick::Back);
            }
        }
        pick
    }

    /// Moves the choice with the keys, and keeps it in sight.
    fn steer(&mut self, ui: &Ui, across: usize, ch: f32, room: f32) {
        let nav = &ui.nav;
        let step = nav.dx + nav.dy * across as i32;
        let last = self.cards.len() as i32 - 1;
        let to = self.at as i32 + step;
        if step != 0 && (0..=last).contains(&to) {
            self.at = to as usize;
        }
        let row = (self.at / across) as f32 * ch;
        if step != 0 {
            self.scroll = self.scroll.clamp((row + ch - room).max(0.0), row.max(0.0).max(row + ch - room));
        }
        let rows = self.cards.len().div_ceil(across) as f32;
        self.scroll =
            (self.scroll - mouse_wheel().1.signum() * 30.0 * Ui::unit()).clamp(0.0, (rows * ch - room).max(0.0));
    }

    /// The delete button, at the corner under the view.
    fn bin(ui: &Ui, r: Rect) -> Rect {
        let u = Ui::unit();
        let w = ui.width("delete", 15.0 * u) + 14.0 * u;
        Rect::new(r.x + r.w - w, r.y + r.h + 7.0 * u, w, 22.0 * u)
    }

    fn card(ui: &Ui, card: &Card, r: Rect, on: bool) {
        let u = Ui::unit();
        let Rect { x, y, w, h } = r;
        let edge = |grow: f32, c: [u8; 4]| draw_rectangle(x - grow, y - grow, w + grow * 2.0, h + grow * 2.0, color(c));
        edge(4.0 * u, pal::INK);
        edge(3.0 * u, if on { pal::GOLD[1] } else { pal::BARK[2] });
        edge(1.0 * u, pal::INK);
        match &card.view {
            Some(tex) => {
                let params = DrawTextureParams { dest_size: Some(vec2(w, h)), ..Default::default() };
                draw_texture_ex(tex, x, y, WHITE, params);
            }
            None if card.broken => ui.centred("?", x + w / 2.0, y + h / 2.0 + 12.0 * u, 40.0 * u, pal::CLOAK[3]),
            None => ui.centred("+", x + w / 2.0, y + h / 2.0 + 12.0 * u, 40.0 * u, pal::GRASS[4]),
        }
        ui.text(&card.title, x, y + h + 18.0 * u, 18.0 * u, if on { pal::GOLD[2] } else { pal::LIGHT });
        if card.delete {
            let b = Picker::bin(ui, r);
            let over = b.contains(ui.nav.mouse);
            draw_rectangle(b.x, b.y, b.w, b.h, color(if over { pal::CLOAK[2] } else { pal::EARTH[1] }));
            let tint = if over { pal::LIGHT } else { pal::CLOAK[4] };
            ui.centred("delete", b.x + b.w / 2.0, b.y + 15.0 * u, 15.0 * u, tint);
        }
        // A long complaint about a broken file is cut to fit.
        let room = if card.delete { w - Picker::bin(ui, r).w - 6.0 * u } else { w };
        let mut note = card.note.clone();
        while ui.width(&note, 14.0 * u) > room && note.pop().is_some() {}
        ui.text(&note, x, y + h + 31.0 * u, 14.0 * u, pal::ROCK[4]);
    }
}
