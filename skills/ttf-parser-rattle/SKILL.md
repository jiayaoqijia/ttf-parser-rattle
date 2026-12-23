---
name: ttf-parser-rattle
description: "Use ttf-parser-rattle, a TrueType and OpenType font reader for Rattle. Use when Rattle code (.rt or .rs files) reads font files, when porting Rust code that uses the `ttf-parser` crate, or when a proof needs glyph indices from cmap, advances from hmtx, or a guarantee that reading an untrusted font can't panic or read out of bounds."
license: GPL-3.0-only
---

# ttf-parser-rattle

Reads TrueType and OpenType fonts and collections, with the names of the Rust crate `ttf-parser` 0.25: the face and
its metrics, glyph indices from `cmap` (formats 0, 2, 4, 6, 10, 12 and 13), advances and side bearings from `hmtx`,
outlines from `glyf` with composites or from CFF, the `name` records and `kern`. The whole library is `#![total]` and
proved: every function ends and never panics, and no read leaves its data, for every byte string. The byte readers,
`hmtx`'s rule, what `cmap` formats 4 and 12 return and the TrueType (`glyf`) outlines, composites included, are
proved exactly. CFF outlines, bounding boxes, names and the other tables are tested against the crate `ttf-parser`
0.25.1, but have no contract that says what they read.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `ttf-parser-rattle`. If there is none, clone
   `https://github.com/jiayaoqijia/ttf-parser-rattle.git` beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "ttf_parser_rattle")
   local_path_override(module_name = "ttf_parser_rattle", path = "../ttf-parser-rattle")
   ```

3. Add `"@ttf_parser_rattle//ttf_parser"` to the `deps` of the target in `BUILD.bazel`, beside
   `"@rattle//library/std"`.

## Call it

[`example/src/main.rt`](../../example/src/main.rt) is a whole program that every build compiles and checks:

```rust
use ttf_parser::{Face, Segment};

let face = Face::parse(&bytes, 0)?;              // face 0; a collection has more
let glyph = face.glyph_index('A');               // Option<u16>
let advance = face.glyph_hor_advance(g);         // Option<u16>, in units of face.units_per_em()
let mut out: Vec<Segment> = Vec::new();
let bbox = face.outline_glyph(g, &mut out);      // Option<Rect>; MoveTo, LineTo, QuadTo, CurveTo, Close
let names = face.names();                        // names.get(i): platform, encoding, language, name_id, bytes
if let Some(kern) = face.kern {                  // subtables(), then glyphs_kerning(left, right)
}
```

- Glyphs are `u16`, where the crate has `GlyphId`. Outlines go into a `Vec<Segment>` of `f32`, where the crate calls
  an `OutlineBuilder`.
- Missing: variable fonts and CFF2, GPOS and GSUB, bitmap and color glyphs, `cmap` format 14, Apple's `kern` format
  1, `vmtx` and glyph names.
- A table that can't be read is left out, as in the crate; only `head`, `hhea` and `maxp` are required.
- Composite glyphs nest at most 32 deep and CFF subroutines at most 10.
- For fonts from strangers, call `face.outline_glyph_within(g, units, &mut out)` instead of `outline_glyph`. Nothing
  bounds how often a composite or a subroutine draws a glyph, so a font of a few hundred bytes can make one glyph take
  seconds and gigabytes. `outline_glyph_within` gives `None` once the glyph needs more than `units` points, components
  or charstring operations, and otherwise the same outline; for a TrueType glyph that is proved, with at most
  `4 * units` segments. 100,000 units is plenty for real glyphs.

## Prove with it

| Function | Contract, in terms of `ttf_parser`'s `specs` |
|:--|:--|
| every function | ends, never panics, reads only inside the slices that it is given |
| `bytes::u16_at(d, p)`, `i16_at`, `u32_at`, `u8_at` | `be16 d.now p` and the like: the big-endian value, `None` when it doesn't fit |
| `bytes::fits(d, p, n)` | true exactly when `p + n ≤ length d.now` |
| `Face::glyph_hor_advance(g)` | with `face.hmtx ≡ Some h`, `hmtx_advance h.data.now h.metrics h.total g`; `None` without `hmtx` |
| `face::Hmtx::advance(g)` | `hmtx_advance`: the glyph's own long metric, the last one past them, `None` past the glyphs |
| `cmap::format4(d, count, c)` | a glyph `g` it gives has a segment `i` with `in_segment d count c g i`; with `segs_ordered d count` and `count ≤ 32767`, it is `seg_glyph d count i c` of the segment `i` that holds `c`, and `None` when none does |
| `cmap::format12(d, count, c)` | a glyph `g` it gives has a group `j` with `in_group d count c g j`; with `groups_ordered d count`, it is `group_result d j c` of the group `j` that holds `c`, and `None` when none does |

Theorems about the specs are in `Rattle.ttf_parser.specs.Lemmas`: `Metrics.advance-own` and
`Metrics.advance-past-last` give the two cases of `hmtx_advance`. Put one in a rule set, as `example/proofs/Lib.antt`
does.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes an hour or more on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
