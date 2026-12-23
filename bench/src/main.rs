// Copyright 2026 The ttf-parser-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times three fonts that the oracle wrote, as bench/rust times them with `ttf-parser`: parse the face, look up the
// code points below 0x3000, and take the outline and advance of every glyph. Prints the best time of 15 for each,
// and a sum of what was read.
use std::hint::black_box;
use std::time::Instant;
use ttf_parser::{Face, Segment};

const RUNS: usize = 15;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let names = ["LibertinusSerif-Regular", "DejaVuSansMono", "NotoEmoji-Regular"];
    let mut i = 0;
    while i < 3 {
        let bytes = std::fs::read(format!("{}/fonts/{}.ttf", args[1], names[i])).unwrap();
        let mut best = u64::MAX;
        let mut sum: u64 = 0;
        let mut run = 0;
        while run < RUNS {
            let start = Instant::now();
            let face = Face::parse(black_box(&bytes), 0).unwrap();
            sum = 0;
            let mut c = 0;
            while c < 0x3000 {
                if let Some(ch) = char::from_u32(c) {
                    if let Some(g) = face.glyph_index(ch) {
                        sum += g as u64;
                    }
                }
                c += 1;
            }
            let mut out: Vec<Segment> = Vec::new();
            let mut g = 0;
            while g < face.number_of_glyphs() {
                out.clear();
                if face.outline_glyph(g, &mut out).is_some() {
                    sum += out.len() as u64;
                }
                if let Some(a) = face.glyph_hor_advance(g) {
                    sum += a as u64;
                }
                g += 1;
            }
            best = best.min(start.elapsed().as_nanos() as u64);
            run += 1;
        }
        println!("{:<24} {:>8} bytes {:>8} µs   sum {}", names[i], bytes.len(), best / 1000, sum);
        i += 1;
    }
}
