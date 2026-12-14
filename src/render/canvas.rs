use crate::game::entities::{KitColors, PlayerAppearance};
pub struct Canvas<'a> {
    frame: &'a mut [u8],
    width: u32,
    height: u32,
}

pub struct Sprite {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

impl Sprite {
    pub fn from_png_bytes(bytes: &[u8]) -> Self {
        let mut decoder = png::Decoder::new(bytes);
        decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::ALPHA);
        let mut reader = decoder.read_info().expect("PNG invalid");
        let mut buf = vec![0; reader.output_buffer_size()];
        let info = reader.next_frame(&mut buf).expect("Eroare la citirea PNG");
        buf.truncate(info.buffer_size());

        Self {
            width: info.width,
            height: info.height,
            pixels: buf,
        }
    }
}

pub struct PlayerPalette {
    pub kit: KitColors,
    pub appearance: PlayerAppearance,
}

impl PlayerPalette {
    pub fn new(kit: KitColors, appearance: PlayerAppearance) -> Self {
        Self { kit, appearance }
    }

    fn shade(base: [u8; 3], max_c: u8, min_c: u8) -> [u8; 4] {
        if min_c > 0 {
            let t = min_c as f32 / 255.0;
            [
                (base[0] as f32 + (255.0 - base[0] as f32) * t) as u8,
                (base[1] as f32 + (255.0 - base[1] as f32) * t) as u8,
                (base[2] as f32 + (255.0 - base[2] as f32) * t) as u8,
                255,
            ]
        } else {
            let f = max_c as f32 / 255.0;
            [
                (base[0] as f32 * f) as u8,
                (base[1] as f32 * f) as u8,
                (base[2] as f32 * f) as u8,
                255,
            ]
        }
    }

    pub fn map_color(&self, px: [u8; 4]) -> [u8; 4] {
        let [r, g, b, _] = px;
        if r > g && g == b {
            Self::shade(self.kit.jersey, r, g)
        } else if b > r && r == g {
            Self::shade(self.kit.shorts, b, r)
        } else if g > r && r == b {
            Self::shade(self.kit.socks, g, r)
        } else if r == g && r > b {
            Self::shade(self.appearance.skin, r, b)
        } else if r == b && r > g {
            Self::shade(self.appearance.hair, r, g)
        } else if g == b && g > r {
            Self::shade(self.appearance.boots, g, r)
        } else {
            px
        }
    }
}

impl<'a> Canvas<'a> {
    pub fn new(frame: &'a mut [u8], width: u32, height: u32) -> Self {
        Self { frame, width, height }
    }

    pub fn clear(&mut self, color: [u8; 4]) {
        for pixel in self.frame.chunks_exact_mut(4) {
            pixel.copy_from_slice(&color);
        }
    }

    pub fn put_pixel(&mut self, x: i32, y: i32, color: [u8; 4]) {
        if x >= 0 && x < self.width as i32 && y >= 0 && y < self.height as i32 {
            let idx = ((y as u32 * self.width + x as u32) * 4) as usize;
            self.frame[idx..idx + 4].copy_from_slice(&color);
        }
    }

    pub fn draw_line(&mut self, p0: (i32, i32), p1: (i32, i32), thickness: i32, color: [u8; 4]) {
        let (mut x0, mut y0) = p0;
        let (x1, y1) = p1;
        let dx = (x1 - x0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let dy = -(y1 - y0).abs();
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut err = dx + dy;
        let r = thickness / 2;

        loop {
            for oy in -r..=(thickness - r - 1) {
                for ox in -r..=(thickness - r - 1) {
                    self.put_pixel(x0 + ox, y0 + oy, color);
                }
            }
            if x0 == x1 && y0 == y1 {
                break;
            }
            let e2 = 2 * err;
            if e2 >= dy {
                err += dy;
                x0 += sx;
            }
            if e2 <= dx {
                err += dx;
                y0 += sy;
            }
        }
    }

    pub fn draw_circle(&mut self, center: (i32, i32), radius: i32, color: [u8; 4]) {
        let (cx, cy) = center;
        for dy in -radius..=radius {
            for dx in -radius..=radius {
                if dx * dx + dy * dy <= radius * radius {
                    self.put_pixel(cx + dx, cy + dy, color);
                }
            }
        }
    }

    pub fn draw_triangle(&mut self, center: (i32, i32), radius: i32, color: [u8; 4]) {
        if radius <= 0 {
            return;
        }

        let (cx, cy) = center;
        let r = radius as f32;
        let half_w = (r * 0.8660254).round() as i32;
        let half_h = (r * 0.5).round() as i32;

        let p0 = (cx, cy + radius);
        let p1 = (cx - half_w, cy - half_h);
        let p2 = (cx + half_w, cy - half_h);

        let min_x = p1.0.max(0);
        let max_x = p2.0.min(self.width as i32 - 1);
        let min_y = p1.1.max(0);
        let max_y = p0.1.min(self.height as i32 - 1);

        let edge = |a: (i32, i32), b: (i32, i32), c: (i32, i32)| -> i32 {
            (c.0 - a.0) * (b.1 - a.1) - (c.1 - a.1) * (b.0 - a.0)
        };

        for y in min_y..=max_y {
            for x in min_x..=max_x {
                let p = (x, y);
                let w0 = edge(p1, p2, p);
                let w1 = edge(p2, p0, p);
                let w2 = edge(p0, p1, p);

                if (w0 >= 0 && w1 >= 0 && w2 >= 0) || (w0 <= 0 && w1 <= 0 && w2 <= 0) {
                    self.put_pixel(x, y, color);
                }
            }
        }
    }

    pub fn draw_ellipse(&mut self, center: (i32, i32), rx: i32, ry: i32, color: [u8; 4]) {
        if rx <= 0 || ry <= 0 {
            return;
        }
        let (cx, cy) = center;
        let rx2 = (rx * rx) as f32;
        let ry2 = (ry * ry) as f32;
        for dy in -ry..=ry {
            for dx in -rx..=rx {
                let norm = (dx * dx) as f32 / rx2 + (dy * dy) as f32 / ry2;
                if norm <= 1.0 {
                    self.put_pixel(cx + dx, cy + dy, color);
                }
            }
        }
    }

    pub fn draw_rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: [u8; 4]) {
        for dx in 0..w {
            for dy in 0..h {
                self.put_pixel(x + dx, y + dy, color);
            }
        }
    }

    pub fn draw_sprite(
        &mut self,
        sprite: &Sprite,
        anchor_bottom: (i32, i32),
        scale: f32,
        flip_x: bool,
        palette: &PlayerPalette,
    ) {
        let dst_w = (sprite.width as f32 * scale).round() as i32;
        let dst_h = (sprite.height as f32 * scale).round() as i32;
        if dst_w <= 0 || dst_h <= 0 {
            return;
        }

        let start_x = anchor_bottom.0 - dst_w / 2;
        let start_y = anchor_bottom.1 - dst_h;

        for dy in 0..dst_h {
            let src_y = ((dy as u32 * sprite.height) / dst_h as u32).min(sprite.height - 1);
            for dx in 0..dst_w {
                let mut src_x = ((dx as u32 * sprite.width) / dst_w as u32).min(sprite.width - 1);
                if flip_x {
                    src_x = sprite.width - 1 - src_x;
                }

                let idx = ((src_y * sprite.width + src_x) * 4) as usize;
                let a = sprite.pixels[idx + 3];
                if a == 0 {
                    continue;
                }

                let raw = [
                    sprite.pixels[idx],
                    sprite.pixels[idx + 1],
                    sprite.pixels[idx + 2],
                    a,
                ];
                self.put_pixel(start_x + dx, start_y + dy, palette.map_color(raw));
            }
        }
    }
}