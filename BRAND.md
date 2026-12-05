# Shotsmith brand

![Shotsmith](brand/svg/shotsmith-lockup.svg)

Shotsmith frames and localizes app screenshots for the App Store and Google Play; a smith works metal
into a finished piece. The mark, **Temper**, is four store screenshots fanned from one point and coloured
like tempered steel, from straw through bronze and peacock to blue: one source, many finishes.

## Palette

| Colour | Hex | Use |
|---|---|---|
| Temper Blue | `#4C82F7` | Primary: buttons, links, selection, focus |
| Straw | `#F2CF6B` | Accent: one highlight per screen, the active item |
| Bronze | `#D9864A` | Mark only (and warnings in the editor) |
| Peacock | `#9A63E0` | Mark only |
| Quench | `#101217` | Dark background |
| Mill Scale | `#1B1E26` | Dark surfaces, panels |
| Polish | `#E8ECF3` | Text on dark |
| Bright Steel | `#EEF1F6` | Light background |
| Blued Ink | `#141822` | Text on light |

The four mark colours always appear in temper order (straw, bronze, peacock, blue), left to right.

## Theme tokens

Dark is the default theme. The editor's egui theme and the website use these values.

| Dark token | Value |
|---|---|
| `background` | `#101217` (Quench) |
| `surface` | `#1B1E26` (Mill Scale) |
| `surface-raised` | `#242833` |
| `border` | `#2A2F3A` |
| `text` | `#E8ECF3` (Polish) |
| `text-muted` | `#8D94A3` |
| `primary / link` | `#4C82F7` (Temper Blue) |
| `accent` | `#F2CF6B` (Straw) |
| `selection` | `#2A4A8F` |
| `warning` | `#D9864A` (Bronze) |
| `error` | `#FF5C70` |

| Light token | Value |
|---|---|
| `background` | `#EEF1F6` (Bright Steel) |
| `surface` | `#FFFFFF` |
| `surface-raised` | `#E3E8F0` |
| `border` | `#C9D0DC` |
| `text` | `#141822` (Blued Ink) |
| `text-muted` | `#5A6273` |
| `primary / link` | `#2457C9` (Temper Blue, darkened for contrast) |
| `accent` | `#A87A12` (Straw, darkened for contrast) |
| `selection` | `#C9D8FB` |
| `warning` | `#B0601F` |
| `error` | `#C8283C` |

## Typography

| Role | Font | License |
|---|---|---|
| Wordmark | Chakra Petch Bold, capitals, +6% tracking; "SMITH" in the temper gradient on dark, Temper Blue on light | SIL Open Font License 1.1 |
| Body and UI | Inter (the font the renderer bundles) | SIL Open Font License 1.1 |

The wordmark is converted to outlines in `brand/svg/`, so the SVGs need no font installed. The font file
used to draw it is in `brand/fonts/`; the licenses are in `brand/licenses/`.

## Files (`brand/`)

- `svg/`: `shotsmith-mark`, `shotsmith-wordmark`, `shotsmith-lockup` (horizontal), each in dark (default),
  `-light`, `-black` and `-white`; `shotsmith-icon` (rounded app icon), `shotsmith-icon-small` (heavier
  two-card drawing for 16 to 32 px and the favicon), `shotsmith-icon-macos` (inset on the macOS icon grid),
  `shotsmith-icon-square` and `shotsmith-social`. No raster images, no filters; the gaps between the cards
  are cut out with masks, so every mark works on any background.
- `png/hicolor/<size>/apps/shotsmith.png` (16 to 512) and `scalable/apps/shotsmith.svg` for Linux desktop
  icons; the launcher entry is [packaging/linux/shotsmith-editor.desktop](packaging/linux/shotsmith-editor.desktop).
- `png/macos/AppIcon.appiconset` and `png/macos/shotsmith.icns`, `png/windows/shotsmith.ico`.
- `png/favicon/`: `favicon.svg`, `favicon.ico`, 16 and 32 px PNGs, `apple-touch-icon.png`, 192 and 512.
- `png/social/shotsmith-social-1200x630.png`, `png/shotsmith-icon-1024.png`, `png/shotsmith-mark-512.png`,
  `png/shotsmith-lockup-dark.png`.
- `brand-sheet.png`: the overview sheet.
- `tool/build.py` draws all of the above, and the editor's window icon, title bar mark and welcome screen
  lockups in `crates/shotsmith-editor/assets/`. It needs Python with fontTools and Pillow, and
  `rsvg-convert`: `python3 brand/tool/build.py`.

![Brand sheet](brand/brand-sheet.png)

## Usage

- Keep clear space around the mark of at least one card's width on every side.
- Minimum size: the full mark 32 px high; below that use `shotsmith-icon-small` or `favicon.svg`. The lockup
  at least 140 px wide.
- On dark backgrounds use the default files, on light ones `-light`; for one-colour print `-black` or `-white`.
- Straw is a highlight, never body text or a large fill. Never reorder, recolour or stretch the cards.
