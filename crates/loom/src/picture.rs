use art::{
    color::hex,
    palette as pal,
    scene::{compose, Cast, View},
    soft, Art, Id, Image, Terrain,
};
use sim::{gas, Gas, Hero, Wisp};
use world::{Biome, Cmd, Kind, Level, Tile, TILE};

fn write(path: &str, img: &Image) -> Result<(), String> {
    let fail = |e: &dyn std::fmt::Display| format!("{path}: {e}");
    let file = std::fs::File::create(path).map_err(|e| fail(&e))?;
    let mut png = png::Encoder::new(std::io::BufWriter::new(file), img.w as u32, img.h as u32);
    png.set_color(png::ColorType::Rgba);
    let mut w = png.write_header().map_err(|e| fail(&e))?;
    w.write_image_data(&img.bytes()).map_err(|e| fail(&e))
}

fn paint(art: &Art, lv: &Level, [x, y, w, h]: [i32; 4], bright: bool) -> Image {
    let terrain = Terrain::new(lv);
    let wisps = Wisp::all(lv);
    let ways: Vec<char> = lv.ways().map(|d| d.0).collect();
    let hero = lv.spawn().map(|(x, y)| Hero::at_cell(x, y));
    let view = View { x, y, w, h, time: picture_time(lv), calm: false, bright };
    let cast = Cast { hero: hero.as_ref(), wisps: &wisps, journey: None, open: &ways };
    soft::render(art, &terrain, &compose(art, &terrain, lv, view, cast), w, h)
}

/// A whole level by daylight, shrunk to `wide` pixels by averaging.
pub fn overview(art: &Art, lv: &Level, wide: i32) -> Image {
    let (w, h) = ((lv.w * TILE).min(8192), (lv.h * TILE).min(3072));
    let full = paint(art, lv, [0, (lv.h * TILE - h).max(0), w, h], true);
    full.shrunk((w / wide).max(1))
}

/// What to add to a picture that the game would not show.
#[derive(Clone, Copy, Default)]
pub struct How {
    pub grid: bool,
    /// Dark places as if by day.
    pub bright: bool,
}

pub fn level(lv: &Level, area: Option<[i32; 4]>, how: How, out: &str) -> Result<(), String> {
    let [x, y, w, h] = area.unwrap_or([0, 0, lv.w, lv.h]).map(|v| v.saturating_mul(TILE));
    if w > 8192 || h > 8192 {
        return Err("that is too large for one picture; give an area of at most 512 x 512 tiles".into());
    }
    let mut img = paint(&Art::paint(), lv, [x, y, w, h], how.bright);
    if how.grid {
        rule(&mut img, x / TILE, y / TILE);
    }
    // Small areas are enlarged so that details can be judged.
    let zoom = (1280 / w.max(1)).clamp(1, 4);
    write(out, &soft::zoom(&img, zoom))
}

/// What a kind of country looks like, on a scrap of level made for it.
pub fn background(art: &Art, biome: Biome) -> Image {
    let mut lv = Level::new("", 24, 16);
    lv.biome = biome;
    for line in ["fill ground 0 13 24 3", "fill ground 17 10 7 3"] {
        Cmd::parse(line).and_then(|c| c.apply(&mut lv)).expect("the scrap is sound");
    }
    paint(art, &lv, [40, 0, 200, 240], true).shrunk(2)
}

/// A pixel for every tile, and one for whatever stands there.
pub fn small(lv: &Level) -> Image {
    let sky = match lv.biome {
        Biome::Meadow => pal::SKY[5],
        Biome::Swamp => pal::GLOOM[7],
        Biome::Fjord => pal::NIGHT[4],
        Biome::Indoors => pal::EARTH[2],
    };
    let mut img = Image::from_fn(lv.w, lv.h, |x, y| match lv.get(x, y) {
        Tile::Air => sky,
        Tile::Hollow => pal::EARTH[1],
        Tile::Ground if !lv.solid(x, y - 1) => pal::GRASS[4],
        Tile::Ground => pal::EARTH[2],
        Tile::Plank => pal::BARK[4],
        Tile::Thorn => pal::CLOAK[3],
        Tile::Water => pal::FALLS[1],
    });
    for e in &lv.entities {
        let c = match e.kind {
            Kind::Spawn => pal::CLOAK[4],
            Kind::Campfire | Kind::Item => pal::GOLD[2],
            Kind::Grave => pal::WISP[2],
            Kind::Well | Kind::Waterfall => pal::FALLS[5],
            _ if e.letter().is_some() => pal::GOLD[1],
            _ => continue,
        };
        img.put(e.x, e.y, c);
        img.put(e.x, e.y - 1, c);
    }
    img
}

/// A moment worth painting: the first at which some marsh gas is burning.
fn picture_time(lv: &Level) -> f32 {
    let vents: Vec<i32> = lv.entities.iter().filter(|e| e.kind == Kind::Vent).map(|e| e.x).collect();
    let alight = |t: f32| vents.iter().any(|&x| matches!(gas(x, t), Gas::Burning(p) if p > 0.4));
    (4..200).map(|i| i as f32 * 0.5).find(|&t| alight(t)).unwrap_or(2.0)
}

/// Faint lines every tile, and strong ones every ten.
fn rule(img: &mut Image, tx: i32, ty: i32) {
    for y in 0..img.h {
        for x in 0..img.w {
            let (gx, gy) = (x % TILE == 0, y % TILE == 0);
            let ten = (gx && (tx + x / TILE) % 10 == 0) || (gy && (ty + y / TILE) % 10 == 0);
            if gx || gy {
                img.over(x, y, [255, 255, 255, if ten { 150 } else { 45 }]);
            }
        }
    }
}

/// Everything that is not a backdrop, packed in rows on a plain ground.
pub fn sprites(out: &str) -> Result<(), String> {
    const WIDE: i32 = 1320;
    let art = Art::paint();
    let (mut spots, mut x, mut y, mut row) = (vec![], 8, 8, 0);
    for id in Id::ALL.into_iter().filter(|&id| id.frame().is_some() || (art.get(id).w != 1024 && art.get(id).h < 600)) {
        let pic = art.get(id);
        if x + pic.w > WIDE {
            (x, y, row) = (8, y + row + 8, 0);
        }
        spots.push((pic, x, y));
        (x, row) = (x + pic.w + 8, row.max(pic.h));
    }
    let mut img = Image::from_fn(WIDE, y + row + 8, |_, _| hex(0x93b58c));
    spots.into_iter().for_each(|(pic, x, y)| img.stamp(pic, x, y));
    write(out, &img)
}
