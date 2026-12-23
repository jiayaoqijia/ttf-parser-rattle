<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">ttf-parser-rattle</h1>

<p align="center">
  <strong>TrueType and OpenType fonts, read with every offset proved to stay inside the font</strong>
  <br />
  The Rust crate <a href="https://github.com/harfbuzz/ttf-parser"><code>ttf-parser</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20ttf--parser%200.25.1-23%20of%2023%20fonts%20the%20same-blue" alt="tested against ttf-parser 0.25.1: 23 of 23 fonts the same" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/harfbuzz/ttf-parser"><img src="https://img.shields.io/badge/port%20of-ttf--parser-dea584?logo=rust&amp;logoColor=white" alt="port of: ttf-parser" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

> [!IMPORTANT]
> **Proved**, for the whole library: whatever bytes it is given, `Face::parse` gives a face or an error, and no
> function panics, reads outside its data, loops without end or recurses without bound. Composite glyphs nest at most
> 32 deep and CFF subroutines at most 10, the crate's limits. Also proved: the byte readers give the big-endian value
> at their offset; `glyph_hor_advance` follows `hmtx`'s rule for the last long metric; and a `cmap` subtable of
> format 4 or 12 gives exactly the glyph of its segment or group that holds the code point: every glyph that it gives
> comes from one that holds it, and when the segments or groups are in order and don't overlap, it finds the one that
> holds the code point, and gives nothing when none does. And a TrueType glyph's outline is the one that the
> OpenType specification draws from its bytes: the points from the flags, with their repeats and their short and long
> coordinate deltas; the contours, with an implied on-curve point halfway between two off-curve ones, each closed back
> to its start; and a composite's components in turn, each through its parent's transform after its own. Every number
> is an `f32`, rounded as IEEE 754 says. `outline_glyph_within` gives that same outline whenever it gives one, with
> at most four segments for each unit of its budget.
> **Only tested:** CFF outlines, the bounding box of every outline, the other `cmap` formats, `name`, `OS/2` and
> `kern`. 23 fonts under
> free licenses read the same as with the crate `ttf-parser` 0.25.1 in every one of 221,442 facts, and so
> do the 230 damaged copies of them. 1,000,000 more damaged fonts gave no panic and no endless loop.
> **Missing:** variable fonts, CFF2, GPOS and GSUB, bitmap and color glyphs, and the [rest of the
> list](#what-is-missing).
> **Limits:** composites at most 32 deep and CFF subroutines at most 10, as in the crate, but nothing in
> `outline_glyph` bounds how often a glyph is drawn. A small font can make one glyph take time and memory that double with
> each level: a 932-byte font whose glyphs each draw the next one twice, 20 levels deep, gives 5,242,880 segments in
> 0.4 s and about 150 MB, and at 32 levels it would be 4,096 times that. With an empty glyph at the bottom it draws
> nothing and still takes 49 ms at 20 levels; a 420-byte CFF font whose subroutines each call the next one 6 times
> takes 128 ms. For fonts from strangers, use `outline_glyph_within(g, units, &mut out)`, which gives `None` once the
> glyph needs more than `units` points, components or charstring operations: with 100,000 units none of these fonts
> took more than 10 ms. On TrueType fonts it is 1.3 to 1.8 times slower than the crate, and on a CFF font a little
> faster.

A font file is a directory of tables, each found by a tag, an offset and a length. `cmap` maps code points to glyphs,
`hmtx` gives each glyph its advance, `glyf` and `loca`, or `CFF `, give its outline, and `name` and `OS/2` say what the
font is called and how its lines are spaced. Every one of those holds offsets into the others, and a font from a web
page or a document can say anything. This repository reads them in [Rattle](https://github.com/anthropics/rattle), as
the Rust crate `ttf-parser` does, and proves that no offset in any table, however wrong, makes it read outside the
font, panic or run forever.

```rust
use ttf_parser::{Face, Segment};

fn main() {
    let bytes = std::fs::read("font.ttf").unwrap();
    let face = Face::parse(&bytes, 0).unwrap();
    let glyph = face.glyph_index('A').unwrap();
    let advance = face.glyph_hor_advance(glyph); // in font units, of face.units_per_em()
    let mut outline: Vec<Segment> = Vec::new();
    let bbox = face.outline_glyph(glyph, &mut outline); // MoveTo, LineTo, QuadTo, CurveTo, Close
    println!("{:?} {:?} {}", advance, bbox.map(|b| b.x_max), outline.len());
}
```

[`example/src/main.rt`](example/src/main.rt) reads a font's size, names, the outline of `A`, and the advance of a
glyph past the last long metric, with a contract of its own that a theorem of
[`Lemmas`](ttf_parser/specs/Lemmas/Metrics.antt) proves. Every build checks it, and the quickstart runs it.

| Claim | Status |
|:--|:--|
| Every function ends and never panics, for every byte string | **Proved** |
| Every read is inside its data, and every table and glyph inside the font | **Proved** |
| Composites nest at most 32 deep, CFF subroutines and `seac` at most 10 | **Proved** |
| `u16_at`, `i16_at`, `u32_at` give the big-endian value, or `None` past the end | **Proved** |
| `glyph_hor_advance` follows `hmtx`'s rule for the last long metric | **Proved** |
| A glyph from `cmap` format 4 or 12 comes from a segment or group that holds the code point | **Proved** |
| In a table in order, format 4 and 12 give the glyph of the one segment or group that holds the code point, and nothing when none does | **Proved** |
| A `glyf` outline is the specification's: points, contours with implied points, composites through their transforms | **Proved** |
| CFF outlines, and every outline's bounding box | **Tested**: 55,974 outlines of 23 fonts the same as the crate's, to the bit |
| Names, metrics, `OS/2` and kerning | **Tested**: the same as the crate's on 23 fonts and 230 damaged copies |
| Speed | **Measured**: see [Benchmarks](#benchmarks) |

## Features

- **Fonts:** TrueType (`glyf`), OpenType with CFF outlines (`CFF `), and collections (`ttcf`), face by face.
- **`cmap`:** formats 0, 2, 4, 6, 10, 12 and 13 of the Unicode subtables, chosen as the crate chooses.
- **Outlines** of simple and composite TrueType glyphs, with their transforms, and of CFF glyphs, with subroutines,
  CID fonts and `seac` accents, as move, line, quadratic and cubic segments and a bounding box.
- **Metrics:** units per em, the global bounding box, ascender, descender, line gap and height, from `hhea` or
  `OS/2` as the crate picks; typographic metrics, x-height and capital height; each glyph's advance and side bearing.
- **`name`:** every record of version 0 or 1, as bytes.
- **`kern`:** OpenType subtables of formats 0 and 2, and Apple's of formats 0, 2 and 3.
- No `unsafe`, no axioms.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3, Git, Rust with Cargo, and
[Bazelisk](https://bazel.build/install/bazelisk), installed as `bazel`. Rattle has no package manager and no binary
release, so build its compiler from source first. That takes four to six hours, needs [rustup](https://rustup.rs) and
32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)
```

Then get this repository beside it, check every proof, and run the tests. Cargo fetches the crate of the comparison
and the crates that carry the test fonts, at the versions of its lock file:

```bash
git clone https://github.com/jiayaoqijia/ttf-parser-rattle.git
cd ttf-parser-rattle
bazel build //...

# Write the test fonts and what ttf-parser 0.25.1 reads from them, read them here, then damage them
cargo run --locked --release --manifest-path tests/oracle/Cargo.toml build/fixtures
bazel-bin/example/example build/fixtures/fonts/DejaVuSansMono.ttf
bazel-bin/tests/vector_test/vector_test build/fixtures
bazel-bin/tests/fuzz/fuzz build/fixtures 1000000
```

The first build also checks the proofs of Rattle's standard library, which took about an hour on 8 cores. This
repository's own proofs take a few minutes more.

### In your own project

Add this to your `MODULE.bazel`, with the real paths:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "ttf_parser_rattle")
local_path_override(module_name = "ttf_parser_rattle", path = "../ttf-parser-rattle")
```

Then put `"@ttf_parser_rattle//ttf_parser"` in a target's `deps`, beside `"@rattle//library/std"`.

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. The crate root is
`#![total]`, so every function must end and must not panic, and every index, slice and arithmetic step is a goal. The
contracts speak of definitions in [`ttf_parser/specs`](ttf_parser/specs/Tables.antt), which are plain arithmetic on
the list of the font's bytes. This is `hmtx`'s rule, from there:

```
-- The advance of glyph g: its own long metric, or the last one for a glyph past them.
hmtx_advance d metrics total g =
  cond (ltb g total) (cond (ltb g metrics) (be16 d (4 * g)) (be16 d (4 * metrics - 4))) None
```

and this is what a glyph of a format 4 segment is:

```
-- Segment i holds the code point, and the glyph is the one that its range offset or delta gives.
in_segment d n c g i =
  (i < n) × (seg_start d n i ≤ c) × (c ≤ seg_end d n i) × (seg_glyph d n i c ≡ Some g)
```

`format4` in [`ttf_parser/src/cmap.rt`](ttf_parser/src/cmap.rt) finds the segment by the crate's binary search. Its
contract says three things: a glyph that it gives is `in_segment` for some segment; and when the segments are in order,
which `segs_ordered` states (every field can be read, each start is at most its end, and each segment ends before
the next one starts), it gives `seg_glyph` of the segment that holds the code point, and `None` when none holds it.
`format12` says the same with the groups of format 12 and `groups_ordered`. The order is not checked by the crate,
and the contract doesn't need it for the first part: whatever the table, a glyph that comes out is right.

```mermaid
flowchart LR
    src["<b>ttf_parser/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>ttf_parser/specs</b><br/>bytes and tables"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>ttf_parser/proofs</b><br/>invariants and answers"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

Every function of [`ttf_parser`](ttf_parser/src/lib.rt) is total: it ends, never panics, and reads nothing outside the
slice that it is given, for every input. On top of that:

| Part | Functions | Contract |
|:--|:--|:--|
| Bytes | `u8_at`, `u16_at`, `i16_at`, `u32_at`, `fits`, `u16_or0`, `i16_or0` | the big-endian value at the offset, `None` (or 0) when it doesn't fit; `fits` exactly when the bytes are there |
| Metrics | `Hmtx::advance`, `Face::glyph_hor_advance` | `hmtx_advance`: a glyph's own long metric, the last one for a glyph past them, `None` past the glyphs or without `hmtx` |
| `cmap` format 4 | `format4`, `map4` | a glyph that `format4` gives is `in_segment`; with `segs_ordered`, it is `seg_glyph` of the segment that holds the code point, or `None` when none does; `map4` gives `seg_glyph` exactly |
| `cmap` format 12 | `format12` | a glyph that it gives is `in_group`; with `groups_ordered`, it is `group_result` of the group that holds the code point (its first glyph plus the distance from its start), or `None` when none does |
| `glyf` points | `simple_points`, with `Ends`, `Flags`, `Coords` | `glyph_points`: the contour ends, the flags with their repeats from a first pass over their sizes, then each coordinate a running sum of byte or word deltas, wrapping at 16 bits, each array giving 0 past its end; `None` exactly when the bytes are cut short or a flag repeats past the last point |
| `glyf` contours | `Builder::push_point`, `finish_contour`, `half`, `Transform::apply` | `pen_push`, `pen_close`: the segments that each point adds, with the implied midpoint `lerp(0.5)` between two off-curve points and each contour closed back to its first on-curve point, through the transform unless it is the identity |
| Composites | `component`, `Transform::combine`, `Loca::glyph_range`, `Glyf::get`, `outline_impl`, `Glyf::outline`, `Face::outline_glyph` | `glyph_outline`: a simple glyph's contours, or each `component_at` drawn in turn as its glyph `glyph_bytes` is, through `combine` of the parent's transform and its own, until one says no more follow; `None` exactly when a glyph or a part of one can't be read or the nesting passes 32; the segments go after what `out` held |
| Budget | `Budget::spend`, `Glyf::outline_within`, `Face::outline_glyph_within` | for TrueType, an outline that it gives is `glyph_outline_of`, the same as `outline_glyph`'s, and has at most `4 * units` segments; a point costs a unit before the glyph's flags are read, and so does a component before its glyph is drawn |
| Recursion | `glyf::outline_impl`, `cff::charstring` | composites at most 32 deep, subroutines and `seac` at most 10, by their sizes in `Invariants.antt` |

Every program that Bazel builds here, which are the example, the tests and the benchmark, is proved to have no
undefined behaviour. [SOUNDNESS.md](SOUNDNESS.md) says exactly what that covers.

### What is only tested

Everything that a contract above doesn't say: that `outline_glyph_within` gives the same CFF outline as
`outline_glyph` (tested on every glyph of the fonts below, 825,249 of 253 fonts, with none different) and how long it
takes for a budget, what format 4 and 12 give for a table out of order, the other `cmap`
formats, the bounding box of an outline, the CFF DICTs, charsets, FDSelect and
Type 2 charstrings, the `name` records, `OS/2` and `kern`. The DICT parsers also stop after as many steps as the DICT
has bytes, which no font reaches. All of that is tested only, by the comparison and the damaged fonts below. The specs
of the `glyf` outlines are definitions read from the OpenType specification, and only that comparison checks them
against the crate.

### For other proofs

[`ttf_parser/specs/Lemmas`](ttf_parser/specs/Lemmas.antt) has theorems about the specs for other projects:
`advance-own` and `advance-past-last` give the two cases of `hmtx_advance`. The example uses the second.

### What the proofs rest on

- **The definitions** in `ttf_parser/specs`, and the OpenType specification and `ttf-parser` as they read them.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs, **Rattle's front end** and its Rust dialect, which turn the source into the form
  that the proofs are about, the **machine model** of x86-64 and Linux, and **the build**: Rattle's executable, Bazel
  and its caches. [SOUNDNESS.md](SOUNDNESS.md) has the details.

## What it took

Lines, without comments and blank ones:

| Part | Code | Contracts | Specification | Proofs |
|:--|--:|--:|--:|--:|
| `ttf_parser` | 3,035 | 143 | 381 | 343 |

Every goal of totality fell to the default tactic once each loop had its invariant and measure. Most invariants are
bounds: a position that stays inside the data, a count of arguments at most 48. Loops over untrusted counts take a
measure of the bytes left, and positions add with `saturating_add`, so that no sum can overflow. The recursive
outline functions take their depth as their size. The functional contracts of `hmtx` and `cmap` needed no lemma, only
stronger loop invariants. The outlines needed specs that run step by step as the code does: the size pass over the
flags with fuel and a count of the flags read, the points by their index, the components with fuel and a count of the
components read, and the outline by its depth. A few lemmas unfold one step of each, and two answers by hand join
the steps of a size pass and the outline of a part that can't be drawn. The floats needed nothing: each spec uses the
same IEEE 754 operations in the same order as the code. The budget of `outline_glyph_within` needed one more
bound in each loop's invariant, that the segments so far are at most four for each unit spent, and a lemma that a
simple glyph has at most as many points as its last contour's end plus one.

## Design

```mermaid
flowchart TD
    d["table directory, or one face of a collection"] --> t["tables found by tag: head, hhea, maxp required"]
    t --> m["hmtx, OS/2: metrics"]
    t --> c["cmap: the Unicode subtable, formats 0 to 13"]
    t --> o["loca and glyf, or CFF"]
    o --> g["simple points, composites, 32 deep"]
    o --> cf["INDEX, DICT, charset, FDSelect, charstrings, 10 deep"]
    t --> n["name, kern"]
```

`Face::parse` reads the directory and every table that it knows once, and keeps each table's bytes as a slice of the
font. A table that can't be read is left out, as in the crate, except `head`, `hhea` and `maxp`, without which there
is no face. Each query then reads from those slices. An outline goes into a `Vec<Segment>`, where the crate calls an
`OutlineBuilder`, and its numbers are the crate's `f32`.

## API

| Item | What it does |
|:--|:--|
| `Face::parse(&bytes, index)` | The face, or a `FaceParsingError`: `MalformedFont`, `UnknownMagic`, `FaceIndexOutOfBounds`, `NoHeadTable`, `NoHheaTable`, `NoMaxpTable` |
| `number_of_glyphs()`, `units_per_em()`, `global_bounding_box()` | From `maxp` and `head` |
| `ascender()`, `descender()`, `height()`, `line_gap()` | From `hhea`, or `OS/2` when it says to use its typographic metrics |
| `typographic_ascender()` and the others, `x_height()`, `capital_height()` | From `OS/2` |
| `glyph_index(char)` | The glyph of a code point, by the Unicode `cmap` subtable |
| `glyph_hor_advance(g)`, `glyph_hor_side_bearing(g)` | From `hmtx` |
| `outline_glyph(g, &mut Vec<Segment>)` | The outline and its bounding box, from `glyf` or CFF |
| `outline_glyph_within(g, units, &mut Vec<Segment>)` | The same, or `None` when it would take more than `units` points, components or charstring operations; for fonts from strangers |
| `names()` | The `name` records: `len`, `get(i)`, each with its platform, encoding, language, name id and bytes |
| `kern` | The `kern` table: `subtables()`, each with `horizontal`, `has_cross_stream` and `glyphs_kerning(left, right)` |
| `RawFace::parse`, `table(tag)` | The directory alone, and any table's bytes |

### What is missing

- Variable fonts: `fvar`, `gvar`, `avar`, `HVAR`, `MVAR` and CFF2.
- GPOS, GSUB, GDEF and the other layout tables, beyond `kern`.
- Bitmap and color glyphs: `CBDT`, `sbix`, `COLR`, `SVG `, `EBDT`.
- `cmap` format 14 lookups, Apple's `kern` format 1 and the AAT tables, `vhea` and `vmtx`, `post` and glyph names.
- Proofs of the CFF outlines and of the bounding boxes.

### How it differs

The API is a small part of that of `ttf-parser` 0.25.1. Glyphs are `u16` where the crate has `GlyphId`, an outline
goes into a `Vec<Segment>`, and `names()` and `kern` give their records as above.

## Use it with an AI model

[`skills/ttf-parser-rattle`](skills/ttf-parser-rattle/SKILL.md) is a skill for Claude Code and other tools that read
[Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function
promises, and what a proof can build on. In Claude Code:

```
/plugin marketplace add jiayaoqijia/ttf-parser-rattle
/plugin install ttf-parser-rattle@ttf-parser-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/ttf-parser-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Measure how wide this line of text is in DejaVu Sans Mono at 12 points.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

```
ttf_parser/         the library: src, specs (Bytes, Tables, Lemmas), proofs
example/            a font read, and a proof that uses a lemma
tests/oracle/       writes the test fonts, and reads them with ttf-parser 0.25.1
tests/vector_test/  reads them here and compares
tests/fuzz/         damages them many ways and reads them here
bench/              the benchmark, and bench/rust for the crate
evidence/           the planted bugs
```

## Tests

The [oracle](tests/oracle/src/main.rs) takes 21 fonts from two crates that Cargo fetches, and writes no font into
this repository. [THIRD_PARTY.md](THIRD_PARTY.md) names each with its license. 8 have CFF outlines (Libertinus Serif
and New Computer Modern), 13 TrueType ones (DejaVu Sans Mono, Hack, Noto Emoji, Ubuntu Light and an icon font). None
has a `kern` table, so the oracle adds one to two of them, OpenType's with formats 0 and 2 and Apple's with formats 0
and 3. It also writes 10 damaged copies of each of the 23: flipped bits, bytes set, copied or cut, mostly in the
directory and the start of the tables. For each font it writes what `ttf-parser` 0.25.1 reads, one fact a line: the
error or the counts, the metrics, every name, the glyph of every code point below 0x3000 and of four ranges above it,
the advance, side bearing and outline of the first 3,000 glyphs (300 in a damaged font), with each coordinate's bits,
and the kerning of the first 200 glyphs by each other (40 when damaged). The
[vector test](tests/vector_test/src/main.rs) writes the same lines here and compares them. On Linux, from a fresh
clone:

```
undamaged fonts: 23, read as a face 23, the same as ttf-parser 0.25.1 in every line 23
  glyphs              23 lines, 0 differ
  units_per_em        23 lines, 0 differ
  bbox                23 lines, 0 differ
  lines               23 lines, 0 differ
  typographic         23 lines, 0 differ
  heights             23 lines, 0 differ
  name               425 lines, 0 differ
  cmap             55830 lines, 0 differ
  metrics          55974 lines, 0 differ
  outline          55974 lines, 0 differ
  kern_table           4 lines, 0 differ
  kern             53097 lines, 0 differ
damaged fonts: 230, read as a face 196, the same as ttf-parser 0.25.1 in every line 230
  error               34 lines, 0 differ
  glyphs             196 lines, 0 differ
  units_per_em       196 lines, 0 differ
  bbox               196 lines, 0 differ
  lines              196 lines, 0 differ
  typographic        196 lines, 0 differ
  heights            196 lines, 0 differ
  name              3517 lines, 0 differ
  cmap            399968 lines, 0 differ
  metrics          58690 lines, 0 differ
  outline          58690 lines, 0 differ
  kern_table          30 lines, 0 differ
  kern             24356 lines, 0 differ
```

Every one of the 221,442 facts of the undamaged fonts is the same: the glyph of every code point looked up, and every
coordinate of 55,974 outlines to the bit, and so are all 546,461 of the damaged copies, of which the crate and the port
both read 196 as a face and refuse the other 34 with the same error.

The [fuzz test](tests/fuzz/src/main.rs) damages the 23 undamaged fonts up to eight ways at once and reads each copy
as a user would: the face, every name, 64 code points, 33 glyphs' outlines and advances, and the kerning.
A million rounds read 1,000,000 damaged fonts, 652,155 of them as a face, and 12,755,194 outlines, with no panic and no
endless loop, in under a minute:

```
1000000 damaged fonts read, 652155 of them as a face, 12755194 outlines, no panic
```

### Planted bugs

32 bugs were planted in `ttf_parser` by [evidence/planted-bugs.sh](evidence/planted-bugs.sh), one build each, with
at least one in every main function: `Face::parse` (a table one byte short, a DICT read one byte on), `glyph_index`
(format 4's segment test, `map4`'s delta, format 12's glyph; and four in the searches of formats 4 and 12: a segment
skipped, a search that gives up early, a group search that moves the wrong way or keeps the wrong half),
`outline_glyph` (a 49th CFF argument, composites and subroutines one level deeper than the limit; a short delta with
the wrong sign, a flag repeated once more, the implied point a quarter of the way, a contour closed with a line, the
last point left out, a byte delta counted as two, components that stop where more follow, a parent's offset added
twice, byte offsets read unsigned, short `loca` offsets not doubled), `glyph_hor_advance` (the side bearing read for
the advance, and the last metric read half a metric early), `names` and the kerning's pair search, and `outline_glyph_within` (a budget that pays a unit more than it has, a
simple glyph charged a point too few, a budget that starts a unit larger). The build refused
30. 29 of those show an open goal: a contract's `returns`, a bound, an overflow, a loop's invariant or measure, or a
recursive call that doesn't get smaller. In the other one, a byte delta counted as two, a hand answer of the size pass
fails, which isn't counted. One of them reads `d[d.len()]`, which always fails, and the build refuses it. The last two
are harmless twins, the same code spelled another way, and the build accepted them. Each bug and its refusal is in
[evidence/planted-bugs.tsv](evidence/planted-bugs.tsv).

## Benchmarks

Time to parse a font, look up the glyph of every code point below 0x3000, and take the outline and advance of every
glyph, the lower the better: Libertinus Serif Regular (CFF, 337,132 bytes), DejaVu Sans Mono (TrueType, 340,712
bytes) and Noto Emoji Regular (TrueType, 418,804 bytes). `Rust` is `ttf-parser` 0.25.1 with its default features,
compiled by rustc 1.97 with LTO, its outlines going into a `Vec` as the port's do. Rattle always assumes a processor
with AVX2, and the last column lets rustc assume it too (`-C target-cpu=x86-64-v3`).

| Font | This crate | Rust | Rust with AVX2 |
|:--|--:|--:|--:|
| Libertinus Serif, CFF | **6.11 ms** | 7.12 ms | 6.80 ms |
| DejaVu Sans Mono, TrueType | 5.66 ms | 4.29 ms | **3.78 ms** |
| Noto Emoji, TrueType | 6.41 ms | 3.55 ms | **3.60 ms** |

These are the best of 30 runs of 15, the three programs taking turns, on a shared cloud machine (Intel Xeon at
2.20 GHz) that had other work, so the numbers are rough. All three read the same values. The port is faster on the CFF
font, by about a seventh, and slower on the TrueType ones: 1.3 to 1.5 times the crate on DejaVu Sans Mono and 1.8 times
on Noto Emoji, whose glyphs have many points. A simple glyph's points are read into a `Vec` first and then made into
segments, where the crate walks the flags and coordinates at once. `bazel-bin/bench/bench DIR` and
`cargo run --release -- DIR` in `bench/rust` run the two programs on the fonts that the oracle wrote.

## FAQ

### Is the whole parser proved?

What is proved for all of it is that it is safe on any bytes: it ends, never panics, and reads nothing outside the
font. What it reads is proved for the byte readers, `hmtx`, the `cmap` formats 4 and 12 and the TrueType outlines, and
tested for the rest. A font that makes it return a wrong CFF outline or name without breaking safety is possible in
principle, and only the tests speak against it.

### Is it ready for production?

No. See the warning at the top, and [SECURITY.md](SECURITY.md).

### Can I use it from Rust or C?

Not directly. Rattle builds Rattle programs. A Rust program can keep using `ttf-parser`.

### How much memory does it need?

The font, which it keeps as given, and the points and segments of the glyph that it is reading. `Face` itself is a
few hundred bytes. A glyph's segments can be many more than the font's bytes, since composites and subroutines can
draw a glyph many times: `outline_glyph_within` bounds them by its budget, and for TrueType fonts the bound is
proved.

### Why is there no CI badge?

Checking the proofs needs a large Linux machine, so there is no CI. The quickstart is what a reviewer runs.

## Security

Please report security problems privately, as [SECURITY.md](SECURITY.md) says, and not in a public issue.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md).

## License and credits

GPL-3.0-only, see [LICENSE](LICENSE). The crate `ttf-parser` is by Yevhenii Reizner and its contributors, under MIT
or Apache 2.0. [THIRD_PARTY.md](THIRD_PARTY.md) lists what this port follows from it, and the fonts of the tests.
Rattle is by Anthropic.
