//! The editor window: a list of levels, then a live view of one of them,
//! painted as the game paints it, with a palette beside and a status line below.

mod canvas;
mod editor;
mod palette;
mod shelf;
mod status;

use crate::cli;
use art::Art;
use editor::Editor;
use macroquad::prelude::*;
use shelf::Shelf;
use std::rc::Rc;

pub const PANEL: f32 = 176.0;
pub const BAR: f32 = 28.0;

/// Opens on the list of levels, or straight on one if given its path.
pub fn open(path: Option<&str>) -> Result<(), String> {
    let first = path.map(|p| cli::load(p).map(|lv| (p.to_string(), lv))).transpose()?;
    let conf = Conf {
        window_title: "Loom".into(),
        window_width: 1360,
        window_height: 800,
        high_dpi: true,
        ..Default::default()
    };
    macroquad::Window::from_config(conf, async move {
        prevent_quit();
        let art = Rc::new(Art::paint());
        let mut next = first;
        loop {
            let (path, lv) = match next.take() {
                Some(level) => level,
                None => match browse(&art).await {
                    Some(level) => level,
                    None => return,
                },
            };
            if edit(Editor::new(path, lv, art.clone())).await {
                return;
            }
        }
    });
    Ok(())
}

/// Waits for a level to be picked. Nothing means the window was closed.
async fn browse(art: &Art) -> Option<(String, world::Level)> {
    let mut shelf = Shelf::new(art);
    loop {
        if is_quit_requested() {
            return None;
        }
        let picked = shelf.show();
        next_frame().await;
        if picked.is_some() {
            return picked;
        }
    }
}

/// Edits one level. Returns true to quit, false to go back to the list.
async fn edit(mut ed: Editor) -> bool {
    loop {
        if is_quit_requested() && ed.may_leave() {
            return true;
        }
        if std::mem::take(&mut ed.leave) && ed.may_leave() {
            next_frame().await;
            return false;
        }
        ed.keys();
        canvas::mouse(&mut ed);
        canvas::draw(&mut ed);
        palette::show(&mut ed);
        status::show(&ed);
        next_frame().await;
    }
}
