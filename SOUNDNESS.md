# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**Every function ends and never panics, for every input.** The crate root of [`ttf_parser`](ttf_parser/src/lib.rt)
is `#![total]`, so each function, public or not, is proved to end and to have no panic on any path: no index out of
bounds, no slice past the end, no arithmetic overflow, no division by zero, no `unwrap` of `None`.

- Every loop has a measure that falls at each turn. Loops over counts read from the font are bounded by the bytes
  that are left, and those over CFF DICTs by the number of bytes of the DICT.
- The two recursive functions have a size that falls at each call: `glyf::outline_impl`, `32 - depth` for nested
  composites, and `cff::charstring`, `10 - depth` for subroutines and `seac` accents. Those are the crate's limits.
- So `Face::parse` gives a face or an error for every byte string, and every query on a face gives an answer.

**Every read stays inside the font.** Each read goes through `u8_at`, `u16_at`, `i16_at` and `u32_at`, or a slice that
`fits` has checked, and the proof of each index and slice covers every other one. A table, glyph, subtable, record or
INDEX entry whose offset or length points past its data is refused, or read as the crate reads it, and never read
outside.

**Some answers are exact.**

- `u8_at`, `u16_at`, `i16_at` and `u32_at` give the big-endian value of the bytes at the offset, as
  [`Bytes`](ttf_parser/specs/Bytes.antt) defines it, or `None` when they don't fit; `u16_or0` and `i16_or0` give 0
  then; `fits` is true exactly when the bytes are there.
- `Hmtx::advance` and `Face::glyph_hor_advance` give `hmtx_advance` of [`Tables`](ttf_parser/specs/Tables.antt): the
  glyph's own long metric, the last long metric for a glyph past them, `None` past the glyphs, and `None` from a face
  without a readable `hmtx`.
- `cmap` format 4: a glyph that `format4` gives for a code point is `in_segment` for some segment: the code point lies
  between that segment's start and end, and the glyph is the one that its range offset, or else its delta, gives.
  `map4` gives `seg_glyph` exactly. When the segments are in order (`segs_ordered`: every end and start can be read,
  each start is at most its end, and each segment ends before every later one starts), `format4` gives `seg_glyph` of
  the segment that holds the code point, and `None` when none holds it.
- `cmap` format 12: a glyph that `format12` gives is `in_group` for some group: the code point lies in the group, and
  the glyph is its first glyph plus the distance from its first code point. When the groups are in order
  (`groups_ordered`, likewise), it gives `group_result` of the group that holds the code point, and `None` when none
  does.
- TrueType outlines. `simple_points` gives `glyph_points` of [`Glyf`](ttf_parser/specs/Glyf.antt): the end point of
  each contour, the instructions skipped, a first pass over the flags and their repeat counts for the sizes of the
  coordinate arrays, then for each point its flag, its x and its y, each coordinate the running sum of a byte delta
  (with its sign from the flag) or a signed word, or the same as before, wrapping at 16 bits, each array giving 0 past
  its end, and whether the point ends its contour. It is `None` exactly when the bytes are cut short or a flag repeats
  past the last point. `Builder::push_point` and `finish_contour` add the segments of `pen_push` and `pen_close` of
  [`Contours`](ttf_parser/specs/Contours.antt): a contour starts at its first on-curve point, or halfway between its
  first two off-curve ones; two off-curve points in a row imply the on-curve one halfway between them, as the crate's
  `lerp(0.5)` computes it; each contour is closed back to its start; every point goes through the transform unless
  that is the identity. `outline_impl`, `Glyf::outline` and the `glyf` case of `Face::outline_glyph` give the segments
  of `glyph_outline` of [`Whole`](ttf_parser/specs/Whole.antt) after what the vector held: a simple glyph's contours,
  or a composite's components (`component_at` of [`Composite`](ttf_parser/specs/Composite.antt): offsets as words or
  bytes, a scale of one, two or four F2Dot14 numbers) drawn in turn, each as its own glyph from `loca` is drawn,
  through `combine` of the parent's transform and its own, until one says no more follow. They give `None` exactly when
  that is `None`: a glyph or part that can't be read, or nesting past 32. Every float is an IEEE 754 `f32`, and every
  operation rounds as the standard says. The bounding box that they return is not proved.
- The budget. `Glyf::outline_within` and the `glyf` case of `Face::outline_glyph_within`, whenever they give an
  outline, give the segments of that same `glyph_outline_of`, and at most `4 * units` of them more than the vector
  held. A simple glyph pays one unit for each of its points before its flags are read, and a composite one unit for
  each component before its glyph is drawn; `Budget::spend` says exactly when it pays. That they give `None` only when
  the budget runs out or `outline_glyph` gives `None` is not proved, and neither is anything about the CFF case.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it: `ttf_parser` and Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate here has `unsafe` code, calls foreign code, sets `proved = False`, lists modules as `unproved` or adds an
  axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| What do formats 4 and 12 give for a table out of order? | Only that a glyph that they give is right. Which one they find, if several overlap, follows the crate's binary search and is tested |
| Are the outlines right? | The TrueType ones are proved equal to the specs above, which were read from the OpenType specification; that they are the crate's is tested. The CFF charstrings and the bounding boxes are only tested. Both give the crate's segments, to the bit of each `f32`, for every glyph of the 23 fonts up to 3,000 |
| Are the other `cmap` formats, `name`, `OS/2` and `kern` right? | Tested on the same fonts, and on 230 damaged copies of them |
| Does a DICT parser ever stop early? | Each stops after as many operands as the DICT has bytes, which a DICT can't exceed; this isn't proved |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| How long can one glyph take? | Nothing bounds `outline_glyph`: composites and subroutines can draw a glyph a number of times that doubles with each level, so a font of a few hundred bytes can make one glyph take seconds and gigabytes. `outline_glyph_within` bounds the TrueType segments by its budget, which is proved; its time, and the CFF case, are only measured ([README](README.md)) |
| Does `outline_glyph_within` give the same CFF outline? | Tested on every glyph of the 253 test fonts that the quickstart writes, 825,249 of them, with a budget to spare: none differs from `outline_glyph` |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that. The recursion is at most 32 and 10 deep |

## What the proofs rest on

- **The definitions** in `ttf_parser/specs`, and the OpenType specification and `ttf-parser` 0.25.1 as they read
  them.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct,
  and is known to compile some programs wrongly. Such a program still gets its proof, but of something other than
  what the source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
