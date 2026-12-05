# Project format

A Shotsmith project is a directory with a `shotsmith.json` file and the images it uses:

```
my-listing/
  shotsmith.json
  assets/
    phone-home.png
    ...
```

The file is plain JSON, written with two-space indentation and a trailing newline so it diffs and merges
well in git. `shotsmith new` creates a working example; `shotsmith validate` checks one.

## Rules

- `"schema": 1` is required. A file with a newer schema is refused with a message to upgrade Shotsmith.
- Unknown fields are errors, so a typo such as `"colour"` fails instead of being ignored.
- Asset paths (screenshots, background and frame images, fonts) are relative to the project directory, use
  forward slashes, and may not be absolute or contain `..`. Symlinks that leave the project directory
  are refused at render time. This is what makes it safe to render a project you did not write.
- **Lengths are design units**: 1 unit is 1/1000 of the canvas width. A headline of size 84 is 8.4% of the
  canvas width at every store size, so a template looks the same everywhere.
- **Colors** are `#rrggbb` or `#rrggbbaa`. Alpha is honored for text and shadows. Backgrounds are always
  rendered opaque (an alpha on a background color is ignored, with a validation warning).

## Top level

| Field | Meaning |
|---|---|
| `schema` | `1` |
| `name` | Project name |
| `default_locale` | Locale used when a string has no entry for the requested locale. Default `en` |
| `locales` | Locales to export. Empty means only the default locale |
| `fonts` | Extra font files (TTF, OTF) made available to text styles |
| `template` | The template shared by every screen (below) |
| `screens` | The screens, in export order |
| `export` | Defaults: `sizes` (size ids; empty means the default set), `landscape`, and `locale_map` (fastlane folder names for a locale, below) |

## Template

| Field | Meaning |
|---|---|
| `layout` | `auto` (default), `stack` (text above or below the screenshot) or `side` (text beside it). `auto` picks `side` when the canvas is wider than 1.2:1 |
| `side_scale` | Multiplier for every design unit in the side layout, so one template also fits the short feature graphic. Default `0.5` |
| `background` | Solid, linear or radial gradient, or image (below) |
| `headline`, `subtitle` | Text styles |
| `text` | Where the text block sits |
| `shot` | How the screenshot is drawn |
| `mirror_rtl` | In right-to-left locales swap left and right text alignment and the side layout's text column. Default `true`. See [localization](localization.md#right-to-left-locales) |

### Background

```json
{ "type": "solid", "color": "#101828" }
{ "type": "linear", "angle": 160, "stops": [ { "at": 0, "color": "#1b2a6b" }, { "at": 1, "color": "#6a3cc9" } ] }
{ "type": "radial", "center_x": 0.5, "center_y": 0.35, "radius": 0.6, "stops": [ { "at": 0, "color": "#3d4a8f" }, { "at": 1, "color": "#0b0d1a" } ] }
{ "type": "image", "path": "assets/bg.jpg", "fit": "cover", "dim": 0.25 }
```

- A linear gradient's `angle` is in degrees clockwise from "up": 0 runs bottom to top, 90 left to right,
  180 top to bottom. Stops need positions from 0 to 1 in increasing order; there can be any number of
  them (at least two). Gradients are rendered with a small ordered dither so dark gradients do not band.
- A radial gradient starts at the center (`center_x` and `center_y` are fractions of the canvas width and
  height, default `0.5`; values outside 0 to 1 put the center off the canvas) and reaches its last stop
  at `radius`, a fraction of the canvas diagonal (default `0.6`). Beyond that the last color continues.
- An image background `fit` is `cover` (scale to fill, crop the rest) or `contain` (fit inside, fill the
  rest with `color`). `dim` darkens it with a black overlay from 0 to 1 so text stays readable.

### Text styles

```json
{ "weight": 800, "size": 84, "color": "#ffffff", "align": "center", "line_height": 1.08 }
```

`family` is optional and defaults to the bundled Inter. The bundled weights are 400, 600, 700 and 800; other
weights use the nearest. `align` is `left`, `center` or `right`. Optional: `accent`, the color of
`==accent==` spans; `auto_color` (`true` draws the text white or near-black to match what is under
it); and `max_lines`, the most lines the text should wrap to. See [rich text and contrast](rendering.md#rich-text)
and [fitting text](rendering.md#fitting-text).

### Text block

| Field | Meaning |
|---|---|
| `position` | `start` (top in the stack layout, left in the side layout) or `end` (bottom or right) |
| `margin_y` | Distance from the canvas edge to the text (stack layout) |
| `margin_x` | Left and right margin |
| `gap` | Gap between headline and subtitle |
| `side_width` | Width of the text column as a fraction of the canvas width (side layout) |
| `offset_x`, `offset_y` | Nudge of the text after layout, in design units. Default `0`. The screenshot does not move |
| `scale` | Multiplier for the font sizes and the gap. Default `1` |
| `max_height` | Optional: the most height the headline, gap and subtitle should take, in design units |
| `shrink` | `true` makes text that breaks `max_height` or a style's `max_lines` smaller (down to 0.6 of its size) until it fits. Default `false` |
| `scrim` | Optional shape behind the text: `{ "kind": "box" or "fade", "color", "padding", "radius" }` (padding default 40, radius 28). See [rendering](rendering.md#contrast-auto-color-and-scrims) |

### Screenshot style

| Field | Meaning |
|---|---|
| `padding` | Space around the screenshot inside its area |
| `radius` | Corner radius |
| `shadow` | `{ "dx", "dy", "blur", "color" }`; a fully transparent color turns it off |
| `bleed` | `edge` (default): as wide as the area allows and running off the far edge, the "device rising from the bottom" look. `none`: fully inside the area, centered |
| `offset_x`, `offset_y` | Nudge after layout |
| `scale` | Scale about the screenshot's center |
| `rotation` | Tilt in degrees, clockwise, about the screenshot's center |
| `frame` | Device frame around the screenshot: `{ "type": "phone" }` and so on. See [device frames](frames.md). Default none |
| `arrangement` | How a screen's `group` screenshots sit around the main one: `overlap` (default; smaller, behind and to the sides), `fan` (the same, tilted outwards) or `row` (side by side at the same height) |

## Screens

```json
{
  "id": "activity",
  "screenshot": { "phone": "assets/phone-activity.png", "tablet": "assets/tablet-activity.png" },
  "headline": { "en": "Every step counts", "de": "Jeder Schritt zählt" },
  "subtitle": "See your week at a glance",
  "background": { "type": "solid", "color": "#0b3d2e" },
  "shot": { "rotation": -6, "offset_y": 40 },
  "sizes": ["phone", "tablet"]
}
```

- `id`: lowercase letters, digits, `-` and `_`; used in file names; unique.
- `screenshot`: one path for every size, or a map from a size id, a class (`phone`, `tablet`, `wide`) or
  `default` to a path. The lookup order is size id, then class, then `default`.
- `group`: up to two more screenshots (each a path or a map like `screenshot`) shown with the main one in
  a hero image, arranged by the shot style's `arrangement`. With two, the first goes left and the second
  right; one goes right. The group is fitted into the area one screenshot would use, and `offset`,
  `scale` and `rotation` move, size and tilt the whole group about the main screenshot. A group entry
  with no screenshot for a size is left out at that size (validation warns).
- `panorama`: the number of screens, starting with this one, that share one continuous canvas (1 to 5;
  default 1, an ordinary screen). The first screen's background (or the template's) is drawn once across
  all of them, so a gradient or image flows from one store image into the next, and a screenshot or text
  moved across a seam (with `offset_x`) appears on both sides. Each member keeps its own screenshot and
  text. A panorama must not run past the last screen or contain another panorama; a member's own
  background is ignored (validation warns).
- `headline`, `subtitle`: a plain string (same in every locale) or a map from locale to text. See
  [localization](localization.md).
- `background`, `shot`: optional overrides of the template. `shot` overrides field by field (a `frame`
  replaces the template's frame as a whole).
- `text`: optional override of the text block's `offset_x`, `offset_y` and `scale`, field by field
  (the editor writes it when you drag or resize text on one screen only).
- `sizes`: size ids, classes (`phone`, `tablet`, `wide`) or stores (`app-store`, `play-store`) this screen
  renders at. Without it a screen renders at every size except the opt-in ones. The Play feature graphic
  (`play-feature`) is opt-in: it renders only for screens that name it, because a listing has one feature
  graphic, not one per screen.
- `badges`: up to four badges or callouts drawn over everything else:

  ```json
  "badges": [
    { "text": { "en": "New", "de": "Neu" }, "x": 0.82, "y": 0.06 },
    { "text": "Tap to log", "kind": "label", "x": 0.3, "y": 0.62, "pointer": { "x": 0.7, "y": 0.4 },
      "color": "#ffffff", "text_color": "#101828" }
  ]
  ```

  `text` is localized like a headline (and takes the same markup). `x` and `y` place the badge's
  center as fractions of the canvas width and height, so it lands in the same spot at every size.
  `kind` is `pill` (default, fully round ends) or `label` (small corners). `size` (font size in design
  units, default 34), `weight` (700), `family` (default the headline's), `color` (fill, default
  `#ffd60a`) and `text_color` (`#111418`) style it. `pointer` makes it a callout: a line from the badge
  to a dot on the main screenshot, at fractions of the screenshot's width and height, so it follows the
  screenshot when it moves, scales or tilts. Validation warns when the text color has less than 3:1
  contrast with the fill. A badge with no text in a locale (or its fallback) is left out there.
- `by_locale`: what changes in one locale, by locale code. Each entry may set `screenshot` and `group`
  (the app's UI in that language; same forms as above, replacing the screen's), `background`
  (replacing it), and `shot` and `text` (applied field by field on top of the screen's own `shot` and
  `text`). Anything not set is the screen's. An entry for a locale the project does not export is
  reported, and its screenshots must cover every size the screen renders at, like the screen's own.

```json
"by_locale": {
  "de": { "screenshot": "assets/de/phone-activity.png", "text": { "scale": 0.9 } },
  "ar": { "screenshot": { "phone": "assets/ar/phone.png", "tablet": "assets/ar/tablet.png" } }
}
```

## Validation

`shotsmith validate` reports errors (the project cannot render) and warnings (it renders, but check). It
checks the schema, ids, locales, ranges, asset paths and that asset files exist, screenshot coverage for
every size a screen renders at, and missing translations.

## Fastlane locale names

`export.locale_map` names the fastlane folders a locale goes in, when `--layout fastlane` would not
choose the right ones (see [Export](export.md#fastlane-layout)):

```json
"export": { "locale_map": { "en-NZ": { "app_store": "en-AU", "play": "en-AU" } } }
```

`app_store` is a language `deliver` accepts as a folder name, `play` one Google Play takes; either can be left
out. A name that is not in fastlane's lists is a validation warning.
