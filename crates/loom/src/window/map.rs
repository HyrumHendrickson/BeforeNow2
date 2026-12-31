//! Every room at once, with its wells and waterfalls where they really are.
//! Click a well and then a waterfall to join them.

use crate::{passages, picture};
use art::{palette as pal, Art};
use macroquad::prelude::*;
use stage::{color, load_links, shelf, Book, Ui};
use world::{Biome, End, Level, Links};

struct Sheet {
    room: String,
    title: String,
    view: Texture2D,
    /// Letter, and where in the picture, 0 to 1.
    ways: Vec<(char, Vec2)>,
    /// The inside of a building, which is shown small, after the countries.
    house: bool,
}

pub struct RoomMap {
    ui: Ui,
    books: Vec<Book>,
    sheets: Vec<Sheet>,
    links: Links,
    picked: Option<End>,
    message: String,
    scroll: f32,
}

/// What to do after the map: back to the list, or on to editing a room.
pub enum Go {
    Back,
    Edit(String, Level),
}

/// Threads are told apart by colour.
const THREADS: [[u8; 4]; 6] =
    [pal::GOLD[2], pal::WISP[1], pal::CLOAK[5], pal::GRASS[5], pal::GASFIRE[2], pal::AURORA[6]];

impl RoomMap {
    pub fn new(art: &Art) -> RoomMap {
        let books: Vec<Book> = shelf().into_iter().filter(|b| b.path.is_some()).collect();
        let sheets = books.iter().filter_map(|b| Some((b, b.level.as_ref().ok()?))).map(|(b, lv)| Sheet {
            room: b.room().into(),
            title: lv.name.clone(),
            view: {
                let img = picture::overview(art, lv, 640);
                Texture2D::from_rgba8(img.w as u16, img.h as u16, &img.bytes())
            },
            house: lv.biome == Biome::Indoors,
            ways: lv
                .ways()
                .map(|(c, e)| (c, vec2((e.x as f32 + 0.5) / lv.w as f32, (e.y as f32 - 1.0) / lv.h as f32)))
                .collect(),
        });
        let mut sheets: Vec<Sheet> = sheets.collect();
        sheets.sort_by_key(|s| s.house);
        let (links, message) = match load_links() {
            Ok(l) => (
                l,
                "click a well or a building, then the waterfall or doorway it leads to. right click either to close it"
                    .into(),
            ),
            Err(e) => (Links::default(), e),
        };
        RoomMap { ui: Ui::new(), books, sheets, links, picked: None, message, scroll: 0.0 }
    }

    /// Where each picture goes: as many abreast as stay readable.
    fn places(&self) -> Vec<Rect> {
        let (sw, gap) = (screen_width(), 44.0);
        let lands = self.sheets.iter().filter(|s| !s.house).count();
        let (mut out, mut y) = (vec![], 92.0 - self.scroll);
        for (row, most) in [(&self.sheets[..lands], 3), (&self.sheets[lands..], 6)] {
            let across = ((sw / 1680.0 * most as f32) as usize).clamp(1, most).min(row.len().max(1));
            let w = (sw - gap * (across + 1) as f32) / across as f32;
            for line in row.chunks(across) {
                let high = |s: &Sheet| w * s.view.height() / s.view.width();
                out.extend(line.iter().enumerate().map(|(i, s)| Rect::new(gap + i as f32 * (w + gap), y, w, high(s))));
                y += line.iter().map(high).fold(0.0, f32::max) + 72.0;
            }
        }
        out
    }

    pub fn show(&mut self) -> Option<Go> {
        clear_background(color(pal::EARTH[0]));
        self.ui.listen();
        self.scroll = (self.scroll - mouse_wheel().1.signum() * 40.0).max(0.0);
        let places = self.places();
        let spot = |s: &Sheet, r: &Rect, c: char| {
            s.ways.iter().find(|d| d.0 == c).map(|d| vec2(r.x + d.1.x * r.w, r.y + d.1.y * r.h))
        };
        let mouse = self.ui.nav.mouse;
        for (s, r) in self.sheets.iter().zip(&places) {
            draw_rectangle(r.x - 5.0, r.y - 5.0, r.w + 10.0, r.h + 10.0, color(pal::BARK[2]));
            let params = DrawTextureParams { dest_size: Some(vec2(r.w, r.h)), ..Default::default() };
            draw_texture_ex(&s.view, r.x, r.y, WHITE, params);
            self.ui.text(&s.title, r.x, r.y + r.h + 26.0, 22.0, pal::LIGHT);
            let wide = self.ui.width(&s.title, 22.0);
            self.ui.text(&s.room, r.x + wide + 12.0, r.y + r.h + 26.0, 18.0, pal::ROCK[3]);
        }
        let at = |e: &End| {
            self.sheets.iter().zip(&places).find(|(s, _)| s.room == e.room).and_then(|(s, r)| spot(s, r, e.way))
        };
        for (i, [a, b]) in self.links.pairs().iter().enumerate() {
            if let (Some(a), Some(b)) = (at(a), at(b)) {
                thread(a, b, THREADS[i % THREADS.len()]);
            }
        }
        let mut over = None;
        for (s, r) in self.sheets.iter().zip(&places) {
            for &(c, _) in &s.ways {
                let (end, p) = (End::new(&s.room, c), spot(s, r, c).unwrap_or_default());
                let near = p.distance(mouse) < 17.0;
                let (chosen, joined) =
                    (self.picked.as_ref() == Some(&end), self.links.pairs().iter().flatten().any(|e| *e == end));
                draw_circle(p.x, p.y, if near || chosen { 17.0 } else { 14.0 }, color(pal::INK));
                let face = if chosen {
                    pal::GOLD[2]
                } else if joined {
                    pal::GRASS[3]
                } else {
                    pal::CLOAK[3]
                };
                draw_circle(p.x, p.y, if near || chosen { 14.0 } else { 11.0 }, color(face));
                self.ui.centred(&c.to_string(), p.x, p.y + 6.0, 20.0, pal::LIGHT);
                over = if near { Some(end) } else { over };
            }
        }
        if let (Some(p), None) = (self.picked.as_ref().and_then(at), &over) {
            draw_line(p.x, p.y, mouse.x, mouse.y, 3.0, color(pal::GOLD[2]));
        }
        self.frame();
        self.press(over, &places)
    }

    fn frame(&self) {
        let (sw, sh) = (screen_width(), screen_height());
        draw_rectangle(0.0, 0.0, sw, 58.0, color(pal::DEEP));
        self.ui.centred("how the rooms join", sw / 2.0, 39.0, 32.0, pal::LIGHT);
        self.ui.text("< levels", 18.0, 37.0, 22.0, pal::GOLD[1]);
        draw_rectangle(0.0, sh - 34.0, sw, 34.0, color(pal::DEEP));
        self.ui.text(&self.message, 18.0, sh - 11.0, 18.0, pal::ROCK[5]);
        let faults = passages::faults(&self.books, &self.links);
        let (text, tint) = match &faults[..] {
            [] => ("every well leads somewhere".into(), pal::GRASS[4]),
            [one] => (one.clone(), pal::CLOAK[5]),
            [first, rest @ ..] => (format!("{first}  (+{} more)", rest.len()), pal::CLOAK[5]),
        };
        self.ui.text(&text, sw - self.ui.width(&text, 18.0) - 18.0, sh - 11.0, 18.0, tint);
    }

    fn press(&mut self, over: Option<End>, places: &[Rect]) -> Option<Go> {
        let nav = &self.ui.nav;
        if nav.back && self.picked.take().is_some() {
            return None;
        }
        if nav.back || (nav.click && nav.mouse.y < 58.0 && nav.mouse.x < 120.0) {
            return Some(Go::Back);
        }
        if let (Some(end), true) = (&over, is_mouse_button_pressed(MouseButton::Right)) {
            self.settle(passages::part(end), format!("closed {end}"));
            return None;
        }
        if !nav.click {
            return None;
        }
        match (over, self.picked.take()) {
            (Some(b), Some(a)) if a != b => {
                let done = format!("{a} and {b} are joined");
                self.settle(passages::join(&self.books, a, b), done);
            }
            (Some(end), None) => {
                self.message = format!("{end}: now click the other side");
                self.picked = Some(end);
            }
            (None, None) => {
                let i = places.iter().position(|r| r.contains(nav.mouse))?;
                let book = self.books.iter().find(|b| b.room() == self.sheets[i].room)?;
                let path = book.path.as_ref()?.to_string_lossy().into_owned();
                return Some(Go::Edit(path, book.level.clone().ok()?));
            }
            _ => {}
        }
        None
    }

    fn settle(&mut self, outcome: Result<Links, String>, done: String) {
        match outcome {
            Ok(links) => (self.links, self.message) = (links, done),
            Err(e) => self.message = e,
        }
    }
}

/// A hanging thread from a well to its waterfall, with drops running along it.
fn thread(a: Vec2, b: Vec2, c: [u8; 4]) {
    let sag = 26.0 + a.distance(b) * 0.12;
    let at = |t: f32| a.lerp(b, t) + vec2(0.0, (t * (1.0 - t) * 4.0) * sag);
    for (wide, tint) in [(8.0, pal::INK), (4.0, c)] {
        for k in 0..24 {
            let (p, q) = (at(k as f32 / 24.0), at((k + 1) as f32 / 24.0));
            draw_line(p.x, p.y, q.x, q.y, wide, color(tint));
        }
    }
    for k in 0..5 {
        let p = at(((get_time() as f32 * 0.25 + k as f32 / 5.0) % 1.0).min(1.0));
        draw_circle(p.x, p.y, 5.0, color(pal::INK));
        draw_circle(p.x, p.y, 3.5, color(pal::LIGHT));
    }
}
