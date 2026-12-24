//! Drawings in dark ink on a transparent background: signs, formulas, diagrams.
//! They were made for white paper and are lost on a dark page, so the ink gets
//! light. Photos and pictures in several colours stay as they are.

use crate::adapt::lit;
use std::{borrow::Cow, collections::HashMap, io::Cursor};

/// More pixels than this are a page of a book, and take long on a phone.
const MOST: usize = 4 << 20;

struct Picture {
    width: usize,
    height: usize,
    /// Red, green, blue and opacity of every pixel.
    rgba: Vec<u8>,
}

/// A picture for the dark theme. What is not a dark drawing comes back unchanged.
/// A redrawn GIF becomes a PNG: browsers look at the contents, not at the name.
pub fn light(data: &[u8]) -> Cow<'_, [u8]> {
    let read = if data.starts_with(b"\x89PNG") {
        png(data)
    } else if data.starts_with(b"GIF8") {
        gif(data)
    } else {
        None
    };
    match read.filter(dark_drawing).and_then(redraw) {
        Some(new) => new.into(),
        None => data.into(),
    }
}

fn sane(width: usize, height: usize) -> Option<usize> {
    width.checked_mul(height).filter(|n| (1..=MOST).contains(n))
}

fn png(data: &[u8]) -> Option<Picture> {
    let mut decoder = png::Decoder::new(Cursor::new(data));
    decoder.set_transformations(png::Transformations::normalize_to_color8() | png::Transformations::ALPHA);
    let mut reader = decoder.read_info().ok()?;
    let info = reader.info();
    let (width, height) = (info.width as usize, info.height as usize);
    // Only the first picture of an animation would be left. Without
    // transparency it is no drawing on a clear background, and need not be read.
    let clear = info.trns.is_some() || matches!(info.color_type, png::ColorType::Rgba | png::ColorType::GrayscaleAlpha);
    if info.animation_control.is_some() || !clear {
        return None;
    }
    sane(width, height)?;
    let mut rgba = vec![0; reader.output_buffer_size()?];
    let out = reader.next_frame(&mut rgba).ok()?;
    rgba.truncate(out.buffer_size());
    match out.color_type {
        png::ColorType::Rgba => {}
        png::ColorType::GrayscaleAlpha => rgba = rgba.chunks_exact(2).flat_map(|p| [p[0], p[0], p[0], p[1]]).collect(),
        _ => return None,
    }
    Some(Picture { width, height, rgba })
}

fn gif(data: &[u8]) -> Option<Picture> {
    let mut options = gif::DecodeOptions::new();
    options.set_color_output(gif::ColorOutput::RGBA);
    let mut decoder = options.read_info(data).ok()?;
    let (width, height) = (decoder.width() as usize, decoder.height() as usize);
    let mut rgba = vec![0; sane(width, height)? * 4];
    {
        let frame = decoder.read_next_frame().ok()??;
        let (left, top, wide) = (frame.left as usize, frame.top as usize, frame.width as usize);
        if wide == 0 || left + wide > width || top + frame.height as usize > height {
            return None;
        }
        for (y, row) in frame.buffer.chunks_exact(wide * 4).enumerate() {
            let at = ((top + y) * width + left) * 4;
            rgba[at..at + row.len()].copy_from_slice(row);
        }
    }
    // An animation stays as it is.
    matches!(decoder.next_frame_info(), Ok(None)).then_some(Picture { width, height, rgba })
}

/// How much light a colour gives, from 0 to 1, as contrast is counted.
fn luminance(p: &[u8]) -> f32 {
    let linear = |c: u8| (c as f32 / 255.0).powf(2.2);
    0.2126 * linear(p[0]) + 0.7152 * linear(p[1]) + 0.0722 * linear(p[2])
}

fn dark_drawing(p: &Picture) -> bool {
    let clear = |x: usize, y: usize| p.rgba[(y * p.width + x) * 4 + 3] < 26;
    let beside_clear = |x: usize, y: usize| {
        (y.saturating_sub(1)..=(y + 1).min(p.height - 1)).any(|b| (x.saturating_sub(1)..=(x + 1).min(p.width - 1)).any(|a| clear(a, b)))
    };
    let (mut empty, mut dark, mut pale, mut all) = (0, 0u64, 0u64, 0u64);
    let mut inks: HashMap<[u8; 3], u64> = HashMap::new();
    for (i, c) in p.rgba.chunks_exact(4).enumerate() {
        let (x, y) = (i % p.width, i / p.width);
        if clear(x, y) {
            empty += 1;
            continue;
        }
        let (much, seen) = (c[3] as u64, luminance(c));
        if seen > 0.35 {
            // Edges smoothed for white paper are not a part of the drawing.
            if beside_clear(x, y) {
                continue;
            }
            pale += much;
        } else if seen < 0.12 {
            dark += much;
            *inks.entry([c[0] >> 3, c[1] >> 3, c[2] >> 3]).or_default() += much;
        }
        all += much;
    }
    // Ink is of a few colours, while things on photos have many shades.
    let mut inks: Vec<u64> = inks.into_values().collect();
    inks.sort_unstable_by(|a, b| b.cmp(a));
    let main: u64 = inks.iter().take(4).sum();
    // Rounded corners of a photo are less than this.
    empty * 100 >= p.width * p.height * 15 && dark > 0 && dark * 2 >= all && pale * 20 <= all && main * 2 >= dark
}

fn redraw(mut p: Picture) -> Option<Vec<u8>> {
    let mut known: HashMap<[u8; 3], [u8; 3]> = HashMap::new();
    for c in p.rgba.chunks_exact_mut(4).filter(|c| c[3] > 0) {
        let old = [c[0], c[1], c[2]];
        c[..3].copy_from_slice(known.entry(old).or_insert_with(|| lit(old)));
    }
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, p.width as u32, p.height as u32);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(png::Compression::Fast);
    let mut writer = encoder.write_header().ok()?;
    writer.write_image_data(&p.rgba).ok()?;
    writer.finish().ok()?;
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    const N: usize = 24;

    fn encoded(color: impl Fn(usize, usize) -> [u8; 4]) -> Vec<u8> {
        let rgba: Vec<u8> = (0..N * N).flat_map(|i| color(i % N, i / N)).collect();
        let mut out = Vec::new();
        let mut e = png::Encoder::new(&mut out, N as u32, N as u32);
        e.set_color(png::ColorType::Rgba);
        e.write_header().unwrap().write_image_data(&rgba).unwrap();
        out
    }
    fn at(data: &[u8], x: usize, y: usize) -> [u8; 4] {
        png(data).unwrap().rgba[(y * N + x) * 4..][..4].try_into().unwrap()
    }
    fn inside(x: usize, y: usize) -> bool {
        (6..18).contains(&x) && (6..18).contains(&y)
    }

    #[test]
    fn dark_ink_gets_light() {
        let black = encoded(|x, y| if inside(x, y) { [0, 0, 0, 200] } else { [0; 4] });
        let new = light(&black);
        assert_eq!(at(&new, 0, 0)[3], 0);
        assert_eq!(at(&new, 10, 10), [0xde, 0xde, 0xde, 200]);

        // Navy stays blue. The pale edge, smoothed for paper, gets dark.
        let navy = encoded(|x, y| match inside(x, y) {
            true if x == 6 => [240, 240, 240, 255],
            true => [0, 0, 128, 255],
            _ => [0; 4],
        });
        let new = light(&navy);
        let [r, _, b, _] = at(&new, 10, 10);
        assert!(b > 200 && b > r, "{r} {b}");
        assert!(at(&new, 6, 10)[0] < 80);
    }

    #[test]
    fn other_pictures_stay() {
        let same = |data: Vec<u8>| assert!(matches!(light(&data), Cow::Borrowed(_)));
        // On paper of its own.
        same(encoded(|x, y| if inside(x, y) { [0, 0, 0, 255] } else { [255; 4] }));
        // In a bright colour.
        same(encoded(|x, y| if inside(x, y) { [230, 40, 30, 255] } else { [0; 4] }));
        // White on black.
        same(encoded(|x, y| if !inside(x, y) { [0; 4] } else if (10..14).contains(&x) { [255; 4] } else { [0, 0, 0, 255] }));
        // Dark, but with many shades.
        same(encoded(|x, y| if inside(x, y) { [(x * 5) as u8, (y * 5) as u8, ((x * y) % 90) as u8, 255] } else { [0; 4] }));
        // Broken.
        same(encoded(|_, _| [0; 4])[..60].to_vec());
        same(b"GIF89a".to_vec());
    }

    #[test]
    fn gifs() {
        let make = |frames: usize| {
            let mut out = Vec::new();
            let mut e = gif::Encoder::new(&mut out, N as u16, N as u16, &[255, 255, 255, 0, 0, 0]).unwrap();
            for _ in 0..frames {
                let pixels: Vec<u8> = (0..N * N).map(|i| inside(i % N, i / N) as u8).collect();
                e.write_frame(&gif::Frame { width: N as u16, height: N as u16, transparent: Some(0), buffer: pixels.into(), ..Default::default() }).unwrap();
            }
            drop(e);
            out
        };
        let new = light(&make(1)).into_owned();
        assert_eq!((at(&new, 10, 10), at(&new, 0, 0)[3]), ([0xde, 0xde, 0xde, 255], 0));
        assert!(light(&make(2)).starts_with(b"GIF"));
    }
}
