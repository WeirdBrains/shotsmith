# Shotsmith plan

Shotsmith is a native Rust desktop app, with a command-line twin, that turns raw app screenshots into
finished App Store and Google Play listing images. You add screenshots, and Shotsmith surrounds them
with padding, a background and text (and later device frames, tilt and multi-shot layouts), then
renders every screen at every store size in one go. It is a [Weird Brains](https://weirdbrains.com)
project.

Decisions (m3talsmith, 2026-12-05): the name is **Shotsmith**; the editor is a **native Rust desktop
app** (not a web app); device frames are **our own drawn generic frames (vector, no Apple or Google
artwork) plus importing the user's own frame PNGs** with a configurable screen rectangle.

This file is the plan of record. It is updated as decisions change; dated progress lives in
[HANDOFF.md](HANDOFF.md) and shipped changes in [CHANGELOG.md](CHANGELOG.md).

## 1. Goals and non-goals

Goals

- Produce store-ready PNGs (right pixel sizes, no alpha channel) for the Apple App Store and Google
  Play from a handful of raw screenshots and a shared template.
- One project holds a set of screens (typically 5 to 10) that share one template, so a whole listing
  looks consistent. Per-screen overrides are the exception.
- Deterministic output: the same project file and the same Shotsmith version give byte-identical
  PNGs on every machine. This is what makes CI re-rendering and git-diffing of results possible.
- The editor preview is the renderer. There is no second drawing path, so what you see is what is
  exported.
- A project is plain JSON plus an assets folder. It diffs and merges in git, and the CLI re-renders
  it unattended.

Non-goals (for now)

- No cloud, accounts or telemetry. Shotsmith never uploads anything. (Uploading to App Store
  Connect and Google Play stays with fastlane or the store consoles; we only produce a layout those
  tools accept.)
- No capturing screenshots from simulators or devices. Bring your own screenshots.
- No Apple or Google trademarked device artwork. Built-in frames are generic.
- No video or app-preview editing.
- No general vector design tool. Shotsmith is a layout tool for listing images.

## 2. Users and workflows

1. **Designer-developer, interactive.** Opens the editor, drops in screenshots, picks a template,
   types headlines, tweaks padding and colors, watches all screens in a thumbnail strip, exports.
2. **Release engineer, unattended.** A project lives in the app's repo. CI runs
   `shotsmith render project.json --out build/store` after new raw screenshots are captured (for
   example by fastlane snapshot), and the images are attached to the release or uploaded.
3. **Localizer.** Adds a locale to the project, fills in its headlines (or imports a strings
   file), and exports every locale from the same layout.

## 3. Product model

### 3.1 Project

A project is a directory:

```
my-app/
  shotsmith.json        # the project file (versioned schema)
  assets/               # screenshots, background images, fonts, frame PNGs
    home.png
    ...
```

`shotsmith.json` carries `"schema": 1`. Newer schema numbers are refused with a clear error; older
ones are migrated on load and rewritten only when the user saves. Unknown fields are rejected, so
typos fail loudly. Asset paths are relative to the project directory and may not escape it.

Top level: `name`, `default_locale`, `locales`, `fonts` (extra font files), `template`, `screens`,
and `export` defaults (which sizes, orientation).

### 3.2 Template (shared by every screen)

- **Layout**: `stack` (text above or below the screenshot) or `side` (text beside it, for wide
  canvases such as the Play feature graphic), or `auto`, which picks from the canvas aspect ratio.
- **Background**: solid color, linear gradient (angle and stops), radial gradient (center, radius and
  stops), or an image
  (cover or contain, with an optional dim overlay).
- **Text**: a headline style and a subtitle style (font family, weight, size, color, alignment, line
  height), plus where the text block sits (top or bottom, margins, gap).
- **Screenshot**: padding around it, corner radius, drop shadow (offset, blur, color), offset,
  scale and tilt, and whether it bleeds off the canvas edge (the common "device rising from the
  bottom" look) or sits fully inside.
- **Device frame**: none, one of the built-in generic frames (or `auto`, by screenshot shape), or the
  user's frame PNG with its screen rectangle.

All lengths are in **design units**: 1 unit is 1/1000 of the canvas width. A template therefore
looks the same at 1320 px wide and at 2064 px wide. Colors are `#rrggbb` or `#rrggbbaa`.

### 3.3 Screens

A screen has an `id`, one screenshot per **size class** (`phone`, `tablet`, `wide`; a single path
works for all), localized `headline` and `subtitle` strings, and optional overrides of the
template's background and screenshot settings. A screen's `group` adds up to two screenshots shown with
the main one (overlap, fan or row), and `panorama` lets a screen and the next ones share one wide canvas.
Export order is the order in the file.

### 3.4 Store sizes

The export catalog is data, not code, so it can be updated when a store changes its rules. Every
entry records the store, device class, pixel size and the official source it was checked against
(see [docs/store-sizes.md](docs/store-sizes.md), verified 2026-12-05 against Apple's App Store
Connect screenshot specifications and Google's Play Console help).

| id | store | pixels | notes |
|---|---|---|---|
| `ios-iphone-6.9` | App Store | 1320 x 2868 | required size for the large iPhone display class |
| `ios-iphone-6.5` | App Store | 1284 x 2778 | Face ID large display class |
| `ios-iphone-6.3` | App Store | 1206 x 2622 | |
| `ios-iphone-5.5` | App Store | 1242 x 2208 | |
| `ios-ipad-13` | App Store | 2064 x 2752 | required if the app runs on iPad |
| `ios-ipad-11` | App Store | 1668 x 2420 | |
| `mac-2880` | App Store | 2880 x 1800 | Mac apps, 16:10 |
| `play-phone` | Google Play | 1080 x 1920 | 9:16 phone |
| `play-phone-hd` | Google Play | 1440 x 2560 | 9:16 phone |
| `play-tablet-7` | Google Play | 1152 x 2048 | 9:16 tablet |
| `play-tablet-10` | Google Play | 1620 x 2880 | 9:16 tablet |
| `play-feature` | Google Play | 1024 x 500 | feature graphic |

Default export set: `ios-iphone-6.9`, `ios-iphone-6.5`, `ios-ipad-13`, `play-phone`,
`play-tablet-7`, `play-tablet-10`, `play-feature`. Any size can be selected with `--size`. Landscape
is an export option for every size except the feature graphic.

Store rules the renderer enforces: Apple screenshots may not contain alpha or transparency, and
Google screenshots and feature graphic must be JPEG or 24-bit PNG without alpha. Shotsmith
therefore always flattens and writes opaque RGB PNGs.

### 3.5 Output

PNG files in folders by store, device and locale:

```
out/
  app-store/ios-iphone-6.9/en/01-home.png
  app-store/ios-iphone-6.9/de/01-home.png
  play-store/play-phone/en/01-home.png
  play-store/play-feature/en/01-home.png   # feature graphic: one per screen marked as feature
```

Since M4, a `--layout fastlane` option writes the fastlane `deliver` and `supply` directory layouts
(`fastlane/screenshots/<locale>/` and `fastlane/metadata/android/<locale>/images/...`) so the output
uploads as is.

### 3.6 Localization

Every text string is a map from locale to text (a plain string means "all locales"). The renderer
falls back to the default locale and reports missing translations. M4 added per-locale screens
(screenshots, groups, backgrounds, nudges), right-to-left mirroring, text import and export (CSV and JSON)
and the fastlane layout.

## 4. Architecture

A Cargo workspace, edition 2024, Rust 1.99 or newer, BSD-3-Clause, copyright Weird Brains LLC.

```
crates/
  shotsmith-core/    project model, validation, size catalog, layout, renderer, export planner,
                     sample-screenshot generator, bundled font. No UI, no clap.
  shotsmith-cli/     the `shotsmith` binary: render, new, validate, sizes (thin; no logic).
  shotsmith-editor/  (M2) the desktop editor, `shotsmith-editor` binary. Thin over the core.
```

Front ends are thin layers over the library and dispatch the same named actions (collective
AGENTS.md). Nothing that can be done in the editor is missing from the core, and the core is where
every test lives.

### 4.1 Render core

Pipeline for one image: `Project + Screen + SizeSpec + locale -> Scene -> pixels`.

1. **Layout** (`layout`): pure geometry. Works out the canvas rectangle, the text block rectangles
   (this needs shaping, so it uses the text engine for measuring) and the screenshot placement
   (rectangle, radius, rotation, shadow). The result is a `Scene`: a flat list of elements with
   their bounding boxes. The editor hit-tests and draws handles on the same `Scene`.
2. **Raster** (`render`): draws a `Scene` into a pixmap with the order background, shadow,
   screenshot, text, then flattens to opaque RGB.

Libraries:

- **tiny-skia** for 2D raster: paths, gradients, pattern fills, anti-aliased clipping. It is pure
  Rust and its output does not depend on the GPU or the OS.
- **cosmic-text** for text shaping and layout (wrapping, alignment, line height, fallback), using
  swash for glyph rasterization.
- **image** for decoding screenshots and encoding PNG.
- A small in-repo separable box-blur (three passes, integer arithmetic) for shadows, since
  tiny-skia has no blur. Integer maths keeps it deterministic.
- **Inter** (SIL Open Font License 1.1) is bundled in four weights (Regular, SemiBold, Bold,
  ExtraBold). Only bundled and project fonts are ever loaded. System fonts are never read, which is
  both what makes output reproducible and what keeps a machine's installed fonts private.
  Projects add their own fonts under `fonts`, which is also how CJK and Arabic text is supported.

Determinism rules: no system fonts, no clock, no randomness, no parallel reduction whose order
matters (jobs render independent images), one fixed PNG encoder setting. A test renders twice and
compares bytes. Output may differ between Shotsmith versions; the CHANGELOG says when.

### 4.2 CLI

```
shotsmith render PROJECT [--out DIR] [--size ID]... [--locale L]... [--screen ID]...
                         [--landscape] [--jobs N] [--dry-run] [--quiet]
shotsmith new DIR [--name NAME] [--empty]
shotsmith validate PROJECT [--strict]
shotsmith sizes [--store app-store|play-store] [--json]
```

Exit codes: 0 success, 1 failure (message on stderr), 2 usage error. `--dry-run` lists the files
that would be written. Environment: `SHOTSMITH_OUT` (default output directory) and `SHOTSMITH_JOBS`.
A man page is generated from the clap definitions and committed under `man/`; a test fails if it is
stale.

### 4.3 Editor (M2): egui with eframe

Choice: **egui via eframe**. Reasons, in order of weight:

1. **WYSIWYG is cheap.** The preview is the core renderer's RGBA output uploaded as a texture. egui
   exposes exactly that (`ColorImage` to texture) and lets us draw selection boxes, handles and
   guides over it in the same frame. The editor never reimplements drawing.
2. **Tool-style UI is its home ground.** Side panels (layers, inspector), a thumbnail strip,
   drag-and-drop of files, color pickers, sliders and text fields are all built in. An immediate
   mode UI also makes live property editing and undo (command stack) simple: the inspector edits
   the project model directly and the next frame re-renders.
3. **Portable to every row of the release matrix** that has a window system (Linux Wayland and
   X11, Windows x86_64 and arm64, macOS Apple Silicon, FreeBSD), built on winit, with a pure-Rust
   option (`glow` or `wgpu` back end).
4. **Chromeless window** (collective AGENTS.md): eframe supports undecorated windows with
   `ViewportBuilder::with_decorations(false)`, dragging via `ViewportCommand::StartDrag`, and
   resizing and window-control commands, so the editor draws its own title area and controls
   (close only under a tiling window manager on Linux, upper-left traffic lights on macOS,
   upper-right elsewhere).

Alternatives considered: **iced** (Elm architecture, retained widgets) has a nicer structure for
large apps, but custom canvas interaction, a texture-backed preview and drag handles take more
plumbing, and its text-input and color-picker widgets are thinner. **GPUI** (used by other Weird
Brains apps) is not published to crates.io in a form we can depend on from a public crate release
and has a heavier platform toolchain (Metal on macOS). **Tauri or a web view** is ruled out by the
"native Rust" decision. If egui's text editing or accessibility limits bite later, the core is
UI-independent and the editor can be swapped without touching it.

Rendering strategy: the editor renders the selected screen at preview scale (the exact export
pipeline at a smaller canvas) on a worker thread, debounced while dragging, with a full-resolution
render on release and for export. Thumbnails render at tiny scale in the background and are cached
by a hash of the screen's inputs.

## 5. Milestones

Each milestone ends with docs, CHANGELOG and HANDOFF updated in the same commits as the code, tests
passing, and the work pushed to main.

### M1: render core and CLI (done 2026-12-05)

- Repo, workspace, CI, docs skeleton, bundled font.
- Project model (schema 1), loading, validation, size catalog with sources.
- Layout and renderer: background (solid, linear gradient, image), screenshot with padding, corner
  radius and drop shadow, offset, scale and tilt, headline and subtitle text, `stack` and `side`
  layouts, bleed.
- Localized strings with default-locale fallback.
- Export planner and CLI (`render`, `new`, `validate`, `sizes`), output folders by store, device and
  locale, opaque RGB PNGs, parallel jobs.
- Generated sample screenshots (a fictional app drawn by us) and a ready-to-render example project.
- Man page, per-feature docs, tests (unit, pixel checks, determinism, CLI integration).

### M2: editor (done 2026-12-05)

- eframe app, chromeless window, project open, save, save as and recent projects.
- Canvas with the live (core-rendered) preview; drag the screenshot and text, snap guides, resize and
  rotate handles; zoom and pan.
- Layers panel, property inspector bound to the model, thumbnail strip of every screen with
  reordering, add and remove screens, drag screenshots in from the file manager.
- Undo and redo (command stack), autosave and crash recovery.
- Export dialog (sizes, locales) using the same export planner as the CLI.
- Headless UI tests (virtual display only, seeded demo project).
- Notes on what shipped: the editor edits "all screens" (template) or "this screen" (override) through a scope
  switch; text can be moved and scaled (new `offset_x`, `offset_y`, `scale` model fields); undo is a whole-project
  snapshot stack; autosave is a hidden sibling file. Deferred: font download (M4), a canvas drop target that
  replaces the screenshot (dropping adds screens; use Replace in the inspector). File-change detection in the asset
  cache came in M3.

### M3: frames, gradients, shadows, tilt, multi-shot (done 2026-12-05)

- Built-in generic vector frames (phone with notch or punch-hole, tablet, foldable, laptop) that we
  draw ourselves, parameterized by color and bezel.
- User frame PNGs with a configurable screen rectangle (and corner radius), with a visual picker in
  the editor.
- Radial gradients, gradient presets, background blur, multiple shadows, glow, borders.
- Multi-screenshot layouts: two or three devices overlapping, fanned, or side by side; a hero layout
  that spans adjacent screens (a panorama sliced across screens).
- Text: per-line styles, text-on-image contrast helpers, badges and callouts.
- Notes on what shipped: vector frames `phone` (pill or hole cutout, side buttons), `classic-phone` (home
  button), `tablet`, `laptop` and `window`, plus `auto`, which picks phone, tablet or laptop from the
  screenshot's shape, all with body and bezel colors and bezel thickness; frame images with a screen
  rectangle, automatic detection of the transparent screen and an editor window to drag it; radial and
  multi-stop gradients with presets; shadow and tilt presets; groups (`overlap`, `fan`, `row`) of up to
  three screenshots; panoramas over up to five screens; asset files are watched and reloaded. Deferred:
  a foldable frame, background blur, multiple shadows, glow and borders. The text items (per-line
  styles, contrast helpers, badges and callouts) moved to M4.

### M4: localization and fastlane export (done)

- Locales: add and remove in the editor; a Translations window and `export-text` / `import-text` for
  translators (CSV, and JSON nested or flat per locale), with `--missing`, `--dry-run` and locales added on
  import; per-locale screens (`by_locale`: screenshot, group, background, nudges); right-to-left mirroring.
- Text: fit limits (`max_lines`, `max_height`) with notes and auto-shrink, notes for text off the canvas
  and for characters no loaded font covers; the text items from M3: rich spans (`**strong**`,
  `==accent==`, `^^big^^`), auto text color, scrims and contrast notes, and badges and callouts.
- Fastlane: `--layout fastlane` for `deliver` (`fastlane/screenshots/LOCALE`) and `supply`
  (`fastlane/metadata/android/LOCALE/images`), verified against fastlane's sources and docs, with locale
  names mapped to fastlane's (`export.locale_map` for the rest).
- Store limits: `shotsmith check` (pixel sizes per device, alpha, file size, counts per device and locale),
  count warnings in `validate`, size notes on render and after an editor export.
- Fonts: `shotsmith fonts` and `add-font` (and an editor window) download Noto Sans packs for Arabic,
  Hebrew, Devanagari, Bengali, Tamil, Thai, Japanese, Korean and Chinese on request, verified against
  pinned checksums, with licenses and sources recorded.
- Deferred: the template library and `new --template NAME` (moves to M5 with packaging, or sooner on
  request); XLIFF import and export (Apple `.strings` landed in M5); canvas dragging for badges; mirroring offsets and
  panoramas for right-to-left locales.

### M5: packaging and release (done 2026-12-05, v0.1.0)

- Release through the shared `weirdnet-release` tool (`release.toml`, vendored copy).
- Platform matrix per the collective AGENTS.md: Linux x86_64 and aarch64 (tar.gz, Arch, deb, rpm,
  Nix, source), Windows x86_64 and aarch64 (zip and WiX installer), macOS Apple Silicon, FreeBSD and
  OpenBSD (the CLI always; the editor wherever eframe builds, recorded as opt-outs otherwise).
- Man pages and shell completions in packages, `.desktop` entry and icon for the editor, website.
- CI: fmt, clippy, tests on Linux; build smoke on the other platforms.
- crates.io publishing of `shotsmith-core` and `shotsmith-cli`.
- Shipped in [v0.1.0](https://github.com/WeirdBrains/shotsmith/releases/tag/v0.1.0): every platform above on
  x86_64 and ARM64 (macOS Apple Silicon only), the editor on FreeBSD x86_64 too; `shotsmith-core`, `shotsmith-cli`
  and `shotsmith-editor` on crates.io; `shotsmith-bin` on TAUR; Apple `.strings` and shell completions. Not signed
  for macOS Gatekeeper or Windows SmartScreen, and no minisign signatures yet (no keys in the project).

## 6. Quality bar

- Before every commit: `cargo fmt --check`, `cargo build`, `cargo clippy --all-targets -- -D
  warnings`, `cargo test`. New behaviour ships with tests.
- Docs, CHANGELOG and HANDOFF change in the same commit as the code.
- Tests use temp directories; they never read fonts, config or screenshots from the real home
  directory.
- GUI launches and screenshots (from M2 on) run only in a virtual display with a clean environment.
- Small commits, pushed straight to main, no pull requests, no skipped hooks.

## 7. Risks and open questions

- **Cross-platform byte-identical output.** tiny-skia and cosmic-text are pure Rust, but SIMD paths
  could in principle differ by CPU. M1 asserts determinism on one machine, and CI regenerates the
  example project on macOS, Windows and Linux arm64 and compares it byte for byte with the committed
  copy (it matched in the first run). If exports ever differ, the project moves to tolerance-based
  comparison and says so in the docs.
- **Store specs move.** Apple and Google change accepted sizes (Apple lists several sizes per
  display class; Google's tablet rules changed to 9:16 and 16:9). The catalog carries sources and a
  verification date, and `shotsmith sizes` prints them.
- **Text coverage.** The bundled font covers Latin, Greek and Cyrillic. CJK, Arabic, Hebrew and
  Indic scripts need a project font; since M4 `shotsmith add-font` downloads recommended OFL fonts
  on request (with `curl`, or from a folder with `--mirror`), and nothing is fetched otherwise.
- **Editor accessibility** in egui is limited; revisit in M2 and M5.
- **Foldable and Wear OS, Android XR, TV** Play sizes are out of scope until asked for.
