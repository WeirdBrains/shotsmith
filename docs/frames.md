# Device frames

A frame draws a device around the screenshot: a phone, a tablet, a laptop, a desktop window, or a frame
image of your own. Frames are part of the screenshot style (`shot.frame`), so they can be set for every
screen in the template or for one screen as an override.

```json
"shot": {
  "padding": 110, "radius": 60, "scale": 1,
  "shadow": { "dx": 0, "dy": 30, "blur": 80, "color": "#00000066" },
  "frame": { "type": "auto", "cutout": "pill" }
}
```

## Built-in frames

The built-in frames are generic shapes that Shotsmith draws itself: rounded bodies, bezels, buttons and
camera cutouts. They are not drawings of any real product and contain no manufacturer artwork, so they
are safe to use in any store listing.

| `type` | Looks like |
|---|---|
| `none` | No frame (the default): the screenshot with its own rounded corners |
| `auto` | Picks `phone`, `tablet` or `laptop` from the screenshot's shape: landscape screenshots get a laptop, screenshots 1.6 times taller than wide get a phone, the rest a tablet. One template then frames phone, tablet and desktop screenshots correctly |
| `phone` | A modern phone: an even thin bezel, rounded corners following the screen, side buttons and an optional camera cutout |
| `classic-phone` | A phone with deep top and bottom bezels, a speaker slot and a round home button |
| `tablet` | A tablet with an even bezel and a camera dot |
| `laptop` | A laptop: a lid around the screen with a camera dot, and a base below it |
| `window` | A desktop app window with a title bar and three window buttons |

Fields for the built-in frames, all optional:

| Field | Meaning |
|---|---|
| `color` | Body color (for `window`, the title bar). Default `#2b2d31` |
| `bezel_color` | The face around the screen. Default `#060607` |
| `bezel` | Bezel thickness as a multiple of the usual thickness, 0.2 to 4. Default `1` |
| `cutout` | Phone camera cutout: `none` (default), `pill` (top center) or `hole` (a small round hole) |
| `buttons` | Side buttons on phones. Default `true` |

A built-in frame adapts to the screenshot: the screen inside it has exactly the screenshot's shape, and
the bezels are proportional to the screen's shorter side. `shot.radius` is the screen's corner radius;
the body's corners follow it. A camera cutout is drawn over the top of the screenshot, as on a real
device, so leave room for it in your status bar (screenshots taken on such a device already do).

## Frame images

Any PNG can be a frame: a device photo or drawing with a transparent screen area, for example.

```json
"frame": {
  "type": "image",
  "path": "assets/frames/my-phone.png",
  "screen": { "x": 64, "y": 60, "w": 1170, "h": 2532, "radius": 120 }
}
```

- `path`: the frame image, relative to the project directory.
- `screen`: where the screen is, in the frame image's pixels, with an optional corner `radius`.

The frame keeps its own shape. The screenshot fills the screen area, cropped evenly if its shape differs
a little, and the frame image is drawn on top of it, so a frame with a transparent screen shows the
screenshot through it and anything opaque over the screen (a notch, a reflection) stays visible. The
drop shadow follows the frame image's own outline.

In the editor, choosing **Frame image** asks for the file, copies it into `assets/frames/`, and finds
the screen area by looking for the transparent region around the image center. **Adjust screen area**
opens a window where you drag the box onto the screen or type exact numbers.

Validation reports an image frame without `path` or `screen`; rendering fails with a clear message if
the screen rectangle lies outside the image.

## Layout with a frame

Layout places the whole device where the screenshot would go: `padding`, `bleed`, `offset`, `scale` and
`rotation` apply to the device, and the editor's handles grab the device. The drop shadow is cast by the
device's outline.
