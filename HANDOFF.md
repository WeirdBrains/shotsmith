# Handoff

Running notes for whoever picks up Shotsmith next. Dated entries, newest first.

## 2026-12-06: Delete and Backspace remove picked rows

- m3talsmith asked for Delete and Backspace wherever the editor has a Remove button. New
  `shotsmith-editor` module `pick`: rows with a Remove button draw through `Picker::item`, a click in a row
  picks it, a click elsewhere clears it, and the key (read in `Editor::shortcuts`, consumed, skipped while
  `egui_wants_keyboard_input` or a modal is open) sets the same `remove` the button sets, so the code
  path and undo are shared. Covered: the screen strip (`Editor::remove_screen`, strip stays picked),
  gradient stops (more than two), per-size screenshots (not `default`), group screenshots, badges,
  locales (not the default) and fonts. Every place with a Remove button is covered; the locale screenshot's
  "Use the default screenshot", "Reset text position" and the export dialog's checkboxes are not Remove
  buttons and are left alone.
- Tests: `delete_and_backspace_remove_the_picked_item_wherever_there_is_a_remove_button` and
  `backspace_while_typing_edits_the_text_and_removes_nothing` in `tests/editor.rs`.

## 2026-12-05: milestone 5 done (first release, v0.1.0)

- Released [v0.1.0](https://github.com/WeirdBrains/shotsmith/releases/tag/v0.1.0) with the vendored
  `weirdnet-release` 0.5.1 (`cut --first`), following [docs/RELEASES.md](docs/RELEASES.md): tag `v0.1.0`
  (release commit 4d3e0ab); `shotsmith-core`, `shotsmith-cli` and `shotsmith-editor` 0.1.0 on crates.io; 39
  files plus `SHA256SUMS` on the GitHub release (`assets 0.1.0` all ok); the four Arch packages gpg-signed with
  the WeirdBrains package key; `shotsmith-bin` 0.1.0-1 on TAUR; PKGBUILD, `.SRCINFO` and
  `packaging/nix/release.json` carry the tarball sums (Nix workflow green).
- Builds: the Release workflow (tag run 47557725310) on GitHub runners; FreeBSD and OpenBSD in
  cross-platform-actions VMs (the arm64 VMs run emulated on x86 runners: about 30 minutes for FreeBSD and
  75 to 110 for OpenBSD). OpenBSD's packaged Rust is older than `rust-version`, so the BSD script passes
  `--ignore-rust-version`.
- Verified: artifacts scanned for private details; tarball `--version` and a render of the example; the amd64
  deb on Ubuntu 24.04; the x86_64 Arch package and `yay -S shotsmith-bin` from TAUR in an Arch container
  (both programs' `--version`, `new` and `render`); every download page link resolves.
- Not done: no minisign key (the minisign job skips); no Apple Developer ID or Windows code signing, as in the
  sibling projects; the site tools (`site/tool/*.py`, `brand/tool/build.py`) are Python, which the shared agent
  guidelines now ask to avoid where Rust works.
- Next release: `scripts/weirdnet-release/run --dry-run "Title"`, then steps 2 to 7 of the releases guide,
  including `latestVersion` in `site/lib/site.dart`.

## 2026-12-05: milestone 4 done (localization, fastlane, store limits, fonts)

- Commits on main, in order: text export and import (CSV and JSON) with the Translations window; per-locale
  screen changes; rich text, auto color, scrims and contrast notes; fit limits, auto-shrink and
  right-to-left mirroring; badges and callouts; store limits (`check`); the fastlane layout; recommended
  fonts; then the example, gallery, PLAN and this entry. See `git log`.
- What works: see the M4 section of [PLAN.md](PLAN.md) and the guides
  ([localization](docs/localization.md), [export](docs/export.md), [rendering](docs/rendering.md),
  [cli](docs/cli.md), [editor](docs/editor.md)).
- Design: strings are addressed `SCREEN.headline`, `.subtitle` and `.badge-N` (core `strings`); a
  per-locale override is merged over the screen by `Screen::for_locale`, so layout and validation see one
  screen; render notes (contrast, fit, missing glyphs, off canvas, store sizes) are collected per image and
  grouped per screen and locale in `export::Report`; the fastlane layout is only different paths (and
  locale names) from `export::plan`, so rendering is shared; `store::check_output` reads both layouts back
  from disk. Fonts are installed by `fonts::install` behind a `Fetcher` trait (curl, a mirror folder or a
  test double) and checked against SHA-256 sums pinned in `fonts_catalog.rs`.
- Fastlane facts used (fastlane sources and docs, 2026-12-05): `deliver` reads every PNG or JPEG in
  `fastlane/screenshots/LANGUAGE`, finds the device by pixel size and orders by file name; `supply` reads
  `fastlane/metadata/android/LANGUAGE/images/{phone,sevenInch,tenInch}Screenshots/*` and one
  `featureGraphic` file. Language lists are copied into `fastlane.rs`; update them with fastlane's.
- Checks run (Linux x86_64 only): fmt, clippy `-D warnings`, `cargo test --workspace` (kittest editor tests
  for every new window and control, CLI end-to-end for text, check, fastlane and fonts). Fonts were also
  installed from a local mirror of the real files and rendered in Arabic and Japanese; the live download path
  (`curl`) is exercised by the user's first `add-font`, not by tests. Screenshots were taken in a virtual X
  display with a clean environment.
- Known gaps: no XLIFF or Apple `.strings` import and export; no template library or `new --template`;
  badges cannot be dragged on the canvas; right-to-left does not mirror offsets or panoramas; contrast
  notes sample the rendered pixels, so they appear at render time and in the editor preview, not in
  `validate`; the example's orange stop was darkened so its headline passes the contrast note; the font
  download needs `curl` (or `--mirror`).
- Next: milestone 5 (packaging and release), and the deferred items above on request.

## 2026-12-05: milestone 3 done (frames, gradients, groups, panoramas)

- Commits on main: asset file watching, radial gradients and background presets, device frames, hero
  groups, panoramas, then the example project and gallery update. See `git log`.
- What works: generic vector device frames drawn by Shotsmith (phone, classic phone, tablet, laptop,
  window, and `auto` by screenshot shape) with colors, bezel, cutout and side buttons; frame images with a
  screen rectangle found automatically or set in the editor's "Frame screen area" window; radial and
  multi-stop gradients and presets; tilt and shadow presets; `group` screenshots arranged as overlap, fan
  or row; `panorama` screens sharing one background with screenshots and text crossing the seams; the core
  image cache reloads files changed on disk and the editor polls for changes once a second. Guides:
  [docs/frames.md](docs/frames.md), [docs/project-format.md](docs/project-format.md),
  [docs/rendering.md](docs/rendering.md), [docs/editor.md](docs/editor.md).
- Design: the frame is part of the screenshot style; layout places the whole device (the outline and the
  editor's handles grab the device) and the screen rectangle inside it, so frames need no special cases in
  the editor. Groups are fitted as one bounding box and transformed about the main screenshot. A panorama
  member renders its own slice: gradients take a span (wide canvas width and offset) and the dither uses
  the wide canvas's columns, so slices join exactly. Renders without the new fields are byte-identical to
  M2.
- Checks run (Linux x86_64 only): fmt, clippy `-D warnings`, `cargo test --workspace` including new pixel
  tests for frames, groups and panoramas and kittest editor tests for frames, groups and panoramas. The
  examples and gallery were regenerated and the editor screenshot retaken in a virtual X display.
- Known gaps: no foldable frame; frames are generic shapes on purpose (no manufacturer artwork); background
  blur, multiple shadows, glow and borders were not done; a panorama ignores members' own backgrounds; the
  frame screen area window has no zoom.
- Next: milestone 4 (localization and fastlane export).

## 2026-12-05: milestone 2 done (editor)

- Commits on main: core text pose and scene outlines, core editing model (history, documents, hit-testing,
  drags, scoped edits), then the `shotsmith-editor` crate with docs, man page, CI step and screenshot.
  See `git log`.
- What works: open, save, save as, new project, recent projects, recovery from autosave; canvas preview from
  the core renderer (half scale while dragging, full on release); drag, scale and rotate the screenshot, drag
  and scale text, with snap guides; layers panel; inspector for every M1 model field; thumbnail strip with
  add, duplicate, remove and reorder (buttons or sideways drag); size and locale switchers; import by file
  dialog and drag-and-drop; undo and redo; export dialog that runs the same planner and runner as the CLI.
  Guide: [docs/editor.md](docs/editor.md).
- Design: the editor is thin. Editing logic lives in core `edit`, `document` and `history` with unit tests;
  previews render on worker threads with a latest-wins mailbox. Window is undecorated and draws its own bar
  (close only under tiling window managers, detected from environment variables).
- Checks run (Linux x86_64 only): fmt, clippy `-D warnings`, `cargo test --workspace` (13 editor tests using
  egui_kittest, headless without a GPU). Screenshots were taken in a virtual X display with a clean
  environment, never the live desktop. Not tested: macOS and Windows runs of the editor, real file dialogs
  (tests use scripted dialogs), Wayland-native behavior, high-DPI.
- Known gaps: font download (M4); no canvas drop target to replace a screenshot; asset cache ignores files
  changed on disk (fixed in M3); accessibility is limited to what egui exposes.
- Maintainer notes: the editor man page is generated with `shotsmith-editor --man-out man` and a test fails
  if it is stale. egui's default fonts lack many symbols (arrows, bullets) and kittest panics on missing
  glyphs, so use plain text labels.
- Next: milestone 3 (frames, radial gradients, multi-shot layouts).

## 2026-12-05: milestone 1 done (render core and CLI)

- Commits on main: plan and docs skeleton, project model and size catalog, renderer/export/samples,
  CLI/man pages/example, CI and gallery. See `git log`.
- What works: `shotsmith new`, `render`, `validate`, `sizes`. The example project (`examples/trailmix`,
  four screens, English and German, plus a feature graphic) renders 50 images in about 3 seconds.
  Output is opaque RGB PNG in `store/size/locale/NN-screen.png` folders.
- Store sizes were checked on 2026-12-05 against Apple's App Store Connect screenshot specifications and
  Google's Play Console help ([docs/store-sizes.md](docs/store-sizes.md)). Apple lists several accepted
  pixel sizes per display class; the catalog uses the newest. Google's tablet rules are now 9:16 or 16:9
  between 1,080 and 7,680 px, so the 7-inch and 10-inch entries are conventional small and large choices.
- Checks run: `cargo fmt --check`, `cargo build`, `cargo clippy --all-targets -- -D warnings`,
  `cargo test` (about 95 tests: unit, pixel checks, determinism, CLI end to end, man pages current,
  example current), on Linux x86_64 only.
- Cross-platform: CI also runs the tests on macOS (Apple Silicon), Windows x86_64 and Linux arm64 as
  non-blocking jobs. The test that regenerates the example project and compares its sample screenshots
  byte for byte with the committed copy (made on Linux x86_64) passed on all of them, which is early
  evidence that rendering is identical across those platforms. Not yet compared: full-size store exports.
- Not tested: non-Latin scripts with a project font;
  very large screenshots (limit 16,384 px a side).
- Editor choice (egui via eframe) is decided in [PLAN.md](PLAN.md) section 4.3 but not started. The
  editor crate will be `shotsmith-editor` because the `shotsmith` binary name belongs to the CLI.
- Next: milestone 2, the editor. Start with a preview that uploads `Renderer::draw` output as a texture,
  and use `layout::Scene` rectangles for hit-testing and handles.
- Maintainer notes: man pages are generated (`shotsmith man --out man`) and a test fails if they are
  stale, including after a version bump. Regenerate `examples/trailmix` with
  `shotsmith new examples/trailmix --name Trailmix` if rendering of the sample art changes.

## 2026-12-05: repository created, plan written

- Repo created with the plan of record ([PLAN.md](PLAN.md)), license, agents rules and docs
  skeleton.
