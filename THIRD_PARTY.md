# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `ttf-parser`

Copyright Yevhenii Reizner and the crate's contributors, under the [MIT](licenses/ttf-parser/LICENSE-MIT) or the
[Apache 2.0](licenses/ttf-parser/LICENSE-APACHE) license.

| Files | Follow |
|:--|:--|
| `ttf_parser/src/face.rt` | The names of version 0.25.1's `Face`, `RawFace`, `FaceParsingError` and their methods; its choice of tables, of `hhea` or `OS/2` metrics, and of the face of a collection |
| `ttf_parser/src/cmap.rt` | Its choice of the Unicode subtable and its lookup of each format, with its binary searches |
| `ttf_parser/src/glyf.rt`, `ttf_parser/src/outline.rt` | Its reading of simple and composite glyphs, its outline builder with implied points and transforms, and its limit of 32 nested composites |
| `ttf_parser/src/cff.rt` | Its CFF 1 parser and Type 2 charstring interpreter: the DICT operators that it reads, the charsets, FDSelect, the stack of 48 arguments and the limit of 10 nested calls |
| `ttf_parser/src/names.rt`, `ttf_parser/src/kern.rt` | Its reading of `name` and of the OpenType and Apple `kern` subtables |

The code is new: written again in Rattle, with each loop bounded and each read checked. `tests/oracle` and
`bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository.

## The test fonts

No font is in this repository. `tests/oracle` takes them from two crates that `cargo` downloads, and writes them to
`build/fixtures`, which git ignores.

| Fonts | From the crate | License |
|:--|:--|:--|
| Libertinus Serif: Regular, Bold, Italic, Bold Italic, Semibold, Semibold Italic | [`typst-assets`](https://github.com/typst/typst-assets) 0.13.1 | SIL Open Font License 1.1 |
| New Computer Modern: NewCM10 Regular, Bold, Italic, Bold Italic; NewCMMath Regular, Book, Bold | `typst-assets` 0.13.1 | GUST Font License |
| DejaVu Sans Mono: Book, Bold, Oblique, Bold Oblique | `typst-assets` 0.13.1 | Bitstream Vera Fonts license, with the DejaVu changes in the public domain |
| Hack Regular | [`epaint_default_fonts`](https://github.com/emilk/egui/tree/master/crates/epaint_default_fonts) 0.31.1 | MIT, and the Bitstream Vera Fonts license for the glyphs from it |
| Noto Emoji Regular | `epaint_default_fonts` 0.31.1 | SIL Open Font License 1.1 |
| Ubuntu Light | `epaint_default_fonts` 0.31.1 | Ubuntu Font Licence 1.0 |
| emoji-icon-font | `epaint_default_fonts` 0.31.1 | MIT |

The damaged copies and the two with an added `kern` table are made from them when the tests run, and kept only in
`build/fixtures`.

## OpenType

The tables and their fields follow the [OpenType specification](https://learn.microsoft.com/en-us/typography/opentype/spec/)
and Adobe's Technical Notes 5176 (CFF) and 5177 (Type 2 charstrings), as `ttf-parser` reads them. No text of them is
copied here, except the names of tables and fields.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
