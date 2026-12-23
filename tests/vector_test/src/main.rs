// Copyright 2026 The ttf-parser-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only
//! Reads each font that the oracle wrote, writes what this port reads from it in the oracle's format, and compares
//! line by line with what `ttf-parser` 0.25.1 read. Counts are given for the undamaged fonts and the damaged ones
//! apart, and for each kind of line.
use ttf_parser::{Face, FaceParsingError, Segment};

fn code_points(damaged: bool) -> Vec<u32> {
    let mut v: Vec<u32> = Vec::new();
    let mut c = 0;
    while c < 0x3000 {
        v.push(c);
        c += 1;
    }
    if !damaged {
        for (a, b) in [(0xE000, 0xE200), (0xF000, 0xF900), (0x1D400, 0x1D800), (0x1F300, 0x1FB00)] {
            let mut c = a;
            while c < b {
                v.push(c);
                c += 1;
            }
        }
    }
    for c in [0xFFFD, 0xFFFF, 0x10000, 0x10FFFF] {
        v.push(c);
    }
    v
}

fn opt16(v: Option<i16>) -> String {
    match v {
        Some(v) => format!("{}", v),
        None => "-".to_string(),
    }
}

fn optu(v: Option<u16>) -> String {
    match v {
        Some(v) => format!("{}", v),
        None => "-".to_string(),
    }
}

fn error_name(e: FaceParsingError) -> &'static str {
    match e {
        FaceParsingError::MalformedFont => "MalformedFont",
        FaceParsingError::UnknownMagic => "UnknownMagic",
        FaceParsingError::FaceIndexOutOfBounds => "FaceIndexOutOfBounds",
        FaceParsingError::NoHeadTable => "NoHeadTable",
        FaceParsingError::NoHheaTable => "NoHheaTable",
        FaceParsingError::NoMaxpTable => "NoMaxpTable",
    }
}

fn segments(out: &[Segment]) -> String {
    let mut t = String::new();
    for s in out {
        match *s {
            Segment::MoveTo(x, y) => t.push_str(&format!(" M {} {}", x.to_bits(), y.to_bits())),
            Segment::LineTo(x, y) => t.push_str(&format!(" L {} {}", x.to_bits(), y.to_bits())),
            Segment::QuadTo(x1, y1, x, y) => t.push_str(&format!(
                " Q {} {} {} {}",
                x1.to_bits(),
                y1.to_bits(),
                x.to_bits(),
                y.to_bits()
            )),
            Segment::CurveTo(x1, y1, x2, y2, x, y) => t.push_str(&format!(
                " C {} {} {} {} {} {}",
                x1.to_bits(),
                y1.to_bits(),
                x2.to_bits(),
                y2.to_bits(),
                x.to_bits(),
                y.to_bits()
            )),
            Segment::Close => t.push_str(" Z"),
        }
    }
    t
}

/// What the port reads from one font, in the oracle's format.
fn dump(data: &[u8], damaged: bool) -> String {
    let mut o = String::new();
    let face = match Face::parse(data, 0) {
        Ok(f) => f,
        Err(e) => {
            o.push_str(&format!("error {}\n", error_name(e)));
            return o;
        }
    };
    let n = face.number_of_glyphs();
    o.push_str(&format!("glyphs {}\n", n));
    o.push_str(&format!("units_per_em {}\n", face.units_per_em()));
    let b = face.global_bounding_box();
    o.push_str(&format!("bbox {} {} {} {}\n", b.x_min, b.y_min, b.x_max, b.y_max));
    o.push_str(&format!(
        "lines {} {} {} {}\n",
        face.ascender(),
        face.descender(),
        face.height(),
        face.line_gap()
    ));
    o.push_str(&format!(
        "typographic {} {} {}\n",
        opt16(face.typographic_ascender()),
        opt16(face.typographic_descender()),
        opt16(face.typographic_line_gap())
    ));
    o.push_str(&format!("heights {} {}\n", opt16(face.x_height()), opt16(face.capital_height())));
    let names = face.names();
    let mut i = 0;
    while i < names.len() {
        let name = match names.get(i) {
            Some(n) => n,
            None => break,
        };
        let mut bytes = String::new();
        for b in name.name {
            bytes.push_str(&format!("{},", b));
        }
        o.push_str(&format!(
            "name {} {} {} {} {}\n",
            name.platform_id, name.encoding_id, name.language_id, name.name_id, bytes
        ));
        i += 1;
    }
    for c in code_points(damaged) {
        if let Some(ch) = char::from_u32(c) {
            if let Some(g) = face.glyph_index(ch) {
                o.push_str(&format!("cmap {} {}\n", c, g));
            }
        }
    }
    let glyphs = if damaged { n.min(300) } else { n.min(3000) };
    let mut g = 0;
    while g < glyphs {
        o.push_str(&format!(
            "metrics {} {} {}\n",
            g,
            optu(face.glyph_hor_advance(g)),
            opt16(face.glyph_hor_side_bearing(g))
        ));
        let mut out = Vec::new();
        let r = match face.outline_glyph(g, &mut out) {
            Some(r) => format!("{} {} {} {}", r.x_min, r.y_min, r.x_max, r.y_max),
            None => "-".to_string(),
        };
        o.push_str(&format!("outline {} {} |{}\n", g, r, segments(&out)));
        g += 1;
    }
    if let Some(kern) = face.kern {
        let mut list = kern.subtables();
        let mut i = 0;
        while let Some(st) = list.next() {
            o.push_str(&format!("kern_table {} {} {}\n", i, st.horizontal, st.has_cross_stream));
            let k = n.min(if damaged { 40 } else { 200 });
            for l in 0..k {
                for r in 0..k {
                    if let Some(v) = st.glyphs_kerning(l, r) {
                        o.push_str(&format!("kern {} {} {} {}\n", i, l, r, v));
                    }
                }
            }
            i += 1;
        }
    }
    o
}

/// The first word of a line: what kind of fact it is.
fn kind(line: &str) -> &str {
    match line.split(' ').next() {
        Some(k) => k,
        None => "",
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let dir = if args.len() > 1 { args[1].clone() } else { "build/fixtures".to_string() };
    let list = std::fs::read_to_string(format!("{}/list.txt", dir)).unwrap();
    let kinds = ["error", "glyphs", "units_per_em", "bbox", "lines", "typographic", "heights", "name", "cmap", "metrics", "outline", "kern_table", "kern"];
    // For undamaged and damaged fonts: fonts, fonts read the same, and per kind of line: lines, lines that differ.
    let mut fonts = [0usize; 2];
    let mut same = [0usize; 2];
    let mut faces = [0usize; 2];
    let mut lines = [[0usize; 13]; 2];
    let mut differ = [[0usize; 13]; 2];
    let mut shown = 0;
    for entry in list.lines() {
        let mut parts = entry.split(' ');
        let name = parts.next().unwrap();
        let damaged = parts.next() == Some("1");
        let d = if damaged { 1 } else { 0 };
        let data = std::fs::read(format!("{}/fonts/{}.ttf", dir, name)).unwrap();
        let want = std::fs::read_to_string(format!("{}/expected/{}.txt", dir, name)).unwrap();
        let got = dump(&data, damaged);
        fonts[d] += 1;
        if !got.starts_with("error") {
            faces[d] += 1;
        }
        if got == want {
            same[d] += 1;
        }
        let w: Vec<&str> = want.lines().collect();
        let g: Vec<&str> = got.lines().collect();
        let mut i = 0;
        while i < w.len() || i < g.len() {
            let a = if i < w.len() { w[i] } else { "" };
            let b = if i < g.len() { g[i] } else { "" };
            let k = kind(if a.is_empty() { b } else { a });
            let mut j = 0;
            while j < 13 && kinds[j] != k {
                j += 1;
            }
            if j < 13 {
                lines[d][j] += 1;
                if a != b {
                    differ[d][j] += 1;
                    if shown < 20 {
                        println!("{}: line {}\n  crate: {}\n  port:  {}", name, i + 1, a, b);
                        shown += 1;
                    }
                }
            }
            i += 1;
        }
    }
    for d in 0..2 {
        println!(
            "{} fonts: {}, read as a face {}, the same as ttf-parser 0.25.1 in every line {}",
            if d == 0 { "undamaged" } else { "damaged" },
            fonts[d],
            faces[d],
            same[d]
        );
        let mut j = 0;
        while j < 13 {
            if lines[d][j] > 0 {
                println!("  {:12} {:9} lines, {} differ", kinds[j], lines[d][j], differ[d][j]);
            }
            j += 1;
        }
    }
}
