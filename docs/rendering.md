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
6. Headline, then subtitle.

Gradients are evaluated per pixel with an 8x8 ordered dither, so dark or subtle gradients do not show
banding. The shadow is a Gaussian approximated by three box blurs in integer arithmetic.

## Text

Text is shaped with cosmic-text (kerning, ligatures, line breaking, alignment) and rasterized with swash.

- The bundled font is **Inter** (SIL Open Font License 1.1) in Regular (400), SemiBold (600), Bold (700) and
  ExtraBold (800); the nearest weight is used for others. Inter covers Latin, Greek and Cyrillic.
- Add your own fonts under `fonts` in the project file (TTF or OTF, relative paths) and select them with
  `family`. This is also how you get CJK, Arabic, Hebrew or Indic scripts. A family that is not loaded is an
  error that lists the loaded ones.
- System fonts are never read. Output therefore does not depend on what is installed, and a machine's font
  list never leaks into a render.
- Long text wraps inside the text block; newlines in a string start new lines.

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
