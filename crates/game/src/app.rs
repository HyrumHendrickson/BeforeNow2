//! Which screen is up, and what leads where.

use crate::room::Room;
use crate::settings::Settings;
use art::{palette as pal, Art, Id};
use macroquad::prelude::*;
use sim::Input;
use stage::{color, keys, pressed, shelf, Book, Card, Pad, Pick, Picker, Play, Screen, Ui};
use world::Level;

enum Mode {
    Title,
    Settings { paused: bool },
    Worlds,
    Playing,
    Paused,
}

pub struct App {
    art: Art,
    screen: Screen,
    ui: Ui,
    pad: Pad,
    set: Settings,
    room: Room,
    books: Vec<Book>,
    picker: Picker,
    mode: Mode,
    /// The current row of whichever list is up.
    row: usize,
    /// Darkness left over from changing screens, 1 to 0.
    fade: f32,
    walked: f32,
    pub quit: bool,
}

impl App {
    /// Starts at the title, or straight in a level if given one.
    pub fn new(given: Option<Level>) -> App {
        let art = Art::paint();
        let (mut screen, set, books) = (Screen::new(&art), Settings::load(), shelf());
        let mode = if given.is_some() { Mode::Playing } else { Mode::Title };
        let first = given.or_else(|| books.iter().find_map(|b| b.level.clone().ok()));
        let room = Room::open(first.unwrap_or_else(|| Level::new("nowhere", 60, 30)), &mut screen);
        if set.fullscreen {
            set_fullscreen(true);
        }
        let picker = Picker::new(vec![]);
        App {
            art,
            screen,
            ui: Ui::new(),
            pad: Pad::default(),
            set,
            room,
            books,
            picker,
            mode,
            row: 0,
            fade: 1.0,
            walked: 0.0,
            quit: false,
        }
    }

    fn go(&mut self, mode: Mode) {
        self.mode = mode;
        self.row = 0;
        self.fade = 0.7;
    }

    pub fn frame(&mut self) {
        self.ui.listen();
        let dt = get_frame_time();
        let fingers = self.pad.read();
        if let Mode::Playing = self.mode {
            self.play(fingers, dt);
        }
        let stroll = matches!(self.mode, Mode::Title | Mode::Worlds | Mode::Settings { paused: false })
            .then(|| get_time() as f32 + 3.0);
        self.room.draw(&self.art, &mut self.screen, &self.set, stroll);
        match self.mode {
            Mode::Title => self.title(),
            Mode::Settings { paused } => self.settings(paused),
            Mode::Worlds => self.worlds(),
            Mode::Playing => {
                self.pad.draw();
                self.hint();
            }
            Mode::Paused => self.pause(),
        }
        Ui::shade(self.fade);
        self.fade = (self.fade - dt * 3.0).max(0.0);
    }

    fn play(&mut self, fingers: Input, dt: f32) {
        if pressed(&[KeyCode::Escape]) || self.pad.paused() {
            return self.go(Mode::Paused);
        }
        if pressed(&[KeyCode::R]) {
            self.room.play = Play::new(&self.room.lv);
        }
        let k = keys();
        let input = Input {
            axis: (k.axis + fingers.axis).clamp(-1.0, 1.0),
            jump: k.jump || fingers.jump,
            down: k.down || fingers.down,
        };
        self.room.play.calm = self.set.calm;
        self.room.play.update(&self.room.lv, input, dt);
        self.walked += if self.room.play.hero.vx != 0.0 { dt } else { 0.0 };
    }

    fn title(&mut self) {
        Ui::shade(0.18);
        let (u, sw, sh) = (Ui::unit(), screen_width(), screen_height());
        let logo = self.art.get(Id::Logo);
        let fit = u.min(sw / logo.w as f32); // The narrowest phones need it a little smaller.
        let (w, h) = (logo.w as f32 * fit, logo.h as f32 * fit);
        let y = sh * 0.08;
        let params = DrawTextureParams { dest_size: Some(vec2(w, h)), ..Default::default() };
        draw_texture_ex(self.screen.texture(Id::Logo), ((sw - w) / 2.0).round(), y.round(), WHITE, params);
        let mut items = vec!["play".to_string(), "settings".into()];
        if cfg!(not(target_arch = "wasm32")) {
            items.push("quit".into());
        }
        let top = y + h + 16.0 * u;
        Ui::plate(sw / 2.0, top - 6.0 * u, 150.0 * u, (items.len() as f32 * 25.0 + 14.0) * u);
        match self.ui.list(&items, &mut self.row, sw / 2.0, top) {
            Some((0, _)) => self.choose_world(),
            Some((1, _)) => self.go(Mode::Settings { paused: false }),
            Some(_) => self.quit = true,
            None => {}
        }
    }

    /// Looks at the folder afresh, so new levels appear without a restart.
    fn choose_world(&mut self) {
        self.books = shelf();
        self.picker = Picker::new(self.books.iter().map(|b| Card::of(&self.art, b)).collect());
        self.go(Mode::Worlds);
    }

    fn worlds(&mut self) {
        Ui::shade(0.55);
        match self.picker.show(&self.ui, "choose a world", Some("back")) {
            Some(Pick::Back) => self.go(Mode::Title),
            Some(Pick::Card(i)) => {
                if let Ok(lv) = &self.books[i].level {
                    self.room = Room::open(lv.clone(), &mut self.screen);
                    self.walked = 0.0;
                    self.go(Mode::Playing);
                }
            }
            None => {}
        }
    }

    fn settings(&mut self, paused: bool) {
        let rows = self.set.rows();
        let chosen = self.menu("settings", &rows);
        let leave = self.ui.nav.back || chosen.is_some_and(|(i, way)| !self.set.turn(i, way));
        if leave {
            self.go(if paused { Mode::Paused } else { Mode::Title });
        }
    }

    fn pause(&mut self) {
        let items = ["carry on", "start again", "settings", "other worlds", "title"].map(String::from);
        let name = self.room.lv.name.clone();
        match self.menu(&name, &items) {
            Some((0, _)) => self.mode = Mode::Playing,
            Some((1, _)) => {
                self.room.play = Play::new(&self.room.lv);
                self.go(Mode::Playing);
            }
            Some((2, _)) => self.go(Mode::Settings { paused: true }),
            Some((3, _)) => self.choose_world(),
            Some(_) => self.go(Mode::Title),
            None if self.ui.nav.back => self.mode = Mode::Playing,
            None => {}
        }
    }

    fn menu(&mut self, heading: &str, items: &[String]) -> Option<(usize, i32)> {
        Ui::shade(0.55);
        let (u, x) = (Ui::unit(), screen_width() / 2.0);
        let top = (screen_height() - (items.len() as f32 * 25.0 + 50.0) * u) / 2.0;
        self.ui.centred(heading, x, top + 28.0 * u, 34.0 * u, pal::LIGHT);
        draw_rectangle(x - 40.0 * u, top + 38.0 * u, 80.0 * u, u, color(pal::GOLD[1]));
        self.ui.list(items, &mut self.row, x, top + 50.0 * u)
    }

    /// The controls, until the player has found their feet.
    fn hint(&self) {
        let text = "arrows to walk    space to jump, hold to jump higher    down + space to drop    esc for the menu";
        let (u, a) = (Ui::unit(), (2.0 - self.walked).clamp(0.0, 1.0));
        let size = (15.0 * u).min(screen_width() / 32.0);
        if self.set.hints && a > 0.0 && screen_width() > 560.0 {
            let tint = |c| art::color::fade(c, (a * 255.0) as u8);
            self.ui.centred(text, screen_width() / 2.0, screen_height() - 10.0 * u, size, tint(pal::LIGHT));
        }
    }
}
