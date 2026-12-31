use art::{
    color::hex,
    scene::{compose, Cast, View},
    soft, Art, Id, Image, Terrain,
};
use sim::{gas, Gas, Hero, Wisp};
use world::{Kind, Level, TILE};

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
    let doors: Vec<char> = lv.doors().map(|d| d.0).collect();
    let hero = lv.spawn().map(|(x, y)| Hero::at_cell(x, y));
    let view = View { x, y, w, h, time: picture_time(lv), calm: false, bright };
    let cast = Cast { hero: hero.as_ref(), wisps: &wisps, journey: None, open: &doors };
    soft::render(art, &terrain, &compose(art, &terrain, lv, view, cast), w, h)
}

/// A whole level by daylight, shrunk to `wide` pixels by averaging.
pub fn overview(art: &Art, lv: &Level, wide: i32) -> Image {
    let (w, h) = ((lv.w * TILE).min(8192), (lv.h * TILE).min(3072));
    let full = paint(art, lv, [0, (lv.h * TILE - h).max(0), w, h], true);
    let k = (w / wide).max(1);
    Image::from_fn(w / k, h / k, |x, y| {
        let mut sum = [0u32; 3];
        for i in 0..k * k {
            let c = full.get(x * k + i % k, y * k + i / k);
            (0..3).for_each(|j| sum[j] += c[j] as u32);
        }
        let [r, g, b] = sum.map(|s| (s / (k * k) as u32) as u8);
        [r, g, b, 255]
    })
}

pub fn level(lv: &Level, area: Option<[i32; 4]>, grid: bool, out: &str) -> Result<(), String> {
    let [x, y, w, h] = area.unwrap_or([0, 0, lv.w, lv.h]).map(|v| v.saturating_mul(TILE));
    if w > 8192 || h > 8192 {
        return Err("that is too large for one picture; give an area of at most 512 x 512 tiles".into());
    }
    let mut img = paint(&Art::paint(), lv, [x, y, w, h], false);
    if grid {
        rule(&mut img, x / TILE, y / TILE);
    }
    // Small areas are enlarged so that details can be judged.
    let zoom = (1280 / w.max(1)).clamp(1, 4);
    write(out, &soft::zoom(&img, zoom))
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
