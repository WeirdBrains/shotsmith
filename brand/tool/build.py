#!/usr/bin/env python3
"""Build the Shotsmith brand assets (brand/) from the drawings in this file.

Needs python3 with fontTools and Pillow, and rsvg-convert. Run from the repository root:

    python3 brand/tool/build.py

The wordmark is Chakra Petch Bold (brand/fonts, SIL OFL 1.1), converted to outlines, so the SVGs need
no font installed. Sheet labels use the Inter files bundled in crates/shotsmith-core/fonts.
"""
import base64, io, json, math, os, re, shutil, subprocess, sys
from fontTools.ttLib import TTFont
from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.pens.transformPen import TransformPen
from PIL import Image

REPO = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
BRAND = os.path.join(REPO, "brand")
SVG = os.path.join(BRAND, "svg")
PNG = os.path.join(BRAND, "png")
FONT_DIRS = [os.path.join(BRAND, "fonts"), os.path.join(REPO, "crates", "shotsmith-core", "fonts")]
WORD_FONT = "ChakraPetch-Bold.ttf"
INTER, INTER_SB, INTER_B = "Inter-Regular.ttf", "Inter-SemiBold.ttf", "Inter-Bold.ttf"

# Palette (BRAND.md)
TEMPER_BLUE, STRAW, BRONZE, PEACOCK = "#4C82F7", "#F2CF6B", "#D9864A", "#9A63E0"
QUENCH, MILL_SCALE, BRIGHT_STEEL, POLISH, BLUED_INK = "#101217", "#1B1E26", "#EEF1F6", "#E8ECF3", "#141822"
BORDER, MUTED, BLUE_ON_LIGHT = "#2A2F3A", "#8D94A3", "#2457C9"
PALETTE = [
    ("Temper Blue", TEMPER_BLUE, "primary"), ("Straw", STRAW, "accent"), ("Bronze", BRONZE, "mark"),
    ("Peacock", PEACOCK, "mark"), ("Quench", QUENCH, "background dark"), ("Mill Scale", MILL_SCALE, "surface dark"),
    ("Polish", POLISH, "text on dark"), ("Bright Steel", BRIGHT_STEEL, "background light"),
    ("Blued Ink", BLUED_INK, "text on light"),
]
TEMPER = [STRAW, BRONZE, PEACOCK, TEMPER_BLUE]

# ------------------------------------------------------------------ text outlines
_fonts = {}
def font(name):
    if name not in _fonts:
        path = next(os.path.join(d, name) for d in FONT_DIRS if os.path.exists(os.path.join(d, name)))
        f = TTFont(path)
        _fonts[name] = (f, f.getGlyphSet(), f.getBestCmap(), f["hmtx"], f["head"].unitsPerEm, kern_pairs(f))
    return _fonts[name]

def kern_pairs(f):
    pairs = {}
    if "GPOS" not in f:
        return pairs
    gpos = f["GPOS"].table
    for rec in gpos.FeatureList.FeatureRecord:
        if rec.FeatureTag != "kern":
            continue
        for idx in rec.Feature.LookupListIndex:
            lk = gpos.LookupList.Lookup[idx]
            for st in lk.SubTable:
                if lk.LookupType == 9:
                    st = st.ExtSubTable
                if getattr(st, "LookupType", 2) != 2 or not hasattr(st, "Format"):
                    continue
                cov = st.Coverage.glyphs
                if st.Format == 1:
                    for i, g1 in enumerate(cov):
                        for pvr in st.PairSet[i].PairValueRecord:
                            v = getattr(pvr.Value1, "XAdvance", 0) if pvr.Value1 else 0
                            if v:
                                pairs.setdefault((g1, pvr.SecondGlyph), v)
                elif st.Format == 2:
                    cd1, cd2 = st.ClassDef1.classDefs, st.ClassDef2.classDefs
                    for g1 in cov:
                        rec1 = st.Class1Record[cd1.get(g1, 0)]
                        for g2, c2 in cd2.items():
                            v1 = rec1.Class2Record[c2].Value1
                            v = getattr(v1, "XAdvance", 0) if v1 else 0
                            if v:
                                pairs.setdefault((g1, g2), v)
    return pairs

def text_path(s, fname, size, x=0.0, y=0.0, track=0.0, anchor="start"):
    f, gs, cmap, hmtx, upm, kp = font(fname)
    sc = size / upm
    names = [cmap.get(ord(c), ".notdef") for c in s]
    adv = []
    for i, g in enumerate(names):
        a = hmtx[g][0]
        if i + 1 < len(names):
            a += kp.get((g, names[i + 1]), 0) + track * upm
        adv.append(a)
    width = sum(adv) * sc
    if anchor == "middle":
        x -= width / 2
    elif anchor == "end":
        x -= width
    d, pen_x = [], 0
    for g, a in zip(names, adv):
        sp = SVGPathPen(gs, ntos=lambda v: f"{v:.1f}".rstrip("0").rstrip("."))
        gs[g].draw(TransformPen(sp, (sc, 0, 0, -sc, x + pen_x * sc, y)))
        d.append(sp.getCommands())
        pen_x += a
    return " ".join(d), width

def T(s, fname, size, x, y, fill, track=0.0, anchor="start"):
    d, _ = text_path(s, fname, size, x, y, track, anchor)
    return f'<path d="{d}" fill="{fill}"/>'

# ------------------------------------------------------------------ drawing helpers
def svg(w, h, body, defs=""):
    d = f"<defs>{defs}</defs>" if defs else ""
    return f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w:g} {h:g}" width="{w:g}" height="{h:g}">{d}{body}</svg>\n'

def rrect(x, y, w, h, r, extra=""):
    return f'<rect x="{x:g}" y="{y:g}" width="{w:g}" height="{h:g}" rx="{r:g}" {extra}/>'

def inner(svg_text):
    return re.sub(r"^<svg[^>]*>", "", svg_text.strip())[: -len("</svg>")]

def viewbox(svg_text):
    return tuple(map(float, re.search(r'viewBox="0 0 ([\d.]+) ([\d.]+)"', svg_text).groups()))

# ------------------------------------------------------------------ the mark
# Four store screenshots fanned from one point, coloured like tempered steel from straw to blue.
# Each card knocks a gap out of the cards behind it (a mask, not a background-coloured stroke), and
# each card's headline bar is a half-transparent hole, so the mark works on any background.
FULL = [(-21, 22), (-7, 62), (7, 102), (21, 142)]  # (rotation, x) for 94x160 cards pivoting at (128, 250)
SMALL = [(-14, 40), (10, 112)]                       # two heavier cards for 16 to 32 px

def mark(variant="dark", small=False, uid="m"):
    """The mark in a 256x256 box. variant: dark, light, black or white."""
    if variant == "black":
        cols = ["#000000"] * 4
    elif variant == "white":
        cols = ["#FFFFFF"] * 4
    else:
        cols = TEMPER
    if small:
        cards = [(SMALL[0], cols[0]), (SMALL[1], cols[3])]
        geo = lambda x: (x, 44, 104, 172, 22)
        pivot, gap, bar = "128 140", 14, None
    else:
        cards = list(zip(FULL, cols))
        geo = lambda x: (x - 8, 50, 94, 160, 18)
        pivot, gap, bar = "128 250", 10, True
    defs, body = [], []
    for i, ((ang, x), col) in enumerate(cards):
        gx, gy, gw, gh, gr = geo(x)
        holes = []
        for (ang2, x2), _ in cards[i + 1:]:
            hx, hy, hw, hh, hr = geo(x2)
            holes.append(f'<g transform="rotate({ang2} {pivot})">{rrect(hx, hy, hw, hh, hr, f"fill=\"#000\" stroke=\"#000\" stroke-width=\"{gap}\"")}</g>')
        if bar:
            holes.append(f'<g transform="rotate({ang} {pivot})"><path d="M{x+8} 76 H{x+48}" stroke="#000" stroke-opacity="0.6" stroke-width="9" stroke-linecap="round"/></g>')
        mid = f"{uid}{i}"
        defs.append(f'<mask id="{mid}" maskUnits="userSpaceOnUse" x="-64" y="-64" width="384" height="384">'
                    f'<rect x="-64" y="-64" width="384" height="384" fill="#fff"/>{"".join(holes)}</mask>')
        body.append(f'<g mask="url(#{mid})"><g transform="rotate({ang} {pivot})">{rrect(gx, gy, gw, gh, gr, f"fill=\"{col}\"")}</g></g>')
    return f'<defs>{"".join(defs)}</defs>{"".join(body)}'

# Bounds of the full mark in its 256 box (measured), used to crop the standalone mark SVG.
MARK_BOX = (-47, 47, 290, 250)

def mark_svg(variant):
    x0, y0, x1, y1 = MARK_BOX
    w, h = x1 - x0, y1 - y0
    return svg(w, h, f'<g transform="translate({-x0} {-y0})">{mark(variant, uid="m" + variant[0])}</g>')

# ------------------------------------------------------------------ wordmark and lockup
TRACK = 0.06
GRADIENT = ('<linearGradient id="temper" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="#F2CF6B"/>'
            '<stop offset="0.35" stop-color="#D9864A"/><stop offset="0.7" stop-color="#9A63E0"/>'
            '<stop offset="1" stop-color="#4C82F7"/></linearGradient>')

def word_colors(variant):
    return {"dark": (POLISH, "url(#temper)"), "light": (BLUED_INK, BLUE_ON_LIGHT),
            "black": ("#000000", "#000000"), "white": ("#FFFFFF", "#FFFFFF")}[variant]

def wordmark(variant, size, x, y):
    c1, c2 = word_colors(variant)
    _, gs, cmap, _, upm, kp = font(WORD_FONT)
    d1, w1 = text_path("SHOT", WORD_FONT, size, x, y, TRACK)
    k = kp.get((cmap[ord("T")], cmap[ord("S")]), 0) * size / upm
    x2 = x + w1 + TRACK * size + k
    d2, w2 = text_path("SMITH", WORD_FONT, size, x2, y, TRACK)
    return f'<path d="{d1}" fill="{c1}"/><path d="{d2}" fill="{c2}"/>', (x2 - x) + w2

CAP = 0.7  # Chakra Petch cap height / em

def wordmark_svg(variant):
    size = 100
    body, w = wordmark(variant, size, 0, size * CAP)
    return svg(round(w + 1), round(size * CAP), body, GRADIENT if variant == "dark" else "")

def lockup_svg(variant):
    mh = 150
    x0, y0, x1, y1 = MARK_BOX
    sc = mh / (y1 - y0)
    mw = (x1 - x0) * sc
    size = 96
    m = f'<g transform="scale({sc:.4f}) translate({-x0} {-y0})">{mark(variant, uid="l" + variant[0])}</g>'
    wm, ww = wordmark(variant, size, mw + 36, mh / 2 + size * CAP / 2)
    return svg(round(mw + 36 + ww + 1), mh, m + wm, GRADIENT if variant == "dark" else "")

# ------------------------------------------------------------------ icons
ICON_BG = ('<linearGradient id="ibg" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#232733"/>'
           '<stop offset="1" stop-color="#0C0E12"/></linearGradient>')

def icon_svg(kind="rounded", small=False):
    """App icon, 1024 px. kind: rounded (Linux, Windows, favicon), macos (inset on Apple's 824 grid),
    square (full bleed, no corners)."""
    s = 1024.0
    pad = 100 if kind == "macos" else 0
    side = s - 2 * pad
    r = 0 if kind == "square" else 0.225 * side
    bg = f'<rect x="{pad}" y="{pad}" width="{side}" height="{side}" rx="{r:g}" fill="url(#ibg)"/>'
    edge = "" if kind == "square" else (
        f'<rect x="{pad+3}" y="{pad+3}" width="{side-6}" height="{side-6}" rx="{max(r-3,0):g}" fill="none" '
        'stroke="#FFFFFF" stroke-opacity="0.08" stroke-width="6"/>')
    if small:
        sc, cx, cy = 3.5 * side / s, 126, 138
    else:
        sc, cx, cy = 2.4 * side / s, 121.5, 148.7
    g = f'<g transform="translate(512 512) scale({sc:.4f}) translate({-cx} {-cy})">{mark("dark", small, uid="i")}</g>'
    return svg(s, s, bg + edge + g, ICON_BG)

# ------------------------------------------------------------------ social card
def social_svg():
    W, H = 1200, 630
    o = [f'<rect width="{W}" height="{H}" fill="url(#sbg)"/>']
    sc = 1.2
    o.append(f'<g transform="translate(105 150) scale({sc})">{mark("dark", uid="s")}</g>')
    wm, ww = wordmark("dark", 84, 520, 290)
    o.append(wm)
    o.append(T("Store screenshots, framed and localized", INTER_SB, 32, 522, 356, POLISH))
    o.append(T("One project, every store size, every language", INTER, 24, 522, 400, MUTED))
    o.append(f'<rect x="522" y="432" width="120" height="6" rx="3" fill="{STRAW}"/>')
    o.append(T("A Weird Brains project", INTER, 22, W - 60, H - 48, MUTED, anchor="end"))
    defs = GRADIENT + (f'<linearGradient id="sbg" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="{MILL_SCALE}"/>'
                       f'<stop offset="1" stop-color="{QUENCH}"/></linearGradient>')
    return svg(W, H, "".join(o), defs)

# ------------------------------------------------------------------ outputs
def write(path, text):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w") as fh:
        fh.write(text)
    return path

def render(svg_path, width, out, height=None):
    os.makedirs(os.path.dirname(out), exist_ok=True)
    cmd = ["rsvg-convert", "-w", str(width)] + (["-h", str(height)] if height else []) + [svg_path, "-o", out]
    subprocess.run(cmd, check=True)
    return out

def strip(png_path):
    """Re-save without metadata so builds are byte-stable."""
    im = Image.open(png_path)
    im.load()
    im.save(png_path, optimize=True)

def data_uri(path):
    return "data:image/png;base64," + base64.b64encode(open(path, "rb").read()).decode()

def sheet(icon_pngs, social_png):
    W, H = 2400, 1500
    o = [f'<rect width="{W}" height="{H}" fill="{QUENCH}"/>']
    o.append(T("Shotsmith brand", INTER_B, 44, 80, 96, POLISH))
    o.append(T("Temper: steel's tempering colours, straw to blue, as a fan of store screenshots. One source, many finishes.", INTER, 22, 80, 136, MUTED))
    o.append(T("Wordmark: Chakra Petch Bold, outlined. UI and body: Inter. Both SIL OFL 1.1.", INTER, 18, W - 80, 96, MUTED, anchor="end"))
    panels = [("dark", MILL_SCALE, 80, 180, 1140, 300), ("light", BRIGHT_STEEL, 80, 510, 1140, 300),
              ("black", "#FFFFFF", 80, 840, 555, 200), ("white", "#000000", 665, 840, 555, 200)]
    for v, bgc, x, y, w, h in panels:
        o.append(rrect(x, y, w, h, 24, f'fill="{bgc}"' + (f' stroke="{BORDER}" stroke-width="2"' if v == "dark" else "")))
        lk = lockup_svg(v)
        vw, vh = viewbox(lk)
        sc = min((w - 100) / vw, (h - 90) / vh)
        body = inner(lk).replace('id="temper"', 'id="temper"')
        o.append(f'<g transform="translate({x + (w - vw*sc)/2:.1f} {y + (h - vh*sc)/2:.1f}) scale({sc:.4f})">{body}</g>')
    ix, iy = 1290, 180
    o.append(T("App icon", INTER_SB, 20, ix, iy - 14, MUTED))
    o.append(f'<image x="{ix}" y="{iy}" width="400" height="400" href="{data_uri(icon_pngs[1024])}"/>')
    o.append(T("1024", INTER, 16, ix + 200, iy + 428, MUTED, anchor="middle"))
    x = ix + 440
    for s, dy in [(128, 272), (64, 336), (32, 368), (16, 384)]:
        o.append(f'<image x="{x}" y="{iy + dy}" width="{s}" height="{s}" href="{data_uri(icon_pngs[s])}"/>')
        o.append(T(str(s), INTER, 16, x + s / 2, iy + 428, MUTED, anchor="middle"))
        x += s + 36
    o.append(T("Social card 1200x630", INTER_SB, 20, ix, 650, MUTED))
    o.append(f'<image x="{ix}" y="666" width="740" height="388.5" href="{data_uri(social_png)}"/>')
    py = 1130
    o.append(T("Palette", INTER_SB, 20, 80, py - 14, MUTED))
    n = len(PALETTE)
    sw = (W - 160 - (n - 1) * 16) / n
    for i, (name, hx, use) in enumerate(PALETTE):
        x = 80 + i * (sw + 16)
        o.append(rrect(x, py, sw, 150, 14, f'fill="{hx}" stroke="{BORDER}" stroke-width="2"'))
        o.append(T(name, INTER_SB, 20, x, py + 184, POLISH))
        o.append(T(hx, INTER, 18, x, py + 210, MUTED))
        o.append(T(use, INTER, 16, x, py + 234, MUTED))
    return svg(W, H, "".join(o), GRADIENT)

def ico(pngs, out):
    imgs = [Image.open(pngs[s]).convert("RGBA") for s in (256, 128, 64, 48, 32, 24, 16)]
    imgs[0].save(out, format="ICO", sizes=[im.size for im in imgs], append_images=imgs[1:])

def main():
    for v in ("dark", "light", "black", "white"):
        sfx = "" if v == "dark" else f"-{v}"
        write(f"{SVG}/shotsmith-mark{sfx}.svg", mark_svg(v))
        write(f"{SVG}/shotsmith-wordmark{sfx}.svg", wordmark_svg(v))
        write(f"{SVG}/shotsmith-lockup{sfx}.svg", lockup_svg(v))
    icon = write(f"{SVG}/shotsmith-icon.svg", icon_svg())
    small = write(f"{SVG}/shotsmith-icon-small.svg", icon_svg(small=True))
    macos = write(f"{SVG}/shotsmith-icon-macos.svg", icon_svg("macos"))
    write(f"{SVG}/shotsmith-icon-square.svg", icon_svg("square"))
    social = write(f"{SVG}/shotsmith-social.svg", social_svg())

    # Linux hicolor theme: the small drawing up to 32 px, the full one above.
    pngs = {}
    for s in (16, 22, 24, 32, 48, 64, 128, 256, 512, 1024):
        src = small if s <= 32 else icon
        out = f"{PNG}/hicolor/{s}x{s}/apps/shotsmith.png" if s <= 512 else f"{PNG}/shotsmith-icon-1024.png"
        pngs[s] = render(src, s, out)
    os.makedirs(f"{PNG}/hicolor/scalable/apps", exist_ok=True)
    shutil.copy(icon, f"{PNG}/hicolor/scalable/apps/shotsmith.svg")

    # Windows .ico
    os.makedirs(f"{PNG}/windows", exist_ok=True)
    ico(pngs, f"{PNG}/windows/shotsmith.ico")

    # macOS: AppIcon.appiconset and shotsmith.icns from the inset drawing.
    aset = f"{PNG}/macos/AppIcon.appiconset"
    os.makedirs(aset, exist_ok=True)
    images, mac = [], {}
    for pt in (16, 32, 128, 256, 512):
        for scale in (1, 2):
            px = pt * scale
            name = f"icon_{pt}x{pt}{'@2x' if scale == 2 else ''}.png"
            mac[px] = render(macos, px, f"{aset}/{name}")
            images.append({"size": f"{pt}x{pt}", "idiom": "mac", "filename": name, "scale": f"{scale}x"})
    write(f"{aset}/Contents.json", json.dumps({"images": images, "info": {"version": 1, "author": "shotsmith"}}, indent=2) + "\n")
    Image.open(mac[1024]).save(f"{PNG}/macos/shotsmith.icns", sizes=[(s, s) for s in (16, 32, 64, 128, 256, 512, 1024)])

    # Favicons
    fav = f"{PNG}/favicon"
    os.makedirs(fav, exist_ok=True)
    shutil.copy(small, f"{fav}/favicon.svg")
    f16 = render(small, 16, f"{fav}/favicon-16.png")
    f32 = render(small, 32, f"{fav}/favicon-32.png")
    f48 = render(small, 48, f"{BRAND}/.favicon-48.png")
    imgs = [Image.open(p).convert("RGBA") for p in (f48, f32, f16)]
    imgs[0].save(f"{fav}/favicon.ico", format="ICO", sizes=[(48, 48), (32, 32), (16, 16)], append_images=imgs[1:])
    os.remove(f48)
    render(f"{SVG}/shotsmith-icon-square.svg", 180, f"{fav}/apple-touch-icon.png")
    render(icon, 192, f"{fav}/icon-192.png")
    render(icon, 512, f"{fav}/icon-512.png")

    # Social card, previews and the sheet
    social_png = render(social, 1200, f"{PNG}/social/shotsmith-social-1200x630.png")
    render(f"{SVG}/shotsmith-mark.svg", 512, f"{PNG}/shotsmith-mark-512.png")
    render(f"{SVG}/shotsmith-lockup.svg", 1200, f"{PNG}/shotsmith-lockup-dark.png")
    sheet_svg = write(f"{BRAND}/.sheet.svg", sheet(pngs, social_png))
    render(sheet_svg, 2400, f"{BRAND}/brand-sheet.png")
    os.remove(sheet_svg)

    # The editor's window icon, title bar mark and welcome screen lockups
    assets = os.path.join(REPO, "crates", "shotsmith-editor", "assets")
    os.makedirs(assets, exist_ok=True)
    shutil.copy(pngs[256], os.path.join(assets, "shotsmith-256.png"))
    small_mark = write(f"{BRAND}/.mark-small.svg", svg(256, 256, mark("dark", small=True, uid="t")))
    render(small_mark, 72, os.path.join(assets, "shotsmith-mark-72.png"))
    os.remove(small_mark)
    render(f"{SVG}/shotsmith-lockup.svg", 720, os.path.join(assets, "shotsmith-lockup-720.png"))
    render(f"{SVG}/shotsmith-lockup-light.svg", 720, os.path.join(assets, "shotsmith-lockup-light-720.png"))
    for f in os.listdir(assets):
        strip(os.path.join(assets, f))

    for root, _, files in os.walk(PNG):
        for f in files:
            if f.endswith(".png"):
                strip(os.path.join(root, f))
    strip(f"{BRAND}/brand-sheet.png")
    print("brand assets written to", BRAND)

if __name__ == "__main__":
    main()
