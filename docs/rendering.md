# Rendering

How one image is made. The renderer lives in `shotsmith-core` and is the only drawing code in the
project: the command line uses it today and the editor will use it for its live preview, so what you see
is what you export.

```
project + screen + store size + locale  ->  layout (a Scene)  ->  draw  ->  opaque RGB PNG
```

## Units

Every length in a project is a design unit, 1/1000 of the canvas width. At the iPhone 6.9" size (1320 px
wide) one unit is 1.32 px; at the Play phone size (1080 px wide) it is 1.08 px. A template therefore looks
the same at every size that has the same shape. In the side layout the unit is further multiplied by the
template's `side_scale` (default 0.5) so the same template fits the 1024 x 500 feature graphic.

## Layout

`template.layout` is `stack`, `side` or `auto`. `auto` chooses `side` when the canvas is wider than 1.2:1
(the Play feature graphic and Mac sizes) and `stack` otherwise.

**Stack.** The text block (headline, a gap, subtitle) sits at `text.margin_y` from the top, or from the
bottom with `"position": "end"`. The screenshot gets the rest of the canvas, minus `shot.padding` on each
side. With `"bleed": "none"` the screenshot is scaled to fit inside that area, keeping its aspect, and is
centered. With `"bleed": "edge"` (the default) it is as wide as the area allows, starts one padding below
the text and runs off the canvas edge, the "device rising from the bottom" look. If the screenshot is
short enough to fit entirely, it is centered instead, since there is nothing to bleed.

**Side.** The text sits in a column of `text.side_width` of the canvas (left for `start`, right for `end`),
vertically centered. The screenshot gets the other side and is placed the same way.

**Groups.** A screen with `group` screenshots places the whole group instead: side screenshots in
`overlap` and `fan` are 86% of the main one's height, mostly hidden behind it (about two thirds) and slightly lower (`fan`
also tilts them 8 degrees outwards); a `row` puts them side by side at the main one's height with a
small gap. The group's bounding box is fitted like a single screenshot, and every screenshot in it gets
its own frame, shadow and corner radius. The others are drawn first, so the main one is in front.

After placement the screenshot is scaled by `shot.scale` about its center, moved by `offset_x` and
`offset_y`, and tilted by `rotation` degrees about its center. Its rectangle is snapped to whole pixels so
edges stay sharp.

Text is laid out first with its font sizes and gap multiplied by `text.scale`; then, like the
screenshot's offset, `text.offset_x` and `text.offset_y` move the text without changing where the
screenshot goes.

## Panoramas

In a panorama (`panorama` on a screen) every member is laid out on its own canvas as usual, and then
drawn as one slice of a canvas as wide as all members together. The background, including gradient
dither, is computed over the wide canvas, so the slices join without a visible seam. Screenshots and
text of the other members that reach into a slice are drawn there too, in the same order, so a device
straddling the seam is cut exactly at the edge. Stores show the images side by side in order, which is
what makes the effect work; keep the screens in that order when exporting.

## Drawing order

1. Background: solid, linear or radial gradient, or image.
2. Drop shadow of the screenshot (or of its device frame's outline), blurred.
3. A built-in device frame's body and bezel (see [device frames](frames.md)).
4. The screenshot, clipped to a rounded rectangle, resized with a Lanczos filter to its exact pixel size
   (tilted screenshots are resampled bicubically).
5. The frame's parts over the screen (camera cutout), or a frame image.
6. The text scrim, if any.
7. Headline, then subtitle. Auto-colored text picks its color from the pixels drawn so far.
8. Badges: a callout's line and dot, the badge, its text.

Gradients are evaluated per pixel with an 8x8 ordered dither, so dark or subtle gradients do not show
banding. The shadow is a Gaussian approximated by three box blurs in integer arithmetic.

## Text

Text is shaped with cosmic-text (kerning, ligatures, line breaking, alignment) and rasterized with swash.

- The bundled font is **Inter** (SIL Open Font License 1.1) in Regular (400), SemiBold (600), Bold (700) and
  ExtraBold (800); the nearest weight is used for others. Inter covers Latin, Greek and Cyrillic.
- Add your own fonts under `fonts` in the project file (TTF or OTF, relative paths) and select them with
  `family`. This is also how you get CJK, Arabic, Hebrew or Indic scripts, and `shotsmith add-font` fetches
  recommended ones ([Localization](localization.md#fonts-and-scripts)). Characters the bundled font lacks use
  any other loaded font that has them, so a project font needs no `family` for its script. A family that is not loaded is an
  error that lists the loaded ones.
- System fonts are never read. Output therefore does not depend on what is installed, and a machine's font
  list never leaks into a render.
- Long text wraps inside the text block; newlines in a string start new lines.

### Rich text

Headlines and subtitles take a little inline markup, so one word or one line can stand out:

| Markup | Effect |
|---|---|
| `**strong**` | Two weight steps heavier (600 becomes 800) |
| `==accent==` | The style's `accent` color (drawn with the text color's alpha; without `accent`, the text color) |
| `^^big^^` | 1.35 times the size, with the line height to match |

Marks combine (`^^**Now**^^`) and may span lines, so `^^First line^^\nsecond line` styles a whole line.
A backslash makes the next `*`, `=`, `^` or `\` literal, and a marker that is never closed is plain text
(`2 ** 3`). The markup goes to translators as-is in [text exports](localization.md).

### Contrast, auto color and scrims

While drawing, Shotsmith samples the pixels under each line of text (background, screenshots and
scrim). When the contrast between the text and the worst tenth of them is below 3:1 (the WCAG minimum for
large text) the render notes it: `shotsmith render` prints a warning per screen and locale listing the
sizes, the editor's export window lists the notes, and the editor's Problems window shows the notes of
the preview on screen. Two fixes are built in:

- `auto_color` on a text style draws it white or near-black (`#111418`), whichever stands out more from
  what is under it, keeping the style's alpha. Accent spans keep their color.
- `scrim` on the text block draws a shape behind the text: a rounded `box` around the headline and
  subtitle (`padding` around the text, corner `radius`), or a `fade` band from the canvas edge beside the
  text, solid up to the far edge of the text and fading out over `padding`. The `color`'s alpha is the
  strength.

```json
"text": { "position": "start", "scrim": { "kind": "fade", "color": "#000000a0", "padding": 160 } }
```

### Fitting text

A translation can be much longer than the original. Limits make that visible, and can fix it:

- `max_lines` on a text style and `max_height` on the text block set limits. Text over a limit is noted
  (like low contrast: a `shotsmith render` warning, the editor's Problems window).
- `shrink` on the text block makes the text smaller in steps of 4% (down to 60% of its size) until it
  is within its limits, per screen, size and locale, so only the long translation shrinks.
- Without any limits Shotsmith still notes text that runs off the canvas, text that leaves less than
  35% of the height for the screenshot in the stack layout, and characters that no loaded font has a
  glyph for (with their script, for example Arabic), which would otherwise draw as boxes.

## Output format

PNG, 8-bit RGB, no alpha channel, because neither store accepts transparency. Backgrounds are always
opaque.

## Determinism

The same project and the same Shotsmith version give byte-identical PNGs: no clock, no randomness, no system
fonts, a fixed locale for shaping, a fixed PNG encoder setting, integer blur and fixed dither. Jobs render
independently, so the number of parallel jobs does not change the output (a test checks it). Output may
change between Shotsmith versions; the changelog says when.

## Sample screenshots

`shotsmith new` draws four sample screens of a fictional fitness app, "Trailmix", with this same renderer's
text and path code, at 1170 x 2532 (phone) and 1668 x 2388 (tablet). They are original artwork, with no
real app, brand or device imitated.
