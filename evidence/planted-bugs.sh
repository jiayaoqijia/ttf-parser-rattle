#!/bin/bash
# Copyright 2026 The ttf-parser-rattle Authors
# SPDX-License-Identifier: GPL-3.0-only
#
# evidence/planted-bugs.sh GROUP, from the repository's root: plants the bugs of GROUP (1 to 12) in ttf_parser, one
# build each, in a copy of the tree beside it, and prints one line per bug. The groups can run at once.
# evidence/planted-bugs.tsv holds the result.
G=$1
SRC=$PWD
D=$SRC-mut$G
rm -rf $D; cp -r $SRC $D; rm -rf $D/bazel-* $D/build $D/tests/oracle/target $D/bench/rust/target*
cd $D
L0=$SRC/build/planted-bugs; mkdir -p $L0
try() { # GROUP FILE NAME OLD NEW
  [ "$1" = "$G" ] || return
  F=ttf_parser/src/$2
  cp "$F" $L0/backup-$G
  python3 - "$F" "$4" "$5" <<'PY' || { echo "$3: NOT PLANTED"; return; }
import sys
f,a,b=sys.argv[1:]; s=open(f).read()
if s.count(a)!=1: print("matches:",s.count(a)); sys.exit(1)
open(f,"w").write(s.replace(a,b))
PY
  L=$L0/$(echo "$3" | tr ' /' '__').log
  if timeout 3000 bazel build --jobs=8 --curses=no --noshow_progress //ttf_parser > $L 2>&1; then echo "$3: ACCEPTED"; else
    n=$(grep -c 'has no field' $L); echo "$3: refused | nofield=$n | $(grep -E '^    goal |does not follow|^error' $L | head -3 | cut -c1-170 | tr '\n' '|')"; fi
  cp $L0/backup-$G "$F"
}
try 1 face.rt "advance reads the side bearing" "            u16_at(self.data, 4 * glyph_id as usize)
" "            u16_at(self.data, 4 * glyph_id as usize + 2)
"
try 1 face.rt "advance past the last metric reads half a metric early" "(4 * self.metrics as usize).saturating_sub(4)" "(4 * self.metrics as usize).saturating_sub(2)"
try 1 cmap.rt "format 12 adds one to the glyph" "    let id = id - start;" "    let id = id - start + 1;"
try 1 cmap.rt "always an error: map4 reads past the segments" "    let id_range_offset = u16_at(d, 16 + 6 * n + 2 * index)?;" "    let id_range_offset = u16_at(d, 16 + 6 * n + 2 * index)?;
    let _ = d[d.len()];"
try 2 cmap.rt "map4 adds one to the delta" "        return Some(c.wrapping_add(id_delta));" "        return Some(c.wrapping_add(id_delta).wrapping_add(1));"
try 2 cmap.rt "format 4 takes a segment that ends one before" "        if end_value >= c {" "        if end_value as u32 + 1 >= c as u32 {"
try 2 names.rt "a name may end one past the data" "        if end > self.data.len() {
            return None;" "        if end > self.data.len() + 1 {
            return None;"
try 2 glyf.rt "harmless twin: simple_points tests n < 1" "    if n == 0 || !fits(d, 0, 2 * n) {" "    if n < 1 || !fits(d, 0, 2 * n) {"
try 3 face.rt "a table ends one byte early" "    let end = offset + length;
        if end > self.data.len() {" "    let end = offset + length - 1;
        if end > self.data.len() {"
try 3 cff.rt "push lets a 49th argument in" "        if self.len >= 48 {
            return None;
        }
        self.stack[self.len] = n;" "        if self.len > 48 {
            return None;
        }
        self.stack[self.len] = n;"
try 3 glyf.rt "components may nest one deeper than the limit" "    if depth >= MAX_COMPONENTS {" "    if depth > MAX_COMPONENTS {"
try 4 cff.rt "a subroutine is called past the nesting limit" "            if depth >= STACK_LIMIT {
                return None;
            }
            let subrs" "            if depth > STACK_LIMIT {
                return None;
            }
            let subrs"
try 4 kern.rt "the pair search looks one past the middle" "        let mid = base + half;
        if u32_at(d, 8 + 6 * mid)? <= needle {" "        let mid = base + half + 1;
        if u32_at(d, 8 + 6 * mid)? <= needle {"
try 4 cff.rt "the DICT search runs one byte past the end" "            p = skip_number(data, b, p)?;" "            p = skip_number(data, b, p + 1)?;"
try 5 cmap.rt "format 4 skips the segment after the middle" "            start = index + 1;" "            start = index + 2;"
try 5 cmap.rt "format 12 moves on only past a start below the code point" "        if start <= code_point {
            base = mid;" "        if start < code_point {
            base = mid;"
try 6 cmap.rt "format 4 gives up at the first segment that starts above" "            if start_value > c {
                end = index;" "            if start_value > c {
                return None;"
try 6 cmap.rt "format 12 keeps the smaller half" "        size -= half;" "        size = half;"
try 7 glyf.rt "a short coordinate is taken away when its sign bit says add" "            if !same_or_positive {
                n = 0 - n;" "            if same_or_positive {
                n = 0 - n;"
try 7 glyf.rt "a repeated flag comes once more than its count" "        } else {
            self.repeats -= 1;
        }
        self.flags" "        } else {
            self.repeats -= 1;
        }
        if self.repeats == 0 && self.flags & 8 != 0 {
            self.repeats = 1;
        }
        self.flags"
try 8 glyf.rt "the implied point is a quarter of the way" "    let t: F = 0.5;" "    let t: F = 0.25;"
try 8 glyf.rt "a contour that ends off the curve closes with a line" "            (Some(p), None, Some(off2)) => self.quad_to(out, off2, p)," "            (Some(p), None, Some(_)) => self.line_to(out, p),"
try 9 glyf.rt "the outline leaves out the last point" "        while i < points.len() {" "        while i + 1 < points.len() {"
try 9 glyf.rt "the size pass counts a byte flag's x as two bytes" "        if flags & 2 != 0 {
            x_len += repeats as usize;" "        if flags & 2 != 0 {
            x_len += 2 * repeats as usize;"
try 10 outline.rt "combine adds the parent's x offset twice" "            e: ts1.a * ts2.e + ts1.c * ts2.f + ts1.e," "            e: ts1.a * ts2.e + ts1.c * ts2.f + ts1.e + ts1.e,"
try 10 glyf.rt "byte offsets of a component are read unsigned" "            ts.e = of16((u8_at(d, s)?).cast_signed() as i16);" "            ts.e = of16((u8_at(d, s)?) as i16);"
try 9 glyf.rt "the components stop where their flags say more follow" "            if !comp.more {" "            if comp.more {"
try 10 glyf.rt "short loca offsets are not doubled" "(u16_at(self.data, 2 * g)? as usize * 2," "(u16_at(self.data, 2 * g)? as usize,"
try 11 outline.rt "spend lets a budget pay one unit more than it has" "        if self.left < n {
            return false;" "        if self.left + 1 < n {
            return false;"
try 11 glyf.rt "a simple glyph is charged one point too few" "    let need = u16_or_0(tail, 2 * contours as usize - 2) as usize + 1;" "    let need = u16_or_0(tail, 2 * contours as usize - 2) as usize;"
try 12 glyf.rt "outline_within starts with one unit more" "        let mut budget = Budget { on: true, left: units };
        let data = self.get(glyph_id)?;" "        let mut budget = Budget { on: true, left: units.saturating_add(1) };
        let data = self.get(glyph_id)?;"
try 12 outline.rt "harmless twin: spend tests on == false" "        if !self.on {
            return true;" "        if self.on == false {
            return true;"
rm -rf $D
