use art::{
    scene::{Blit, Frame, Tex},
    Art, Id, Image, Terrain,
};
use macroquad::prelude::*;

pub fn color(c: [u8; 4]) -> Color {
    Color::from_rgba(c[0], c[1], c[2], c[3])
}

fn upload(img: &Image) -> Texture2D {
    let t = Texture2D::from_rgba8(img.w as u16, img.h as u16, &img.bytes());
    t.set_filter(FilterMode::Nearest);
    t
}

const VERTEX: &str = "#version 100
attribute vec3 position;
attribute vec2 texcoord;
varying vec2 uv;
uniform mat4 Model;
uniform mat4 Projection;
void main() {
    gl_Position = Projection * Model * vec4(position, 1);
    uv = texcoord;
}";

/// Blending wears away the canvas's own opacity, so it is ignored here.
/// Without this, smoke and sunbeams would darken instead of lighten.
const OPAQUE: &str = "#version 100
precision mediump float;
varying vec2 uv;
uniform sampler2D Texture;
void main() {
    gl_FragColor = vec4(texture2D(Texture, uv).rgb, 1.0);
}";

/// Draws scenes at game resolution, then enlarges them by whole pixels.
pub struct Screen {
    art: Vec<Texture2D>,
    /// Each with its version, and the caves behind it if it has any.
    chunks: Vec<(u32, Texture2D, Option<Texture2D>)>,
    shade: Option<Texture2D>,
    canvas: Option<RenderTarget>,
    opaque: Material,
}

impl Screen {
    pub fn new(art: &Art) -> Screen {
        let shader = ShaderSource::Glsl { vertex: VERTEX, fragment: OPAQUE };
        Screen {
            art: Id::ALL.iter().map(|&id| upload(art.get(id))).collect(),
            chunks: vec![],
            shade: None,
            canvas: None,
            opaque: load_material(shader, MaterialParams::default()).expect("the built-in shader compiles"),
        }
    }

    /// Uploads whichever terrain chunks changed since last time.
    pub fn sync(&mut self, terrain: &Terrain) {
        self.chunks.truncate(terrain.chunks.len());
        for (i, img) in terrain.chunks.iter().enumerate() {
            let version = terrain.version[i];
            if self.chunks.get(i).is_some_and(|c| c.0 == version) {
                continue;
            }
            let fresh = (version, upload(img), terrain.backs[i].as_ref().map(upload));
            match self.chunks.get_mut(i) {
                Some(old) => *old = fresh,
                None => self.chunks.push(fresh),
            }
        }
    }

    /// Forgets the terrain, for when a different level is loaded.
    pub fn forget(&mut self) {
        self.chunks.clear();
    }

    pub fn texture(&self, id: Id) -> &Texture2D {
        &self.art[id as usize]
    }

    /// The dark is different in every frame, so its texture is written over.
    fn darken(&mut self, img: &Image) {
        match &self.shade {
            Some(t) if t.size() == vec2(img.w as f32, img.h as f32) => {
                t.update_from_bytes(img.w as u32, img.h as u32, &img.bytes());
            }
            _ => self.shade = Some(upload(img)),
        }
    }

    /// Paints a `w` x `h` scene into the screen rectangle at (x, y).
    pub fn show(&mut self, frame: &Frame, w: i32, h: i32, x: f32, y: f32, scale: f32) {
        if let Some(img) = &frame.shade {
            self.darken(img);
        }
        let (fw, fh) = (w as f32, h as f32);
        if self.canvas.as_ref().map(|c| c.texture.size()) != Some(vec2(fw, fh)) {
            let c = render_target(w as u32, h as u32);
            c.texture.set_filter(FilterMode::Nearest);
            self.canvas = Some(c);
        }
        let canvas = self.canvas.clone().unwrap();
        let mut cam = Camera2D::from_display_rect(Rect::new(0.0, 0.0, fw, fh));
        cam.zoom.y = cam.zoom.y.abs();
        cam.render_target = Some(canvas.clone());
        set_camera(&cam);
        clear_background(color(frame.sky));
        for b in &frame.blits {
            self.blit(b);
        }
        set_default_camera();
        let dest_size = Some(vec2(fw * scale, fh * scale));
        gl_use_material(&self.opaque);
        draw_texture_ex(&canvas.texture, x, y, WHITE, DrawTextureParams { dest_size, ..Default::default() });
        gl_use_default_material();
    }

    fn blit(&self, b: &Blit) {
        let tex = match b.tex {
            Tex::Art(id) => self.texture(id),
            Tex::Chunk(i) => &self.chunks[i].1,
            Tex::Back(i) => self.chunks[i].2.as_ref().expect("only caves have backs"),
            Tex::Shade => self.shade.as_ref().expect("a frame that lays down the dark carries it"),
        };
        let [x, y, w, h] = b.src.map(|v| v as f32);
        let params = DrawTextureParams { source: Some(Rect::new(x, y, w, h)), flip_x: b.flip, ..Default::default() };
        draw_texture_ex(tex, b.x as f32, b.y as f32, Color::from_rgba(255, 255, 255, b.alpha), params);
    }
}
