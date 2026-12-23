// Copyright 2026 The ttf-parser-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes the test fonts and what ttf-parser 0.25.1 reads from them.
//!
//! `cargo run --release -- DIR` writes `DIR/fonts/NAME.ttf` (21 freely licensed fonts, two of them again with a
//! `kern` table added, and 10 damaged copies of each) and `DIR/expected/NAME.txt`, the crate's answers in the format of `dump` below. The port's test reads the
//! same fonts and writes the same lines.

use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use ttf_parser::{Face, GlyphId, OutlineBuilder};

/// How many damaged copies of each font.
const DAMAGED: usize = 10;

/// The code points whose glyphs are looked up.
fn code_points(damaged: bool) -> Vec<u32> {
    let mut v: Vec<u32> = (0..0x3000).collect();
    if !damaged {
        v.extend(0xE000..0xE200);
        v.extend(0xF000..0xF900);
        v.extend(0x1D400..0x1D800);
        v.extend(0x1F300..0x1FB00);
    }
    v.extend([0xFFFD, 0xFFFF, 0x10000, 0x10FFFF]);
    v
}

/// The outline as text: each point as the bits of its two `f32`.
struct Text(String);

impl OutlineBuilder for Text {
    fn move_to(&mut self, x: f32, y: f32) {
        write!(self.0, " M {} {}", x.to_bits(), y.to_bits()).unwrap();
    }
    fn line_to(&mut self, x: f32, y: f32) {
        write!(self.0, " L {} {}", x.to_bits(), y.to_bits()).unwrap();
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        write!(self.0, " Q {} {} {} {}", x1.to_bits(), y1.to_bits(), x.to_bits(), y.to_bits()).unwrap();
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        write!(
            self.0,
            " C {} {} {} {} {} {}",
            x1.to_bits(),
            y1.to_bits(),
            x2.to_bits(),
            y2.to_bits(),
            x.to_bits(),
            y.to_bits()
        )
        .unwrap();
    }
    fn close(&mut self) {
        self.0.push_str(" Z");
    }
}

fn opt<T: std::fmt::Display>(v: Option<T>) -> String {
    match v {
        Some(v) => v.to_string(),
        None => "-".to_string(),
    }
}

/// What the crate reads from one font, one fact per line.
fn dump(data: &[u8], damaged: bool) -> String {
    let mut o = String::new();
    let face = match Face::parse(data, 0) {
        Ok(f) => f,
        Err(e) => {
            writeln!(o, "error {:?}", e).unwrap();
            return o;
        }
    };
    let n = face.number_of_glyphs();
    writeln!(o, "glyphs {}", n).unwrap();
    writeln!(o, "units_per_em {}", face.units_per_em()).unwrap();
    let b = face.global_bounding_box();
    writeln!(o, "bbox {} {} {} {}", b.x_min, b.y_min, b.x_max, b.y_max).unwrap();
    writeln!(
        o,
        "lines {} {} {} {}",
        face.ascender(),
        face.descender(),
        face.height(),
        face.line_gap()
    )
    .unwrap();
    writeln!(
        o,
        "typographic {} {} {}",
        opt(face.typographic_ascender()),
        opt(face.typographic_descender()),
        opt(face.typographic_line_gap())
    )
    .unwrap();
    writeln!(o, "heights {} {}", opt(face.x_height()), opt(face.capital_height())).unwrap();
    for name in face.names() {
        let mut hex = String::new();
        for b in name.name {
            write!(hex, "{},", b).unwrap();
        }
        writeln!(
            o,
            "name {} {} {} {} {}",
            name.platform_id as u16, name.encoding_id, name.language_id, name.name_id, hex
        )
        .unwrap();
    }
    for c in code_points(damaged) {
        if let Some(ch) = char::from_u32(c) {
            if let Some(g) = face.glyph_index(ch) {
                writeln!(o, "cmap {} {}", c, g.0).unwrap();
            }
        }
    }
    let glyphs = if damaged { n.min(300) } else { n.min(3000) };
    for g in 0..glyphs {
        let id = GlyphId(g);
        writeln!(
            o,
            "metrics {} {} {}",
            g,
            opt(face.glyph_hor_advance(id)),
            opt(face.glyph_hor_side_bearing(id))
        )
        .unwrap();
        let mut t = Text(String::new());
        let r = face.outline_glyph(id, &mut t);
        let r = match r {
            Some(r) => format!("{} {} {} {}", r.x_min, r.y_min, r.x_max, r.y_max),
            None => "-".to_string(),
        };
        writeln!(o, "outline {} {} |{}", g, r, t.0).unwrap();
    }
    if let Some(kern) = face.tables().kern {
        for (i, st) in kern.subtables.into_iter().enumerate() {
            writeln!(o, "kern_table {} {} {}", i, st.horizontal, st.has_cross_stream).unwrap();
            let k = n.min(if damaged { 40 } else { 200 });
            for l in 0..k {
                for r in 0..k {
                    if let Some(v) = st.glyphs_kerning(GlyphId(l), GlyphId(r)) {
                        writeln!(o, "kern {} {} {} {}", i, l, r, v).unwrap();
                    }
                }
            }
        }
    }
    o
}

/// A small generator, so that the damaged fonts are the same on every machine.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }
}

/// The byte ranges of the tables that the font's directory names.
fn tables(data: &[u8]) -> Vec<(usize, usize)> {
    let mut v = Vec::new();
    if data.len() < 12 {
        return v;
    }
    let n = u16::from_be_bytes([data[4], data[5]]) as usize;
    for i in 0..n {
        let p = 12 + 16 * i;
        if p + 16 > data.len() {
            break;
        }
        let off = u32::from_be_bytes([data[p + 8], data[p + 9], data[p + 10], data[p + 11]]) as usize;
        let len = u32::from_be_bytes([data[p + 12], data[p + 13], data[p + 14], data[p + 15]]) as usize;
        if off < data.len() && len > 0 {
            v.push((off, (off + len).min(data.len())));
        }
    }
    v
}

/// A damaged copy: a few bytes changed in the directory, in one table, or anywhere; sometimes cut short.
fn damage(data: &[u8], rng: &mut Rng) -> Vec<u8> {
    let mut d = data.to_vec();
    let ranges = tables(data);
    let kind = rng.below(10);
    if kind == 0 {
        let cut = rng.below(d.len());
        d.truncate(cut);
        return d;
    }
    let changes = 1 + rng.below(8);
    for _ in 0..changes {
        let p = match kind {
            1 | 2 => rng.below(12 + 16 * ranges.len().max(1)),
            3..=7 if !ranges.is_empty() => {
                let (a, b) = ranges[rng.below(ranges.len())];
                // The start of a table holds its header and offsets, so hit it more often.
                if rng.below(2) == 0 {
                    a + rng.below((b - a).min(64))
                } else {
                    a + rng.below(b - a)
                }
            }
            _ => rng.below(d.len()),
        };
        if p < d.len() {
            d[p] = match rng.below(4) {
                0 => 0,
                1 => 0xFF,
                _ => rng.next() as u8,
            };
        }
    }
    d
}


fn be16(v: &mut Vec<u8>, x: u16) {
    v.extend_from_slice(&x.to_be_bytes());
}

fn be32(v: &mut Vec<u8>, x: u32) {
    v.extend_from_slice(&x.to_be_bytes());
}

/// The font with one more table, its directory sorted by tag again.
fn add_table(font: &[u8], tag: &[u8; 4], table: &[u8]) -> Vec<u8> {
    let n = u16::from_be_bytes([font[4], font[5]]) as usize;
    let mut tables: Vec<([u8; 4], Vec<u8>)> = (0..n)
        .map(|i| {
            let r = 12 + 16 * i;
            let tag = [font[r], font[r + 1], font[r + 2], font[r + 3]];
            let offset = u32::from_be_bytes([font[r + 8], font[r + 9], font[r + 10], font[r + 11]]) as usize;
            let length = u32::from_be_bytes([font[r + 12], font[r + 13], font[r + 14], font[r + 15]]) as usize;
            (tag, font[offset..offset + length].to_vec())
        })
        .collect();
    tables.push((*tag, table.to_vec()));
    tables.sort_by(|a, b| a.0.cmp(&b.0));
    let mut out = font[..4].to_vec();
    be16(&mut out, tables.len() as u16);
    out.extend_from_slice(&[0, 0, 0, 0, 0, 0]);
    let mut at = 12 + 16 * tables.len();
    for (tag, data) in &tables {
        out.extend_from_slice(tag);
        be32(&mut out, 0);
        be32(&mut out, at as u32);
        be32(&mut out, data.len() as u32);
        at += (data.len() + 3) / 4 * 4;
    }
    for (_, data) in &tables {
        out.extend_from_slice(data);
        while out.len() % 4 != 0 {
            out.push(0);
        }
    }
    out
}

/// Pairs of glyphs below 150, sorted, with values.
fn kern_pairs(rng: &mut Rng) -> Vec<(u16, u16, i16)> {
    let mut pairs: Vec<(u16, u16, i16)> = (0..300)
        .map(|_| ((rng.next() % 150) as u16, (rng.next() % 150) as u16, (rng.next() % 400) as i16 - 200))
        .collect();
    pairs.sort_by_key(|p| (p.0, p.1));
    pairs.dedup_by_key(|p| (p.0, p.1));
    pairs
}

fn pairs_body(v: &mut Vec<u8>, pairs: &[(u16, u16, i16)]) {
    be16(v, pairs.len() as u16);
    be16(v, 0);
    be16(v, 0);
    be16(v, 0);
    for &(l, r, x) in pairs {
        be16(v, l);
        be16(v, r);
        be16(v, x as u16);
    }
}

/// An OpenType `kern` table: a subtable of pairs and one of classes.
fn kern_opentype(rng: &mut Rng) -> Vec<u8> {
    let mut first = Vec::new();
    pairs_body(&mut first, &kern_pairs(rng));
    // Format 2: offsets from the start of the subtable, whose header takes 6 bytes.
    let (rows, cols, glyphs) = (5u16, 4u16, 150u16);
    let left_at = 14u16;
    let right_at = left_at + 4 + 2 * glyphs;
    let array_at = right_at + 4 + 2 * glyphs;
    let mut second = Vec::new();
    be16(&mut second, 2 * cols);
    be16(&mut second, left_at);
    be16(&mut second, right_at);
    be16(&mut second, array_at);
    be16(&mut second, 0);
    be16(&mut second, glyphs);
    for g in 0..glyphs {
        be16(&mut second, array_at + (g % rows) * 2 * cols);
    }
    be16(&mut second, 0);
    be16(&mut second, glyphs);
    for g in 0..glyphs {
        be16(&mut second, (g % cols) * 2);
    }
    for _ in 0..rows * cols {
        be16(&mut second, ((rng.next() % 400) as i16 - 200) as u16);
    }
    let mut t = Vec::new();
    be16(&mut t, 0);
    be16(&mut t, 2);
    for (format, body) in [(0u8, &first), (2u8, &second)] {
        be16(&mut t, 0);
        be16(&mut t, (6 + body.len()) as u16);
        t.push(format);
        t.push(1);
        t.extend_from_slice(body);
    }
    t
}

/// An Apple `kern` table: a subtable of pairs and one of format 3, a matrix of classes.
fn kern_apple(rng: &mut Rng) -> Vec<u8> {
    let mut first = Vec::new();
    pairs_body(&mut first, &kern_pairs(rng));
    let (values, rows, cols, glyphs) = (6u8, 5u8, 4u8, 150u16);
    let mut second = Vec::new();
    be16(&mut second, glyphs);
    second.extend_from_slice(&[values, rows, cols, 0]);
    for _ in 0..values {
        be16(&mut second, ((rng.next() % 400) as i16 - 200) as u16);
    }
    for g in 0..glyphs {
        second.push((g % rows as u16) as u8);
    }
    for g in 0..glyphs {
        second.push((g % cols as u16) as u8);
    }
    for _ in 0..rows as u16 * cols as u16 {
        second.push((rng.next() % values as u64) as u8);
    }
    let mut t = Vec::new();
    be32(&mut t, 0x0001_0000);
    be32(&mut t, 2);
    for (format, body) in [(0u8, &first), (3u8, &second)] {
        be32(&mut t, (8 + body.len()) as u32);
        t.push(0);
        t.push(format);
        be16(&mut t, 0);
        t.extend_from_slice(body);
    }
    t
}

fn main() {
    let dir = std::env::args().nth(1).unwrap_or_else(|| "build/fixtures".to_string());
    let dir = Path::new(&dir);
    fs::create_dir_all(dir.join("fonts")).unwrap();
    fs::create_dir_all(dir.join("expected")).unwrap();

    let names = [
        "LibertinusSerif-Regular",
        "LibertinusSerif-Bold",
        "LibertinusSerif-Italic",
        "LibertinusSerif-BoldItalic",
        "LibertinusSerif-Semibold",
        "LibertinusSerif-SemiboldItalic",
        "NewCMMath-Bold",
        "NewCMMath-Book",
        "NewCMMath-Regular",
        "NewCM10-Regular",
        "NewCM10-Bold",
        "NewCM10-Italic",
        "NewCM10-BoldItalic",
        "DejaVuSansMono-Bold",
        "DejaVuSansMono-BoldOblique",
        "DejaVuSansMono-Oblique",
        "DejaVuSansMono",
    ];
    let mut fonts: Vec<(String, Vec<u8>)> = Vec::new();
    for (name, data) in names.iter().zip(typst_assets::fonts()) {
        fonts.push((name.to_string(), data.to_vec()));
    }
    fonts.push(("Hack-Regular".to_string(), epaint_default_fonts::HACK_REGULAR.to_vec()));
    fonts.push(("NotoEmoji-Regular".to_string(), epaint_default_fonts::NOTO_EMOJI_REGULAR.to_vec()));
    fonts.push(("Ubuntu-Light".to_string(), epaint_default_fonts::UBUNTU_LIGHT.to_vec()));
    fonts.push(("emoji-icon-font".to_string(), epaint_default_fonts::EMOJI_ICON.to_vec()));

    let mut list = String::new();
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    // None of the fonts has a `kern` table, so two get one: OpenType's with formats 0 and 2, Apple's with 0 and 3.
    let ot = add_table(&fonts[16].1, b"kern", &kern_opentype(&mut rng));
    let apple = add_table(&fonts[17].1, b"kern", &kern_apple(&mut rng));
    fonts.push(("DejaVuSansMono-kern".to_string(), ot));
    fonts.push(("Hack-Regular-kern".to_string(), apple));
    let mut parsed = 0;
    for (name, data) in &fonts {
        let mut write = |file: String, bytes: &[u8], damaged: bool| {
            fs::write(dir.join("fonts").join(format!("{}.ttf", file)), bytes).unwrap();
            let text = dump(bytes, damaged);
            if !text.starts_with("error") {
                parsed += 1;
            }
            fs::write(dir.join("expected").join(format!("{}.txt", file)), text).unwrap();
            writeln!(list, "{} {}", file, if damaged { 1 } else { 0 }).unwrap();
        };
        write(name.clone(), data, false);
        for k in 0..DAMAGED {
            let d = damage(data, &mut rng);
            write(format!("{}-damaged-{:02}", name, k), &d, true);
        }
    }
    fs::write(dir.join("list.txt"), list).unwrap();
    println!(
        "{} fonts, {} damaged copies, {} of them read as a face by ttf-parser 0.25.1",
        fonts.len(),
        fonts.len() * DAMAGED,
        parsed
    );
}
