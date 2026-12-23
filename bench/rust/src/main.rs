// Copyright 2026 The ttf-parser-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The same work as bench/src/main.rs, with `ttf-parser` 0.25.1: each segment of an outline goes into a `Vec`, as the
// port's do.
use std::hint::black_box;
use std::time::Instant;
use ttf_parser::{Face, GlyphId, OutlineBuilder};

const RUNS: usize = 15;

#[allow(dead_code)]
enum Segment {
    MoveTo(f32, f32),
    LineTo(f32, f32),
    QuadTo(f32, f32, f32, f32),
    CurveTo(f32, f32, f32, f32, f32, f32),
    Close,
}

struct Out(Vec<Segment>);

impl OutlineBuilder for Out {
    fn move_to(&mut self, x: f32, y: f32) {
        self.0.push(Segment::MoveTo(x, y));
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.0.push(Segment::LineTo(x, y));
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        self.0.push(Segment::QuadTo(x1, y1, x, y));
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        self.0.push(Segment::CurveTo(x1, y1, x2, y2, x, y));
    }
    fn close(&mut self) {
        self.0.push(Segment::Close);
    }
}

fn main() {
    let dir = std::env::args().nth(1).expect("the folder that the oracle wrote");
    for name in ["LibertinusSerif-Regular", "DejaVuSansMono", "NotoEmoji-Regular"] {
        let bytes = std::fs::read(format!("{}/fonts/{}.ttf", dir, name)).unwrap();
        let mut best = u64::MAX;
        let mut sum: u64 = 0;
        for _ in 0..RUNS {
            let start = Instant::now();
            let face = Face::parse(black_box(&bytes), 0).unwrap();
            sum = 0;
            for c in 0..0x3000u32 {
                if let Some(ch) = char::from_u32(c) {
                    if let Some(g) = face.glyph_index(ch) {
                        sum += g.0 as u64;
                    }
                }
            }
            let mut out = Out(Vec::new());
            for g in 0..face.number_of_glyphs() {
                out.0.clear();
                if face.outline_glyph(GlyphId(g), &mut out).is_some() {
                    sum += out.0.len() as u64;
                }
                if let Some(a) = face.glyph_hor_advance(GlyphId(g)) {
                    sum += a as u64;
                }
            }
            best = best.min(start.elapsed().as_nanos() as u64);
        }
        println!("{:<24} {:>8} bytes {:>8} µs   sum {}", name, bytes.len(), best / 1000, sum);
    }
}
