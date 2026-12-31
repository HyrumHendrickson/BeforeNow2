//! The editor window: a list of levels, then a live view of one of them,
//! painted as the game paints it, with tools above, a palette on the left,
//! what is selected on the right, and a status line below.

mod canvas;
mod editor;
mod gui;
mod help;
mod inspector;
mod map;
mod mouse;
mod overlay;
mod palette;
mod room;
mod shelf;
mod toolbar;

use crate::cli;
use art::Art;
use editor::{Editor, Leave};
use macroquad::prelude::*;
use map::{Go, RoomMap};
use shelf::{Choice, Shelf};
use std::rc::Rc;

/// The panels round the canvas.
pub const LEFT: f32 = 190.0;
pub const RIGHT: f32 = 236.0;
pub const TOP: f32 = 38.0;
pub const BAR: f32 = 26.0;

/// Opens on the list of levels, or straight on one if given its path.
pub fn open(path: Option<&str>) -> Result<(), String> {
    let first = path.map(|p| cli::load(p).map(|lv| (p.to_string(), lv))).transpose()?;
    let conf = Conf {
        window_title: "Loom".into(),
        window_width: 1440,
        window_height: 860,
        high_dpi: true,
        ..Default::default()
    };
    macroquad::Window::from_config(conf, async move {
        prevent_quit();
        let art = Rc::new(Art::paint());
        let mut next = first.map_or(Next::List, |(path, lv)| Next::Edit(path, lv));
        let mut clip = None;
        loop {
            next = match next {
                Next::List => browse(&art).await,
                Next::Map => survey(&art).await,
                Next::Edit(path, lv) => {
                    let mut ed = Editor::new(path, lv, art.clone());
                    // What was copied in one room can be pasted in the next.
                    ed.clip = clip.take();
                    let to = edit(&mut ed).await;
                    clip = ed.clip;
                    to
                }
                Next::Quit => return,
            };
        }
    });
    Ok(())
}

/// Which part of the window comes next.
enum Next {
    List,
    Map,
    Edit(String, world::Level),
    Quit,
}

async fn browse(art: &Art) -> Next {
    let mut shelf = Shelf::new(art);
    while !is_quit_requested() {
        let picked = shelf.show();
        next_frame().await;
        match picked {
            Some(Choice::Edit(path, lv)) => return Next::Edit(path, lv),
            Some(Choice::Map) => return Next::Map,
            None => {}
        }
    }
    Next::Quit
}

async fn survey(art: &Art) -> Next {
    let mut map = RoomMap::new(art);
    while !is_quit_requested() {
        let went = map.show();
        next_frame().await;
        match went {
            Some(Go::Back) => return Next::List,
            Some(Go::Edit(path, lv)) => return Next::Edit(path, lv),
            None => {}
        }
    }
    Next::Quit
}

async fn edit(ed: &mut Editor) -> Next {
    loop {
        if is_quit_requested() && ed.may_leave() {
            return Next::Quit;
        }
        if let Some(to) = ed.leave.take() {
            if ed.may_leave() {
                next_frame().await;
                return match to {
                    Leave::List => Next::List,
                    Leave::Map => Next::Map,
                    Leave::Room(path, lv) => Next::Edit(path, *lv),
                };
            }
        }
        ed.gui.asleep = ed.help;
        ed.keys();
        mouse::listen(ed);
        canvas::draw(ed);
        palette::show(ed);
        inspector::show(ed);
        toolbar::show(ed);
        toolbar::status(ed);
        help::show(ed);
        ed.gui.finish();
        next_frame().await;
    }
}
