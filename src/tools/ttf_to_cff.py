#!/usr/bin/env python3
"""Convert TrueType Helvetica.ttf into a CFF OpenType carrier using fontTools.

Used as a fallback when FontForge is unavailable (e.g. Apple Silicon macOS
without Rosetta 2).
"""
import sys
from fontTools.ttLib import TTFont
from fontTools.fontBuilder import FontBuilder
from fontTools.pens.qu2cuPen import Qu2CuPen
from fontTools.pens.t2CharStringPen import T2CharStringPen


def main():
    if len(sys.argv) != 3:
        raise SystemExit("usage: ttf_to_cff.py <Helvetica.ttf> <out Helvetica_cff.otf>")
    src = TTFont(sys.argv[1])
    glyph_order = src.getGlyphOrder()
    glyph_set = src.getGlyphSet()
    hmtx = src["hmtx"].metrics
    upm = src["head"].unitsPerEm

    fb = FontBuilder(upm, isTTF=False)
    fb.setupGlyphOrder(glyph_order)
    fb.setupCharacterMap(src.getBestCmap() or {})

    charstrings = {}
    for gname in glyph_order:
        w, _ = hmtx[gname]
        t2 = T2CharStringPen(w, glyphSet=glyph_set)
        qu2cu = Qu2CuPen(t2, max_err=1.0, all_cubic=True)
        glyph_set[gname].draw(qu2cu)
        charstrings[gname] = t2.getCharString()

    ps_name = "Helvetica"
    fb.setupCFF(ps_name, {"FullName": ps_name, "FamilyName": "Helvetica"}, charstrings, {})
    fb.setupHorizontalMetrics(hmtx)
    fb.setupHorizontalHeader(ascent=src["hhea"].ascent, descent=src["hhea"].descent)
    fb.setupNameTable({"familyName": "Helvetica", "styleName": "Regular"})
    fb.setupOS2()
    fb.setupPost()
    fb.save(sys.argv[2])
    print(f"wrote {sys.argv[2]} ({len(charstrings)} glyphs via fontTools)")


if __name__ == "__main__":
    main()
