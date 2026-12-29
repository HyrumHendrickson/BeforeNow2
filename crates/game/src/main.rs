//! The game window. Run with a level file to play it, or alone for the title.

// Released builds on Windows open the game alone, without a console behind it.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod room;
mod settings;

use app::App;
use macroquad::prelude::*;
use world::Level;

fn window() -> Conf {
    Conf {
        window_title: "Before Now 2".into(),
        window_width: 1280,
        window_height: 720,
        high_dpi: true,
        ..Default::default()
    }
}

fn given() -> Result<Option<(String, Level)>, String> {
    let Some(path) = std::env::args().nth(1) else { return Ok(None) };
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{path}: {e}"))?;
    let room = std::path::Path::new(&path).file_stem().unwrap_or_default().to_string_lossy().into_owned();
    Level::parse(&text).map(|lv| Some((room, lv))).map_err(|e| format!("{path}: {e}"))
}

#[macroquad::main(window)]
async fn main() {
    // A level that cannot be read is no reason not to play the others.
    let level = given().unwrap_or_else(|e| {
        eprintln!("{e}");
        None
    });
    let mut app = App::new(level);
    while !app.quit {
        app.frame();
        next_frame().await;
    }
}
