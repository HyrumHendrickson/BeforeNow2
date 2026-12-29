//! The editor window: a list of levels, then a live view of one of them,
//! painted as the game paints it, with a palette beside and a status line below.

mod canvas;
mod editor;
mod map;
mod palette;
mod shelf;
mod status;

use crate::cli;
use art::Art;
use editor::{Editor, Leave};
use macroquad::prelude::*;
use map::{Go, RoomMap};
use shelf::{Choice, Shelf};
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
        let mut next = first.map_or(Next::List, |(path, lv)| Next::Edit(path, lv));
        loop {
            next = match next {
                Next::List => browse(&art).await,
                Next::Map => survey(&art).await,
                Next::Edit(path, lv) => edit(Editor::new(path, lv, art.clone())).await,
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

async fn edit(mut ed: Editor) -> Next {
    loop {
        if is_quit_requested() && ed.may_leave() {
            return Next::Quit;
        }
        if let Some(to) = ed.leave.take() {
            if ed.may_leave() {
                next_frame().await;
                return if to == Leave::Map { Next::Map } else { Next::List };
            }
        }
        ed.keys();
        canvas::mouse(&mut ed);
        canvas::draw(&mut ed);
        palette::show(&mut ed);
        status::show(&ed);
        next_frame().await;
    }
}
