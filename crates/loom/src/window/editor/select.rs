//! What can be done with whatever is chosen: move, copy, turn, take away.

use super::{Chosen, Editor, Tool};
use world::{Clip, Cmd, Entity, Tag};

impl Editor {
    /// The things chosen, whichever way they were.
    pub fn things(&self) -> Vec<Entity> {
        let all = self.lv.entities.iter();
        match &self.chosen {
            Chosen::Nothing => vec![],
            Chosen::Things(cells) => all.filter(|e| cells.contains(&(e.x, e.y))).copied().collect(),
            Chosen::Area([x, y, w, h]) => {
                all.filter(|e| (*x..x + w).contains(&e.x) && (*y..y + h).contains(&e.y)).copied().collect()
            }
        }
    }

    /// Forgets anything chosen that is no longer there.
    pub fn settle(&mut self) {
        if let Chosen::Things(cells) = &mut self.chosen {
            cells.retain(|&(x, y)| self.lv.at(x, y).is_some());
            if cells.is_empty() {
                self.chosen = Chosen::Nothing;
            }
        }
    }

    /// What is chosen as a piece that can be put down, and its corner.
    pub fn lift(&self) -> Option<(Clip, (i32, i32))> {
        match &self.chosen {
            Chosen::Nothing => None,
            Chosen::Area(area) => Some((Clip::area(&self.lv, *area), (area[0], area[1]))),
            Chosen::Things(cells) => {
                let corner = (cells.iter().map(|c| c.0).min()?, cells.iter().map(|c| c.1).min()?);
                Some((Clip::things(&self.lv, cells), corner))
            }
        }
    }

    /// Puts a piece down and chooses it. The caller has marked the history.
    pub fn put(&mut self, clip: &Clip, (x, y): (i32, i32)) {
        let tiles = Clip { things: vec![], ..clip.clone() };
        for cmd in tiles.put(&self.lv, x, y) {
            self.apply(cmd);
        }
        // One by one, so that each letter used is seen by the next.
        for &e in &clip.things {
            let one = Clip { tiles: None, things: vec![e], ..tiles.clone() };
            for cmd in one.put(&self.lv, x, y) {
                self.apply(cmd);
            }
        }
        self.chosen = match clip.tiles {
            Some(_) => Chosen::Area([x, y, clip.w, clip.h]),
            None => Chosen::Things(clip.things.iter().map(|e| (e.x + x, e.y + y)).collect()),
        };
        self.settle();
    }

    fn take_away(&mut self) {
        match self.chosen.clone() {
            Chosen::Nothing => {}
            Chosen::Area(area) => {
                self.apply(Cmd::Clear { area });
            }
            Chosen::Things(cells) => {
                for (x, y) in cells {
                    self.apply(Cmd::Remove { x, y });
                }
            }
        }
    }

    pub fn delete(&mut self) {
        self.mark();
        self.take_away();
        self.settle();
    }

    pub fn copy(&mut self) {
        if let Some((clip, _)) = self.lift() {
            self.message = match clip.tiles {
                Some(_) => format!("copied {} x {} tiles and {} things", clip.w, clip.h, clip.things.len()),
                None => format!("copied {}", count(clip.things.len())),
            };
            self.clip = Some(clip);
        }
    }

    pub fn cut(&mut self) {
        self.copy();
        self.delete();
    }

    /// Puts the last copy down around a cell.
    pub fn paste(&mut self, (x, y): (i32, i32)) {
        let Some(clip) = self.clip.clone() else { return };
        self.mark();
        self.tool = Tool::Select;
        self.put(&clip, (x - clip.w / 2, y - clip.h + 1));
    }

    /// A copy just beside what is chosen, which leaves the clipboard alone.
    pub fn duplicate(&mut self) {
        if let Some((clip, (x, y))) = self.lift() {
            self.mark();
            self.put(&clip, (x + clip.w.max(2), y));
        }
    }

    pub fn move_by(&mut self, dx: i32, dy: i32) {
        self.mark();
        if let Chosen::Things(cells) = &self.chosen {
            if let [(x, y)] = cells[..] {
                if self.apply(Cmd::Move { from: (x, y), to: (x + dx, y + dy) }) {
                    self.chosen = Chosen::Things(vec![(x + dx, y + dy)]);
                }
                return;
            }
        }
        if let Some((clip, (x, y))) = self.lift() {
            let fits = clip.things.iter().all(|e| self.lv.contains(e.x + x + dx, e.y + y + dy));
            if !fits {
                self.message = "that would push something out of the level".into();
                return;
            }
            self.take_away();
            self.put(&clip, (x + dx, y + dy));
        }
    }

    pub fn choose_all(&mut self) {
        self.tool = Tool::Select;
        self.chosen = Chosen::Area([0, 0, self.lv.w, self.lv.h]);
    }

    /// Makes every chosen thing that has a last word the next of its sort.
    pub fn turn(&mut self) {
        self.mark();
        for e in self.things() {
            let all = Tag::choices(e.kind);
            if let Some(i) = all.iter().position(|&t| t == e.tag) {
                self.apply(Cmd::Set { x: e.x, y: e.y, tag: all[(i + 1) % all.len()].to_string() });
            }
        }
    }
}

pub fn count(n: usize) -> String {
    if n == 1 {
        "1 thing".into()
    } else {
        format!("{n} things")
    }
}
