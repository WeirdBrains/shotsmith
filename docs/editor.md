# The editor

`shotsmith-editor` is the desktop app: open a project, see each screen exactly as it will be exported,
and change it by dragging on the canvas or in the inspector. It is a thin front end over the same core
as `shotsmith render`, so the preview, the project file it writes and the exported images are the
same ones the command line produces.

```sh
cargo install --path crates/shotsmith-editor
shotsmith-editor examples/trailmix          # a project directory or its shotsmith.json
shotsmith-editor                            # the welcome screen: new, open, recent
```

![The editor with the example project open](images/editor.png)

## The window

- **Title bar**: the Shotsmith mark, File, Edit, View and Help menus, the project name (with `*` when there are unsaved
  changes) and the window controls. The window has no system title bar: drag the title bar to move it,
  double-click it to maximize, and drag the window edges to resize. Window controls sit at the upper
  right (upper left traffic lights on macOS); under a tiling window manager on Linux and the BSDs
  (sway, i3, Hyprland, niri, river and others, detected from the environment) there is only a close
  button and no edge resizing.
- **Toolbar**: the store size shown on the canvas and Landscape, the locale, where style edits go
  (**All screens** or **This screen**, below), zoom (Fit, 50%, 100%), Undo, Redo and Export.
- **Layers** (left): Headline, Subtitle, Screenshot and Background of the current screen. Click one to
  select it; the canvas shows the selection and the inspector shows its properties.
- **Canvas** (middle): the preview.
- **Inspector** (right): every property of the selected layer, the current screen, the shared layout
  and the project.
- **Screens** (bottom): a thumbnail of every screen with Add screens, Move left, Move right, Duplicate
  and Remove.
- **Status bar**: the last message, unsaved changes, the number of validation problems (click it for
  the list) and how long the last preview took.

## The canvas

The preview is the core renderer's output at the size the canvas is displayed, uploaded as a texture,
so what you see is what export writes, just smaller. Selection outlines, handles and guides are drawn
over it from the scene geometry the renderer computed.

- **Click** a piece of text, the screenshot or the background to select it.
- **Drag** the screenshot or the text to move it. The screenshot's center and the text's center snap
  to the canvas's center lines; a pink guide shows when they do. Moving changes `offset_x` and
  `offset_y` of the screenshot style or the text block.
- **Resize** the screenshot with the round handle on its corner, and the text with the handle at the
  bottom right of the text block (`scale`). Both snap to 100%.
- **Tilt** the screenshot with the handle on the stem above (or below) it (`rotation`). It snaps to
  multiples of 15 degrees.
- **Zoom** with Ctrl (Cmd on macOS) and the mouse wheel or a pinch, or the toolbar; **pan** with the
  wheel or a middle or right drag. Ctrl+0 fits the canvas to the window again.

While you drag, the preview renders at half resolution so it keeps up; when you let go it renders at
full display resolution. Rendering happens on a worker thread and only the newest state is drawn, so
the window stays responsive. Thumbnails render on a second thread and are cached until their screen
changes.

The editor checks the project's files (screenshots, background and frame images, fonts) about once a
second. When one changes on disk, for example after you retake a screenshot or edit it in another
program, the preview and thumbnails re-render with the new file. That is not an edit, so it does not
mark the project as changed or add an undo step.

## All screens or this screen

Every screen shares the project's template (background, screenshot style, text styles, layout). The
toolbar's **Edit** switch decides where a style change goes:

- **All screens** writes the template. If the current screen had its own value for that property, the
  override is dropped so the change shows.
- **This screen** stores an override on the current screen only (`background`, `shot` and `text` on the
  screen in the [project format](project-format.md)). The inspector says which properties a screen
  overrides and has a button to go back to the template.

Text styles (font, weight, size, color, alignment, line height) and the layout are always shared.

## The inspector

- **Background**: solid color, linear gradient (angle, any number of stops), radial gradient (center,
  radius, any number of stops) or image (choose a file, cover or contain, dim, letterbox color). The
  presets below the properties set a ready-made background in one click.
- **Screenshot**: padding, corner radius, bleed, offset, scale, tilt and the drop shadow (offset, blur,
  color), with one-click tilt presets (straight, tilted or steep, left or right) and shadow presets
  (none, soft, deep, floating). **Device frame** picks a built-in frame (automatic, phone, phone with
  home button, tablet, laptop, desktop window) with its colors, bezel thickness, camera cutout and side
  buttons, or a frame image with its screen area. See [device frames](frames.md).
- **Headline** and **Subtitle**: font family (the bundled Inter or a project font), weight, size, color,
  auto color, accent color, alignment and line height; the scrim behind the text (none, box or fade,
  with color, padding and corners); and the text block's offset and scale. Text fields take
  `**strong**`, `==accent==` and `^^big^^` markup.
- **Screen**: id, headline and subtitle in the current locale (empty fields show the fallback text),
  in a locale other than the default its own screenshot for that locale (**Use a LOCALE screenshot…**),
  the sizes the screen renders at, and its screenshots: one for all sizes, or one per size class
  (`phone`, `tablet`, `wide`), each replaceable; and its **group**: up to two more screenshots shown
  with it (add, replace, remove); and its **badges** (add up to four, remove; text in the current
  locale, pill or label, position, size and colors, and **Points at the screenshot** for a callout). With a group, the Screenshot section has an **Arrangement** choice:
  overlap, fan or row. Clicking any screenshot in the group selects the screenshot and moves the
  whole group. **Panorama** makes this screen and the next ones share one wide background (see the
  [project format](project-format.md)); the members say which panorama they belong to, and their
  previews and thumbnails show the neighbors' screenshots reaching across the seams.
- **Layout**: auto, stack or side; the side layout scale; where the text sits and its margins, gap and
  column width; the maximum text height, **Shrink text to fit** and **Mirror for right-to-left**. The
  text styles have **Max lines**.
- **Project**: name, default locale, locales (add and remove; removing deletes that locale's text;
  **Translations…** opens a grid of every string by locale with text export and import, see
  [Localization](localization.md#translating-text-export-and-import)),
  fonts (add a TTF or OTF file, which is copied into `assets/fonts`, or open **Recommended fonts**, which downloads Noto Sans packs on request: see [Localization](localization.md#fonts-and-scripts)), and the default export sizes and
  orientation.

Lengths are in design units, 1/1000 of the canvas width, as everywhere in Shotsmith.

## Screens and files

**Add screens** asks for one or more PNG or JPEG files; dropping image files anywhere on the window does
the same. Each image is copied into the project's `assets/` folder (a file already inside the project
is used where it is) and becomes a new screen after the current one, named after the file. Dropping a
`shotsmith.json` opens that project instead.

Reorder screens by dragging a thumbnail sideways (a blue bar shows where it lands) or with Move left and
Move right. The order is the export order.

## Removing with Delete or Backspace

Anything with a Remove button can also be removed from the keyboard: click its row (the row is
highlighted), then press Delete or Backspace. This works for the current screen (click anywhere in the
thumbnail strip), background gradient stops (while there are more than two), per-size screenshots
(`phone`, `tablet`, `wide`; not the default), group screenshots, badges, locales (not the default) and
fonts. The key does exactly what the button does and is one undo step. A click outside the rows clears
the pick. After a removal nothing in the list is picked, except in the thumbnail strip, which stays
picked so the next press removes the screen that became current. The keys never remove anything while
a text field has the keyboard (Backspace edits the text) or while a dialog asks a question.

## Undo, saving and recovery

Every change can be undone (Ctrl+Z) and redone (Ctrl+Shift+Z or Ctrl+Y): a whole drag, a slider drag or
a text field edit is one step. **Save** writes `shotsmith.json`. **Save as** writes the project
elsewhere; when the new file is in another folder, the screenshots, fonts and images it uses are copied
there under the same relative paths (an existing different file in the way stops the save).

Unsaved work is written to `.shotsmith.json.autosave` next to the project every 30 seconds and when the
editor exits without saving. Opening the project again offers to restore it. Saving removes the file.
Before opening another project, creating one or quitting with unsaved changes, the editor asks whether
to save them.

## Problems

The status bar counts validation errors and warnings plus the notes of the preview on screen (such as
low text contrast); click it for the Problems window.

## Export

**Export** (Ctrl+E) picks the sizes, locales, orientation and output folder (by default `out` inside the
project folder) and renders with the same planner and renderer as `shotsmith render`, so the files and
folders are identical: `OUT/STORE/SIZE/LOCALE/NN-SCREEN.png`, opaque RGB PNG. It refuses to start while
the project has validation errors. "Save these sizes as the project's defaults" also stores the choice in
the project's `export` settings, which the command line uses too. "fastlane folders" writes the layout
that `deliver` and `supply` read. After an export the window lists the render notes and the store-limit
findings for the whole output folder. See [export](export.md).

## Keyboard shortcuts

| Keys | Action |
|---|---|
| Ctrl+N | New project |
| Ctrl+O | Open |
| Ctrl+S | Save |
| Ctrl+Shift+S | Save as |
| Ctrl+E | Export |
| Ctrl+Z | Undo |
| Ctrl+Shift+Z, Ctrl+Y | Redo |
| Ctrl+0 | Fit the canvas to the window |
| Delete, Backspace | Remove the picked row: a screen, gradient stop, screenshot, group screenshot, badge, locale or font |

On macOS use Cmd instead of Ctrl.

## Settings

The editor uses the Temper colours from [BRAND.md](../BRAND.md). The dark theme is the default;
**View > Theme** switches to the light theme or follows the system setting.

The editor remembers recent projects and the theme in its settings file in the user's configuration directory. It
never reads system fonts; only the bundled Inter and the fonts a project lists are used, so a project
looks the same on every machine.

## Testing

The editor's UI tests run headlessly with egui_kittest (`cargo test -p shotsmith-editor`): no window,
GPU or display server. They open the example project in a temporary directory, answer file dialogs
with canned paths and drive the UI through its accessibility tree and synthetic pointer events. Manual
runs and screenshots of the real window happen only in a virtual display (for example
`xvfb-run`) with a clean environment.
