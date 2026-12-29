//! What people have built and left by the water.

use crate::color::{hex, step};
use crate::fjord::snowfall_on;
use crate::image::{Image, Rgba};
use crate::noise::{rnd, smooth, FAR};
use crate::palette::*;
use crate::shape::{curve, disc, fill, limb, Pt};

const LOGS: [Rgba; 6] = [hex(0x24180f), hex(0x4a3220), hex(0x74512f), hex(0x9c7341), hex(0xc39a5a), hex(0xe2c283)];

/// Round logs laid flat, with their ends crossing at the corners.
fn logs(img: &mut Image, x0: i32, x1: i32, top: i32, bottom: i32) {
    for y in top..bottom {
        let (log, p) = ((y - top) / 6, ((y - top) % 6) as f32 / 5.0);
        for x in x0 - 3..x1 + 3 {
            let stub = x < x0 || x >= x1;
            if stub && log % 2 == 0 {
                continue;
            }
            let grain = (smooth(x as f32 / 11.0, y as f32 * 0.9, FAR, 1200) - 0.5) * 0.3;
            let v = 0.94 - p * 0.72 - (x - x0) as f32 / (x1 - x0) as f32 * 0.22 + grain;
            let shade = 0.4 * (1.0 - (y - top) as f32 / 9.0).max(0.0);
            img.put(x, y, step(&LOGS, (v - shade).max(0.03)));
        }
    }
}

/// A storehouse on staddle stones, its loft wider than its foot, and snow
/// lying on a roof of turf.
pub fn stabbur() -> Image {
    let mut img = Image::new(116, 122);
    for x in [36, 58, 80] {
        limb(&mut img, (x as f32, 124.0), (x as f32, 107.0), 4.5, 3.2, &GNEISS, 1210 + x as u32);
        img.rect(x - 7, 104, 14, 3, GNEISS[4]);
        img.rect(x - 7, 106, 14, 1, GNEISS[1]);
    }
    logs(&mut img, 30, 86, 74, 104);
    for y in 82..104 {
        for x in 48..68 {
            let seam = (x - 48) % 5 == 0;
            img.put(x, y, step(&LOGS, if seam { 0.05 } else { 0.62 - (x - 48) as f32 / 60.0 }));
        }
    }
    img.rect(46, 80, 24, 2, LOGS[5]);
    img.rect(46, 80, 2, 24, LOGS[4]);
    img.rect(68, 80, 2, 24, LOGS[3]);
    disc(&mut img, 63.0, 93.0, 1.3, GOLD[2]);
    logs(&mut img, 20, 96, 44, 72);
    for x in 17..99 {
        img.rect(x, 71, 1, 4, step(&LOGS, 0.7 - (x - 17) as f32 / 200.0));
        img.put(x, 75, LOGS[0]);
    }
    // One warm window in the loft.
    img.rect(48, 50, 20, 17, LOGS[5]);
    for y in 52..65 {
        for x in 50..66 {
            let v = 1.05 - ((x - 58i32).pow(2) + (y - 59i32).pow(2)) as f32 / 110.0;
            img.put(x, y, step(&[hex(0xd9803a), hex(0xffb14e), hex(0xffd67a), hex(0xfff2bd)], v));
        }
    }
    img.rect(57, 52, 2, 13, LOGS[4]);
    img.rect(50, 58, 16, 1, LOGS[4]);
    turf_roof(&mut img);
    img.rect(40, 114, 26, 3, LOGS[4]);
    img.rect(40, 117, 26, 1, LOGS[0]);
    img.rect(36, 119, 34, 3, LOGS[3]);
    snowfall_on(&mut img, 5.0, 1211);
    img
}

fn turf_roof(img: &mut Image) {
    let shape: [Pt; 7] =
        [(58.0, 9.0), (84.0, 24.0), (110.0, 46.0), (105.0, 52.0), (58.0, 21.0), (11.0, 52.0), (6.0, 46.0)];
    // The gable behind the roof's edge.
    fill(img, &[(58.0, 16.0), (98.0, 46.0), (18.0, 46.0)], |x, _, u, v| {
        step(&LOGS, if x % 6 == 0 { 0.08 } else { 0.5 - u * 0.2 + v * 0.2 })
    });
    fill(img, &shape, |x, y, u, _| {
        let v = smooth(x as f32 / 3.0, y as f32 / 3.0, FAR, 1220);
        step(&[hex(0x243326), hex(0x3a4c2f), hex(0x5a6a3c), hex(0x86894f), hex(0xb0a765)], v * 0.9 + 0.2 - u * 0.3)
    });
    for x in 8..109 {
        let top = (0..60).find(|&y| img.get(x, y)[3] > 0).unwrap_or(50);
        for k in 0..(rnd(x, 0, 1221) * 6.0) as i32 {
            img.put(x, top - 1 - k, if k > 2 { hex(0xb0a765) } else { hex(0x6e7644) });
        }
    }
    for s in [-1.0, 1.0] {
        limb(img, (58.0 + s * 47.0, 53.0), (58.0, 22.0), 1.9, 1.9, &LOGS, 1222);
        limb(img, (58.0 - s * 1.0, 21.0), (58.0 + s * 8.0, 4.0), 1.6, 1.1, &LOGS, 1223);
    }
}

/// A longship drawn up for the winter, propped on its keel.
pub fn longship() -> Image {
    let mut img = Image::new(212, 126);
    // Mast and furled sail.
    limb(&mut img, (106.0, 92.0), (106.0, 6.0), 2.6, 1.8, &LOGS, 1230);
    limb(&mut img, (62.0, 24.0), (150.0, 21.0), 1.8, 1.8, &LOGS, 1231);
    for x in 64..149 {
        let belly = 5.0 + 3.0 * ((x as f32 - 64.0) * 0.21).sin().abs();
        let tie = (x - 64) % 15 < 2;
        for k in 0..belly as i32 {
            let v = 0.95 - k as f32 / belly * 0.7;
            let stripe = if (x / 8) % 2 == 0 {
                &[hex(0x55606e), hex(0x8b98a2), hex(0xc4ccca)]
            } else {
                &[hex(0x7a5a2c), hex(0xb58a3e), hex(0xe0ba62)]
            };
            img.put(x, 25 + k - (x - 64) / 30, if tie { LOGS[1] } else { step(stripe, v) });
        }
    }
    let hull = curve(&[
        (14.0, 40.0),
        (20.0, 62.0),
        (44.0, 78.0),
        (106.0, 86.0),
        (168.0, 78.0),
        (192.0, 60.0),
        (199.0, 36.0),
        (202.0, 62.0),
        (184.0, 96.0),
        (150.0, 113.0),
        (106.0, 117.0),
        (62.0, 113.0),
        (28.0, 96.0),
        (11.0, 64.0),
    ]);
    fill(&mut img, &hull, |x, y, u, v| {
        // Strakes follow the sheer of the hull.
        let sheer = y as f32 + ((x as f32 - 106.0) / 92.0).powi(2) * 26.0;
        let strake = (sheer / 6.0) as i32;
        let lap = sheer % 6.0 > 4.8;
        let rivet = (x + strake * 5) % 13 == 0 && (2.0..3.0).contains(&(sheer % 6.0));
        let grain = (smooth(x as f32 / 13.0, sheer * 0.8, FAR, 1232) - 0.5) * 0.24;
        step(
            &LOGS,
            if lap {
                0.08
            } else if rivet {
                0.95
            } else {
                0.86 - v * 0.52 - (u - 0.35).abs() * 0.28 + grain
            },
        )
    });
    // Stem and stern rise into a dragon's head and its curled tail.
    for p in [(199.0, 40.0), (200.0, 26.0), (195.0, 14.0), (201.0, 8.0)].windows(2) {
        limb(&mut img, p[0], p[1], 3.4, 2.8, &LOGS, 1233);
    }
    fill(
        &mut img,
        &curve(&[(195.0, 10.0), (199.0, 3.0), (206.0, 4.0), (211.0, 9.0), (208.0, 12.0), (202.0, 13.0)]),
        |_, _, u, v| step(&LOGS, 0.98 - v * 0.6 - u * 0.1),
    );
    img.rect(203, 6, 2, 2, GOLD[2]);
    img.rect(204, 11, 6, 1, LOGS[0]);
    for k in 0..46 {
        let a = 1.2 + k as f32 / 45.0 * 6.6;
        let r = 9.0 - k as f32 * 0.15;
        disc(&mut img, 17.0 + a.cos() * r, 30.0 + a.sin() * r, 1.9, step(&LOGS, 0.72 - 0.3 * (a.cos() * 0.5 + 0.5)));
    }
    shields(&mut img);
    for x in [58.0, 154.0] {
        limb(&mut img, (x - 9.0, 127.0), (x + 2.0, 104.0), 2.2, 1.8, &TAR, 1234);
        limb(&mut img, (x + 11.0, 127.0), (x + 3.0, 104.0), 2.2, 1.8, &TAR, 1235);
    }
    snowfall_on(&mut img, 4.5, 1236);
    // Rigging goes on last: rope is too thin to hold snow.
    for (a, b) in [((106.0, 9.0), (24.0, 66.0)), ((106.0, 9.0), (186.0, 66.0))] {
        for k in 0..90 {
            let t = k as f32 / 89.0;
            img.put((a.0 + (b.0 - a.0) * t) as i32, (a.1 + (b.1 - a.1) * t) as i32, LOGS[2]);
        }
    }
    img
}

fn shields(img: &mut Image) {
    let faces = [[hex(0x2b5a6e), hex(0xe4dcc0)], [hex(0xc08f38), hex(0x3a2c34)], [hex(0xd6d2bc), hex(0x2f6a62)]];
    for i in 0..9 {
        let x = 42.0 + i as f32 * 16.0;
        let y = 88.0 - ((x - 106.0) / 92.0).powi(2) * 20.0;
        let [a, b] = faces[i % 3];
        disc(img, x, y, 7.6, LOGS[0]);
        for py in (y - 7.0) as i32..=(y + 7.0) as i32 {
            for px in (x - 7.0) as i32..=(x + 7.0) as i32 {
                let (dx, dy) = (px as f32 + 0.5 - x, py as f32 + 0.5 - y);
                if dx * dx + dy * dy < 42.0 {
                    let quarter = (dx > 0.0) == (dy > 0.0);
                    let lit = 0.18 * (dx + dy) / 7.0;
                    img.put(px, py, crate::color::mix(if quarter { a } else { b }, NIGHT[1], (0.12 + lit).max(0.0)));
                }
            }
        }
        disc(img, x, y, 2.2, GNEISS[4]);
        img.put(x as i32 - 1, y as i32 - 1, GNEISS[5]);
    }
}
