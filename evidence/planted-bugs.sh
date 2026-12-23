#!/bin/bash
# Copyright 2026 The ttf-parser-rattle Authors
# SPDX-License-Identifier: GPL-3.0-only
#
# evidence/planted-bugs.sh GROUP, from the repository's root: plants the bugs of GROUP (1 to 4) in ttf_parser, one
# build each, in a copy of the tree beside it, and prints one line per bug. The groups can run at once.
# evidence/planted-bugs.tsv holds the result.
G=$1
SRC=$PWD
D=$SRC/../ttf-parser-rattle-mut$G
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
rm -rf $D
