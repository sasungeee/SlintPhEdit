use ab_glyph::{Font, FontArc, ScaleFont, point};
use image::{Pixel, Rgba, RgbaImage as Pic, imageops};
use std::{process::Command, sync::OnceLock};
pub type P = (i32, i32);
pub type Ink = Rgba<u8>;
pub struct Stroke {
    pub tool: i32,
    pub a: P,
    pub last: P,
    pub ink: Ink,
    pub size: i32,
    pub filled: bool,
    pub text: String,
}
pub fn bounds(a: P, b: P) -> (u32, u32, u32, u32) {
    (
        a.0.min(b.0) as u32,
        a.1.min(b.1) as u32,
        a.0.abs_diff(b.0) + 1,
        a.1.abs_diff(b.1) + 1,
    )
}
fn dot(im: &mut Pic, p: P, d: i32, c: Ink, source: Option<&Pic>) {
    let r = d / 2;
    for y in (p.1 - r).max(0)..(p.1 - r + d).min(im.height() as i32) {
        for x in (p.0 - r).max(0)..(p.0 - r + d).min(im.width() as i32) {
            let off = 1 - d % 2;
            if (2 * (x - p.0) + off).pow(2) + (2 * (y - p.1) + off).pow(2) <= d * d {
                let pos = (x as u32, y as u32);
                if let Some(base) = source {
                    im[pos] = base[pos];
                    im[pos].blend(&c);
                } else {
                    im[pos] = c;
                }
            }
        }
    }
}
fn line(im: &mut Pic, a: P, b: P, d: i32, c: Ink, source: Option<&Pic>) {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let n = dx.abs().max(dy.abs()).max(1);
    for i in 0..=n {
        let t = i as f32 / n as f32;
        dot(
            im,
            (
                a.0 + (t * dx as f32).round() as i32,
                a.1 + (t * dy as f32).round() as i32,
            ),
            d,
            c,
            source,
        );
    }
}
fn font() -> Option<&'static FontArc> {
    static FONT: OnceLock<Option<FontArc>> = OnceLock::new();
    FONT.get_or_init(|| {
        let path = Command::new("fc-match")
            .args(["-f", "%{file}", "sans:bold"])
            .output()
            .ok()?;
        FontArc::try_from_vec(std::fs::read(String::from_utf8(path.stdout).ok()?).ok()?).ok()
    })
    .as_ref()
}
fn label(im: &mut Pic, p: P, s: &str, h: f32, c: Ink, center: bool) -> Result<(), String> {
    let font = font()
        .ok_or("No sans font found via fc-match")?
        .as_scaled(h);
    let width: f32 = s.chars().map(|ch| font.h_advance(font.glyph_id(ch))).sum();
    let mut x = p.0 as f32 - if center { width / 2. } else { 0. };
    let y = p.1 as f32 + font.ascent() - if center { h / 2. } else { 0. };
    for ch in s.chars() {
        let mut glyph = font.scaled_glyph(ch);
        glyph.position = point(x, y);
        x += font.h_advance(glyph.id);
        if let Some(g) = font.outline_glyph(glyph) {
            let origin = g.px_bounds().min;
            g.draw(|x, y, v| {
                if let Some(px) = im.get_pixel_mut_checked(
                    (origin.x as i32 + x as i32) as u32,
                    (origin.y as i32 + y as i32) as u32,
                ) {
                    let mut color = c;
                    color[3] = (v * c[3] as f32) as u8;
                    px.blend(&color);
                }
            });
        }
    }
    Ok(())
}
impl Stroke {
    pub fn paint(&mut self, im: &mut Pic, base: &Pic, b: P, end: bool) -> Result<(), String> {
        let a = self.a;
        let (x, y, w, h) = bounds(a, b);
        let d = self.size;
        let mut c = self.ink;
        if !matches!(self.tool, 1 | 2) {
            im.clone_from(base);
        }
        match self.tool {
            1 | 2 => {
                if self.tool == 2 {
                    c[3] = 90;
                }
                line(
                    im,
                    self.last,
                    b,
                    if self.tool == 2 { d * 4 } else { d },
                    c,
                    (self.tool == 2).then_some(base),
                );
            }
            3 | 4 => {
                line(im, a, b, d, c, None);
                if self.tool == 4 {
                    let (dx, dy) = ((a.0 - b.0) as f32, (a.1 - b.1) as f32);
                    let angle = dy.atan2(dx);
                    let len = (d as f32 * 4. + 6.).min(dx.hypot(dy) * 0.55);
                    for t in [angle - 0.5, angle + 0.5] {
                        line(
                            im,
                            b,
                            (b.0 + (len * t.cos()) as i32, b.1 + (len * t.sin()) as i32),
                            d,
                            c,
                            None,
                        );
                    }
                }
            }
            6 => {
                let (rx, ry) = (w as f32 / 2., h as f32 / 2.);
                for j in 0..h {
                    for i in 0..w {
                        let (u, v) = (i as f32 + 0.5 - rx, j as f32 + 0.5 - ry);
                        let inside = |r: f32, s: f32| {
                            r > 0. && s > 0. && (u / r).powi(2) + (v / s).powi(2) <= 1.
                        };
                        if inside(rx, ry) && (self.filled || !inside(rx - d as f32, ry - d as f32))
                        {
                            im[(x + i, y + j)] = c;
                        }
                    }
                }
            }
            7 => {
                if self.text.is_empty() {
                    return Err("Enter text, then click the canvas".into());
                }
                label(im, b, &self.text, (12 + 4 * d) as f32, c, false)?;
            }
            8 => {
                let diameter = (20 + 6 * d).max(self.text.len() as i32 * (8 + 2 * d));
                dot(im, b, diameter, c, None);
                let contrast = if 299 * c[0] as u32 + 587 * c[1] as u32 + 114 * c[2] as u32 > 128000
                {
                    0
                } else {
                    255
                };
                label(
                    im,
                    b,
                    &self.text,
                    diameter as f32 / (1.4 + 0.32 * self.text.len() as f32),
                    Rgba([contrast, contrast, contrast, 255]),
                    true,
                )?;
            }
            9..=11 if end => {
                let area = imageops::crop_imm(base, x, y, w, h).to_image();
                if self.tool == 11 {
                    *im = area;
                } else {
                    let result = if self.tool == 9 {
                        imageops::fast_blur(&area, d as f32 * 2.)
                    } else {
                        let block = d as u32 * 4;
                        let small = imageops::resize(
                            &area,
                            w.div_ceil(block),
                            h.div_ceil(block),
                            imageops::FilterType::Triangle,
                        );
                        imageops::resize(&small, w, h, imageops::FilterType::Nearest)
                    };
                    imageops::replace(im, &result, x.into(), y.into());
                }
            }
            _ => {
                let edge = if self.tool == 5 { d as u32 } else { 1 };
                for j in 0..h {
                    let row = (y + j) * im.width() + x;
                    let mut fill = |offset: u32, len: u32| {
                        let start = (row + offset) as usize * 4;
                        for px in im.as_mut()[start..start + len as usize * 4]
                            .as_chunks_mut::<4>()
                            .0
                        {
                            px.copy_from_slice(&c.0);
                        }
                    };
                    if (self.tool == 5 && self.filled) || j < edge || h - j <= edge || w <= 2 * edge
                    {
                        fill(0, w);
                    } else {
                        fill(0, edge);
                        fill(w - edge, edge);
                    }
                }
            }
        }
        self.last = b;
        Ok(())
    }
}
