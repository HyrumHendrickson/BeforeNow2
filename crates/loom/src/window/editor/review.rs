//! Looking a level over for mistakes. It plays thousands of jumps, so it is
//! done aside, on a thread of its own, and the window never waits for it.

use super::Editor;
use crate::report;
use macroquad::prelude::get_time;
use sim::{unreached, Reach};
use std::sync::mpsc::{channel, TryRecvError};
use world::{Issue, Powers};

pub struct Review {
    issues: Vec<Issue>,
    missed: Vec<(i32, i32, i32)>,
    gated: Vec<(i32, i32, i32)>,
}

impl Editor {
    /// Starts a look once there is a pause in the work, and takes up what the
    /// last one found.
    pub(super) fn look_over(&mut self) {
        if let Some(found) = &self.review {
            match found.try_recv() {
                Ok(r) => {
                    (self.issues, self.missed, self.gated) = (r.issues, r.missed, r.gated);
                    self.review = None;
                }
                Err(TryRecvError::Disconnected) => self.review = None,
                Err(TryRecvError::Empty) => {}
            }
        }
        let due = self.stale.is_some_and(|t| get_time() > t) && self.drag.is_none();
        if !due || self.review.is_some() {
            return;
        }
        self.stale = None;
        self.redraw_mini();
        let (tell, found) = channel();
        let lv = self.lv.clone();
        std::thread::spawn(move || {
            let missed = |powers| unreached(&lv, &Reach::from_spawn(&lv, powers));
            let r =
                Review { issues: report::check(&lv), missed: missed(Powers::EVERY), gated: missed(Powers::default()) };
            // If the level was closed meanwhile, nobody is there to hear.
            let _ = tell.send(r);
        });
        self.review = Some(found);
    }

    pub fn looking(&self) -> bool {
        self.review.is_some() || self.stale.is_some()
    }
}
