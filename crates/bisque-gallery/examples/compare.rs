//! Compares two folders of pictures and says which changed, which are new and which are gone, as a table in Markdown:
//!
//! ```text
//! cargo run -p bisque-gallery --example compare --profile fast -- BEFORE AFTER CHANGED
//! ```
//!
//! For each changed picture a file in the folder CHANGED has the part that changed: before, after, and the changed
//! pixels in red.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::Path;

/// A step of a colour that no eye sees.
const SAME: u8 = 4;

struct Picture {
    width: usize,
    height: usize,
    /// Red, green and blue of each pixel.
    data: Vec<u8>,
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [before, after, out] = &args[..] else { panic!("compare BEFORE AFTER CHANGED") };
    std::fs::create_dir_all(out).expect("the folder");
    let (old, new) = (names(before), names(after));
    let mut rows = String::new();
    let mut changed = 0;
    for name in old.union(&new) {
        let what = match (old.contains(name), new.contains(name)) {
            (true, false) => "gone".to_owned(),
            (false, true) => "new".to_owned(),
            _ => match compare(&read(&Path::new(before).join(name)), &read(&Path::new(after).join(name))) {
                None => continue,
                Some((picture, pixels)) => {
                    write(&Path::new(out).join(name), &picture);
                    format!("{pixels} pixels changed")
                }
            },
        };
        changed += 1;
        _ = writeln!(rows, "| {} | {what} |", name.trim_end_matches(".png"));
    }
    println!("## Pictures: {changed} of {} are different from `main`\n", old.union(&new).count());
    if changed > 0 {
        println!("Look at each of them (artifact `changed`: before, after, and the changed pixels in red).\n\n| Picture | |\n|---|---|\n{rows}");
    }
}

fn names(folder: &str) -> BTreeSet<String> {
    let all = std::fs::read_dir(folder).expect("a folder of pictures");
    all.map(|f| f.expect("a file").file_name().to_string_lossy().into_owned()).filter(|n| n.ends_with(".png")).collect()
}

/// The part that is different, three times beside each other, and how many pixels are.
fn compare(a: &Picture, b: &Picture) -> Option<(Picture, usize)> {
    let (w, h) = (a.width.max(b.width), a.height.max(b.height));
    let at = |p: &Picture, x: usize, y: usize| {
        let i = (y * p.width + x) * 3;
        if x < p.width && y < p.height {
            [p.data[i], p.data[i + 1], p.data[i + 2]]
        } else {
            [255, 0, 255]
        }
    };
    let differs = |x: usize, y: usize| at(a, x, y).into_iter().zip(at(b, x, y)).any(|(a, b)| a.abs_diff(b) > SAME);
    let (mut pixels, mut left, mut top, mut right, mut bottom) = (0, w, h, 0, 0);
    for y in 0..h {
        for x in 0..w {
            if differs(x, y) {
                pixels += 1;
                (left, top, right, bottom) = (left.min(x), top.min(y), right.max(x + 1), bottom.max(y + 1));
            }
        }
    }
    if pixels == 0 {
        return None;
    }
    // Some of what is around it says where it is.
    let (left, top, right, bottom) = (left.saturating_sub(40), top.saturating_sub(40), (right + 40).min(w), (bottom + 40).min(h));
    let (part, gap) = (right - left, 8);
    let mut data = Vec::with_capacity((3 * part + 2 * gap) * (bottom - top) * 3);
    for y in top..bottom {
        for x in left..right {
            data.extend(at(a, x, y));
        }
        data.extend([255, 0, 255].repeat(gap));
        for x in left..right {
            data.extend(at(b, x, y));
        }
        data.extend([255, 0, 255].repeat(gap));
        for x in left..right {
            data.extend(if differs(x, y) { [255, 0, 0] } else { at(b, x, y).map(|v| v / 4 + 96) });
        }
    }
    Some((Picture { width: 3 * part + 2 * gap, height: bottom - top, data }, pixels))
}

fn read(path: &Path) -> Picture {
    let file = std::io::BufReader::new(std::fs::File::open(path).expect("the picture"));
    let mut png = png::Decoder::new(file).read_info().expect("a picture");
    let mut data = vec![0; png.output_buffer_size().expect("its size")];
    let info = png.next_frame(&mut data).expect("its pixels");
    assert_eq!((info.color_type, info.bit_depth), (png::ColorType::Rgb, png::BitDepth::Eight), "{}", path.display());
    data.truncate(info.buffer_size());
    Picture { width: info.width as usize, height: info.height as usize, data }
}

fn write(path: &Path, p: &Picture) {
    let file = std::io::BufWriter::new(std::fs::File::create(path).expect("a new file"));
    let mut png = png::Encoder::new(file, p.width as u32, p.height as u32);
    png.set_color(png::ColorType::Rgb);
    png.write_header().expect("the header").write_image_data(&p.data).expect("the pixels");
}
