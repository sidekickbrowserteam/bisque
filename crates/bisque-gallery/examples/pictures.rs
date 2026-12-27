//! Draws every page of the gallery and every popup of it to PNG files, dark and light, without a window or a graphics card:
//!
//! ```text
//! cargo run -p bisque-gallery --example pictures --profile fast -- FOLDER [part of a page's title]
//! ```
//!
//! `pictures.yml` does it on GitHub, and compares them with those of `main` (`examples/compare.rs`). egui paints triangles,
//! and they are filled here in the simplest way, the same on every machine.

#[path = "../tests/scenes/mod.rs"]
mod scenes;

use bisque_gallery::Page;
use egui::epaint::{ClippedPrimitive, Primitive, Vertex};
use egui::{Color32, ColorImage, Pos2, Vec2};
use scenes::{for_each, Stage, View};
use std::path::Path;

const SIZE: Vec2 = Vec2::new(1180.0, 1360.0);
/// More pixels than points, as on many a screen.
const SCALE: f32 = 1.5;

fn main() {
    let mut args = std::env::args().skip(1);
    let folder = args.next().expect("a folder for the pictures");
    let part = args.next().unwrap_or_default().to_lowercase();
    std::fs::create_dir_all(&folder).expect("the folder");
    let pages: Vec<_> = Page::ALL.into_iter().enumerate().filter(|(_, p)| p.title().to_lowercase().contains(&part)).collect();
    // Each page and theme by itself, on as many threads as there are.
    let jobs: Vec<_> = pages.iter().flat_map(|p| [(*p, true), (*p, false)]).collect();
    let (next, drawn) = (std::sync::atomic::AtomicUsize::new(0), std::sync::atomic::AtomicUsize::new(0));
    let threads = std::thread::available_parallelism().map_or(2, std::num::NonZero::get);
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| {
                while let Some(&((i, page), dark)) = jobs.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                    let view = View { size: SIZE, scale: SCALE, dark, locale: None };
                    for_each(page, view, |scene, h| {
                        let name = format!("{:02} {} {scene} {}", i + 1, page.title(), if dark { "dark" } else { "light" });
                        let name: String = name.to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
                        write(&Path::new(&folder).join(format!("{name}.png")), &picture(h));
                        drawn.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    });
                }
            });
        }
    });
    let drawn = drawn.into_inner();
    println!("{drawn} pictures in {folder}");
    assert!(drawn > 0, "no page is called that");
}

/// What the harness shows.
fn picture(h: &Stage) -> ColorImage {
    let font = h.ctx.fonts(|f| f.image());
    let [w, height] = [SIZE.x, SIZE.y].map(|s| (s * SCALE) as usize);
    let mut image = ColorImage::filled([w, height], Color32::BLACK);
    for ClippedPrimitive { clip_rect, primitive } in h.ctx.tessellate(h.output().shapes.clone(), SCALE) {
        let Primitive::Mesh(mesh) = primitive else { continue };
        let clip = [clip_rect.min.x, clip_rect.min.y, clip_rect.max.x, clip_rect.max.y].map(|v| (v * SCALE).round().max(0.0) as usize);
        let clip = [clip[0], clip[1], clip[2].min(w), clip[3].min(height)];
        for t in mesh.indices.as_chunks::<3>().0 {
            fill(&mut image, &font, clip, [t[0], t[1], t[2]].map(|i| mesh.vertices[i as usize]));
        }
    }
    image
}

/// Fills a triangle.
fn fill(image: &mut ColorImage, font: &ColorImage, clip: [usize; 4], mut v: [Vertex; 3]) {
    let side = |a: Pos2, b: Pos2, p: Pos2| f64::from(b.x - a.x) * f64::from(p.y - a.y) - f64::from(b.y - a.y) * f64::from(p.x - a.x);
    for v in &mut v {
        v.pos = (v.pos.to_vec2() * SCALE).to_pos2();
    }
    let mut area = side(v[0].pos, v[1].pos, v[2].pos);
    if area < 0.0 {
        v.swap(1, 2);
        area = -area;
    }
    if area == 0.0 {
        return;
    }
    let bounds = |f: fn(Pos2) -> f32| {
        let of = v.map(|v| f(v.pos));
        (of.iter().copied().fold(f32::MAX, f32::min).floor().max(0.0) as usize, of.iter().copied().fold(0.0, f32::max).ceil() as usize)
    };
    let ((left, right), (top, bottom)) = (bounds(|p| p.x), bounds(|p| p.y));
    // A pixel on an edge that two triangles share belongs to one of them.
    let own = |a: Pos2, b: Pos2| b.y < a.y || (b.y == a.y && b.x > a.x);
    for y in top.max(clip[1])..bottom.min(clip[3]) {
        for x in left.max(clip[0])..right.min(clip[2]) {
            let p = Pos2::new(x as f32 + 0.5, y as f32 + 0.5);
            let part = [(1, 2), (2, 0), (0, 1)].map(|(a, b)| (side(v[a].pos, v[b].pos, p), own(v[a].pos, v[b].pos)));
            if part.iter().any(|&(w, own)| w < 0.0 || (w == 0.0 && !own)) {
                continue;
            }
            let w = part.map(|(w, _)| (w / area) as f32);
            let color = (0..4).map(|c| (0..3).map(|i| w[i] * f32::from(v[i].color.to_array()[c])).sum::<f32>());
            let uv = (0..3).fold(Vec2::ZERO, |uv, i| uv + w[i] * v[i].uv.to_vec2());
            let ink = texel(font, uv);
            let mut c = [0.0; 4];
            for (c, (color, ink)) in c.iter_mut().zip(color.zip(ink)) {
                *c = color * ink / 255.0;
            }
            let at = &mut image[(x, y)];
            let below = at.to_array();
            let [r, g, b, _] = [0, 1, 2, 3].map(|i| (c[i] + f32::from(below[i]) * (1.0 - c[3] / 255.0)).round().clamp(0.0, 255.0) as u8);
            *at = Color32::from_rgb(r, g, b);
        }
    }
}

/// The colour at `uv`, between the four nearest pixels.
fn texel(font: &ColorImage, uv: Vec2) -> [f32; 4] {
    let [w, h] = font.resolution();
    let at = |v: f32, n: usize| (v * n as f32 - 0.5).clamp(0.0, n as f32 - 1.0);
    let (x, y) = (at(uv.x, w), at(uv.y, h));
    let (x0, y0) = (x as usize, y as usize);
    let (x1, y1) = ((x0 + 1).min(w - 1), (y0 + 1).min(h - 1));
    let (fx, fy) = (x.fract(), y.fract());
    let pixel = |x: usize, y: usize| font[(x, y)].to_array().map(f32::from);
    let four = [(pixel(x0, y0), (1.0 - fx) * (1.0 - fy)), (pixel(x1, y0), fx * (1.0 - fy)), (pixel(x0, y1), (1.0 - fx) * fy), (pixel(x1, y1), fx * fy)];
    [0, 1, 2, 3].map(|c| four.iter().map(|(p, part)| p[c] * part).sum())
}

fn write(path: &Path, image: &ColorImage) {
    let file = std::io::BufWriter::new(std::fs::File::create(path).expect("a new file"));
    let mut png = png::Encoder::new(file, image.width() as u32, image.height() as u32);
    png.set_color(png::ColorType::Rgb);
    let bytes: Vec<u8> = image.pixels().iter().flat_map(|p| [p.r(), p.g(), p.b()]).collect();
    png.write_header().expect("the header").write_image_data(&bytes).expect("the pixels");
}
