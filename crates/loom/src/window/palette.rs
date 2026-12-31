//! Everything that can be laid or placed, sorted by what it is for.

use super::{
    canvas::{picture_of, portrait},
    editor::{Editor, Tool},
    gui::{heading, label, wide, Look},
    BAR, LEFT, TOP,
};
use art::palette as pal;
use macroquad::prelude::*;
use stage::color;
use world::{Item, Kind, Power, Tag, Tile};

const ACROSS: usize = 4;
/// What can be placed, and what to say of it.
type Entry = (Kind, Tag, String);
const PLACES: [(Kind, &str); 5] = [
    (Kind::Spawn, "where a level starts when it is played alone"),
    (Kind::Campfire, "rest, mend, change what is carried. one in each room"),
    (Kind::Well, "the way out: jumped into, it leads to a waterfall elsewhere"),
    (Kind::Waterfall, "the way in: where a well comes out"),
    (Kind::Doorway, "the way out of a building, on the inside. give the building a letter and join the two"),
];
const ALIVE: [(Kind, &str); 6] = [
    (Kind::Scarecrow, "comes closer whenever the hero looks away, and strikes"),
    (Kind::Troll, "stone, until the pipes are played to him. give him 25 level tiles, 9 high"),
    (Kind::Elder, "a tree, until the pipes are played to it. give it 45 level tiles, 19 high"),
    (Kind::Leviathan, "sleeps under a bridge over deep water until the pipes are played. give it 36 tiles"),
    (Kind::Wisp, "a light that floats, and flees the hero"),
    (Kind::Vent, "marsh gas: it bubbles, then burns"),
];
const SCENERY: [Kind; 16] = [
    Kind::Oak,
    Kind::Birch,
    Kind::Bush,
    Kind::Mushroom,
    Kind::Fence,
    Kind::Lantern,
    Kind::Runestone,
    Kind::Cottage,
    Kind::Cypress,
    Kind::Reeds,
    Kind::Log,
    Kind::Hut,
    Kind::Spruce,
    Kind::Stavkirke,
    Kind::Stabbur,
    Kind::Longship,
];
const MORE: [Kind; 5] = [Kind::Cairn, Kind::Table, Kind::Shelf, Kind::Bed, Kind::Altar];
const TILES: [(Tile, &str, &str); 6] = [
    (Tile::Ground, "ground", "solid earth; grass grows on top by itself (1)"),
    (Tile::Plank, "plank", "stand on it, jump up through it, drop down through it (2)"),
    (Tile::Thorn, "thorn", "hurts, and sends the hero back to safe ground (3)"),
    (Tile::Water, "water", "drowns whoever cannot swim, if it is more than one tile deep (4)"),
    (Tile::Hollow, "hollow", "the inside of a cave: air, with earth behind it (6)"),
    (Tile::Air, "erase", "takes tiles away; the right button does the same (5)"),
];

/// Buttons shrink so that every one fits, however short the window.
fn high() -> f32 {
    let groups =
        [TILES.len(), PLACES.len(), ALIVE.len(), Item::ALL.len(), Power::ALL.len(), SCENERY.len() + MORE.len()];
    let rows: usize = groups.iter().map(|n| n.div_ceil(ACROSS)).sum();
    ((screen_height() - TOP - BAR - 22.0 * groups.len() as f32 - 6.0) / rows as f32).clamp(26.0, 62.0)
}

fn slot(i: usize, y: f32) -> Rect {
    let w = (LEFT - 14.0) / ACROSS as f32;
    Rect::new(8.0 + (i % ACROSS) as f32 * w, y + (i / ACROSS) as f32 * high(), w - 3.0, high() - 3.0)
}

pub fn show(ed: &mut Editor) {
    draw_rectangle(0.0, TOP, LEFT, screen_height() - TOP, color(pal::DEEP));
    draw_rectangle(LEFT - 1.0, TOP, 1.0, screen_height(), color(pal::BARK[2]));
    let mut y = heading("tiles", 9.0, TOP + 3.0);
    let laying = matches!(ed.tool, Tool::Brush | Tool::Box | Tool::Flood);
    for (i, (tile, name, tip)) in TILES.into_iter().enumerate() {
        let r = slot(i, y);
        if ed.gui.plate(r, Look::on(laying && ed.tile == tile), tip) && ed.play.is_none() {
            ed.hold_tile(tile);
        }
        swatch(tile, r);
        named(r, name);
    }
    y += TILES.len().div_ceil(ACROSS) as f32 * high() + 3.0;
    let plain = |(k, tip): (Kind, &str)| (k, Tag::None, tip.to_string());
    let (places, alive) = (PLACES.map(plain), ALIVE.map(plain));
    let once = "once it is found, every other one like it becomes a life";
    let items = Item::ALL.map(|i| (Kind::Item, Tag::Item(i), format!("the {}, to be found. {once}", i.name())));
    let ghosts = Power::ALL.map(|p| {
        let tip =
            format!("a grave whose ghost gives: {}. once it is taken in, its other graves become lives", p.name());
        (Kind::Grave, Tag::Ghost(p), tip)
    });
    let scenery = SCENERY.into_iter().chain(MORE).map(|k| (k, Tag::None, String::new()));
    let groups: [(&str, Vec<Entry>); 5] = [
        ("places", places.into()),
        ("what stirs", alive.into()),
        ("items", items.into()),
        ("ghosts", ghosts.into()),
        ("scenery", scenery.collect()),
    ];
    for (title, things) in groups {
        y = heading(title, 9.0, y);
        let rows = things.len().div_ceil(ACROSS);
        for (i, (kind, tag, tip)) in things.into_iter().enumerate() {
            entry(ed, slot(i, y), kind, tag, &tip);
        }
        y += rows as f32 * high() + 3.0;
    }
}

fn entry(ed: &mut Editor, r: Rect, kind: Kind, tag: Tag, tip: &str) {
    let on = ed.tool == Tool::Thing && ed.thing == (kind, tag);
    if ed.gui.plate(r, Look::on(on), tip) && ed.play.is_none() {
        (ed.thing, ed.tool) = ((kind, tag), Tool::Thing);
    }
    thumbnail(ed, kind, tag, Rect::new(r.x + 3.0, r.y + 3.0, r.w - 6.0, r.h - 17.0));
    let name = if tag == Tag::None { kind.name().to_string() } else { tag.to_string() };
    named(r, &name);
}

fn named(r: Rect, name: &str) {
    let size = if wide(name, 14.0) > r.w - 2.0 { 12.0 } else { 14.0 };
    label(name, r.x + (r.w - wide(name, size)) / 2.0, r.y + r.h - 4.0, size, pal::ROCK[4]);
}

/// A thing's picture, as large as fits without growing. Graves show who lies
/// in them.
pub fn thumbnail(ed: &Editor, kind: Kind, tag: Tag, r: Rect) {
    let (id, src) = if let Tag::Ghost(p) = tag { portrait(p) } else { picture_of(ed, kind, tag) };
    let fit = (r.w / src.w).min(r.h / src.h).min(1.0);
    let params =
        DrawTextureParams { source: Some(src), dest_size: Some(vec2(src.w, src.h) * fit), ..Default::default() };
    let (x, y) = (r.x + (r.w - src.w * fit) / 2.0, r.y + (r.h - src.h * fit) / 2.0);
    draw_texture_ex(ed.screen.texture(id), x, y, WHITE, params);
}

fn swatch(t: Tile, r: Rect) {
    // Drawn in a box 36 by 28, squeezed when buttons are short.
    let k = ((r.h - 20.0) / 30.0).min(1.0);
    let (x, y) = (r.x + r.w / 2.0 - 18.0, r.y + 4.0);
    let block = |dy: f32, h: f32, c| draw_rectangle(x, y + dy * k, 36.0, h * k, color(c));
    match t {
        Tile::Ground => {
            block(0.0, 28.0, pal::EARTH[3]);
            block(0.0, 9.0, pal::GRASS[3]);
            block(0.0, 4.0, pal::GRASS[5]);
        }
        Tile::Plank => {
            block(8.0, 9.0, pal::BARK[3]);
            block(8.0, 3.0, pal::BARK[5]);
        }
        Tile::Thorn => {
            for i in 0..4 {
                let px = x + i as f32 * 9.0;
                draw_triangle(
                    vec2(px, y + 28.0 * k),
                    vec2(px + 9.0, y + 28.0 * k),
                    vec2(px + 4.0, y + 6.0 * k),
                    color(pal::CLOAK[2]),
                );
            }
        }
        Tile::Water => {
            block(6.0, 22.0, pal::FALLS[0]);
            block(6.0, 8.0, pal::FALLS[1]);
            block(6.0, 2.0, pal::FALLS[4]);
        }
        Tile::Hollow => {
            block(0.0, 28.0, pal::EARTH[3]);
            block(6.0, 22.0, pal::DEEP);
        }
        Tile::Air => {
            draw_line(x + 8.0, y + 4.0 * k, x + 28.0, y + 24.0 * k, 4.0, color(pal::CLOAK[3]));
            draw_line(x + 28.0, y + 4.0 * k, x + 8.0, y + 24.0 * k, 4.0, color(pal::CLOAK[3]));
        }
    }
}
