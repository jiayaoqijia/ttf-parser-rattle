// Copyright 2026 The ttf-parser-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only
//! Damages the undamaged test fonts in many ways and reads each damaged copy: the face, its names, its cmap, the
//! outlines, advances and side bearings of some glyphs, and its kerning. A panic would abort the run, and a run that
//! ends shows that no read went on forever. `fuzz DIR ROUNDS`.
use ttf_parser::Face;

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: usize) -> usize {
        if n == 0 { 0 } else { (self.next() % n as u64) as usize }
    }
}

/// Reads all that a user would from `data`. Gives whether it is a face, and how many outlines it gave.
fn read(data: &[u8], rng: &mut Rng) -> (bool, usize) {
    let face = match Face::parse(data, 0) {
        Ok(f) => f,
        Err(_) => return (false, 0),
    };
    let n = face.number_of_glyphs();
    let _ = (face.units_per_em(), face.global_bounding_box(), face.ascender(), face.descender(), face.height());
    let _ = (face.line_gap(), face.typographic_ascender(), face.x_height(), face.capital_height());
    let names = face.names();
    let mut i = 0;
    while i < names.len() {
        if names.get(i).is_none() {
            break;
        }
        i += 1;
    }
    for _ in 0..64 {
        let c = if rng.below(2) == 0 { rng.below(0x3000) as u32 } else { rng.below(0x110000) as u32 };
        if let Some(ch) = char::from_u32(c) {
            let _ = face.glyph_index(ch);
        }
    }
    let mut outlines = 0;
    let mut out = Vec::new();
    for k in 0..33 {
        let g = if k == 0 { 0 } else { rng.below(n as usize + 2) as u16 };
        out.clear();
        if face.outline_glyph(g, &mut out).is_some() {
            outlines += 1;
        }
        let _ = (face.glyph_hor_advance(g), face.glyph_hor_side_bearing(g));
    }
    if let Some(kern) = face.kern {
        let mut list = kern.subtables();
        let mut count = 0;
        while let Some(st) = list.next() {
            for _ in 0..16 {
                let _ = st.glyphs_kerning(rng.below(200) as u16, rng.below(200) as u16);
            }
            count += 1;
            if count > 1000 {
                break;
            }
        }
    }
    (true, outlines)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let dir = if args.len() > 1 { args[1].clone() } else { "build/fixtures".to_string() };
    let rounds: usize = if args.len() > 2 { args[2].parse().unwrap() } else { 100000 };
    let list = std::fs::read_to_string(format!("{}/list.txt", dir)).unwrap();
    let mut fonts: Vec<Vec<u8>> = Vec::new();
    for entry in list.lines() {
        let mut parts = entry.split(' ');
        let name = parts.next().unwrap();
        if parts.next() == Some("0") {
            fonts.push(std::fs::read(format!("{}/fonts/{}.ttf", dir, name)).unwrap());
        }
    }
    let mut rng = Rng(0x2545_F491_4F6C_DD1D);
    let mut faces = 0;
    let mut outlines = 0;
    for _ in 0..rounds {
        let f = rng.below(fonts.len());
        let font = &mut fonts[f];
        let len = font.len();
        // Each change keeps the byte it overwrote, so that the font can be put back.
        let mut undo: Vec<(usize, u8)> = Vec::new();
        let mut cut = len;
        let changes = 1 + rng.below(8);
        for _ in 0..changes {
            let kind = rng.below(6);
            // Most of the damage goes to the table directory and the start of the tables.
            let p = if rng.below(2) == 0 { rng.below(len.min(512)) } else { rng.below(len) };
            if kind == 0 {
                undo.push((p, font[p]));
                font[p] ^= 1 << rng.below(8);
            } else if kind == 1 {
                undo.push((p, font[p]));
                font[p] = rng.below(256) as u8;
            } else if kind == 2 {
                undo.push((p, font[p]));
                font[p] = if rng.below(2) == 0 { 0 } else { 0xFF };
            } else if kind == 3 {
                cut = cut.min(rng.below(len + 1));
            } else if kind == 4 {
                let q = rng.below(len);
                let n = rng.below(64).min(len - p).min(len - q);
                for k in 0..n {
                    undo.push((p + k, font[p + k]));
                    font[p + k] = font[q + k];
                }
            } else {
                let n = rng.below(16).min(len - p);
                for k in 0..n {
                    undo.push((p + k, font[p + k]));
                    font[p + k] = rng.below(256) as u8;
                }
            }
        }
        let (face, n) = read(&font[..cut], &mut rng);
        if face {
            faces += 1;
        }
        outlines += n;
        while let Some((p, b)) = undo.pop() {
            font[p] = b;
        }
    }
    println!("{} damaged fonts read, {} of them as a face, {} outlines, no panic", rounds, faces, outlines);
}
