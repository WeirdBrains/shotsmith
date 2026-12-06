# Changelog

All notable changes to Shotsmith are recorded here, in the [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) style.

## [Unreleased]

### Added

- Editor: Delete and Backspace remove the picked row wherever there is a Remove button (screens, gradient stops, per-size screenshots, group screenshots, badges, locales and fonts). Click a row to pick it; the key takes the same path as the button, is one undo step and never fires while typing in a text field.

### Changed

- Website download page links each platform's v0.1.0 files, the checksums, TAUR, Nix and crates.io installs.

## [0.1.0] - 2026-12-05

### Added

- Project plan ([PLAN.md](PLAN.md)).
- Project format (schema 1) with validation, localized text and per-screen overrides.
- Store size catalog for the App Store and Google Play, with sources and verification date.
- Deterministic renderer: solid, gradient and image backgrounds; padded, rounded, shadowed and tilted screenshots; headline and subtitle text with the bundled Inter font; stack and side layouts.
- Export of every screen at every size and locale as opaque RGB PNGs in store, device and locale folders.
- `shotsmith` command line with `render`, `new`, `validate` and `sizes`, and man pages.
- Example project with generated sample screenshots.
- Text block `offset_x`, `offset_y` and `scale`, with per-screen `text` overrides, so text can be moved and resized like the screenshot.
- Core support for interactive front ends: scene outlines (geometry for hit-testing), preview rendering at a reduced scale, and font engine reuse.
- `shotsmith-editor`, the desktop editor (egui): live preview drawn by the core renderer at display resolution (half while dragging) on worker threads; drag to move, handles to resize and tilt the screenshot and resize the text, snapping to the canvas center; layers panel; inspector for every project field (backgrounds, screenshot style, shadow, text styles and fonts, layout, screens, locales, export defaults) with edits applied to all screens or the current one; thumbnail strip with add, drop-to-add, drag-to-reorder, duplicate and remove; size and locale switchers; zoom and pan; undo and redo; save, save as (copies assets), recent projects, autosave and crash recovery; export dialog using the command line's export path; undecorated window with its own title bar and controls; man page and headless UI tests.
- Panoramas: `panorama` on a screen makes it and the next screens share one continuous background, with screenshots and text that cross a seam drawn on both images; editor support.
- Hero groups: a screen's `group` adds up to two more screenshots around the main one, arranged by `shot.arrangement` (`overlap`, `fan` or `row`), with editor support.
- Device frames (`shot.frame`): generic built-in phone, classic phone, tablet, laptop and desktop window frames drawn as vectors, with body and bezel colors, bezel thickness, camera cutout and side buttons, plus `auto`, which picks the device from the screenshot's shape; and frame images with a screen rectangle, automatic screen detection and a window in the editor to adjust it. Tilt and shadow presets in the editor.
- Radial gradient backgrounds (`"type": "radial"` with center, radius and any number of stops), and background presets in the editor.
- Asset files are watched: the renderer's image cache decodes a file again when it changes on disk, and the editor polls the project's files about once a second and re-renders when a screenshot, image or font changes.
- Text export and import for translators: `shotsmith export-text` and `shotsmith import-text` write and read every headline and subtitle as CSV or JSON (nested per locale, or flat for one locale), with `--missing`, `--dry-run` and new locales added on import; the editor's Translations window shows every string by locale and exports and imports the same files.
- Per-locale screen changes (`by_locale`): a screen can have its own screenshot, group and background in a locale, and screenshot and text nudges applied on top of its own; validated like the screen's own; per-locale screenshots in the editor.
- Rich text in headlines and subtitles: `**strong**`, `==accent==` (a text style's new `accent` color) and `^^big^^`, combinable and spanning lines, with backslash escapes.
- Text contrast: renders note text below 3:1 contrast against the pixels under it (`shotsmith render` warns per screen and locale; the editor shows the notes in Problems and the export window); `auto_color` on a text style picks white or near-black from what is under the text; a text block `scrim` (a rounded box or a fade from the edge) sits behind the text. Editor controls for all three.
- Text fit: `max_lines` on text styles and `max_height` on the text block are noted when broken, and the text block's `shrink` makes too-long text smaller (down to 60%) until it fits; renders also note text running off the canvas, text leaving little room for the screenshot, and characters no loaded font covers, by script. Editor controls.
- Right-to-left locales (Arabic, Hebrew, Persian, Urdu and others): left and right alignment and the side layout's text column are mirrored (template `mirror_rtl`, on by default).
- Badges and callouts (`badges` on a screen): localized pill or label badges placed by canvas fractions, with colors, size and weight, and an optional pointer to a spot in the screenshot that follows it; in text exports as `SCREEN.badge-N`; contrast and range validation; editor controls.
- Brand: the Temper mark, wordmark and app icon ([BRAND.md](BRAND.md)), with Linux hicolor icons, macOS `.icns` and icon set, Windows `.ico`, favicons and a social card in `brand/`; the editor window uses the icon, and `packaging/linux/shotsmith-editor.desktop` is its launcher entry.
- The editor is themed with the brand palette: a dark theme (Quench and Mill Scale surfaces, Polish text, Temper Blue for buttons, links and selection, Straw for the current screen) and a light theme, chosen in **View > Theme** and remembered; the mark in the title bar and the lockup on the welcome screen.
- Website at [shotsmith.weirdbrains.com](https://shotsmith.weirdbrains.com/) ([site/](site/README.md)): Jaspr, static, deployed to GitHub Pages; home with rendered example output and editor screenshots, download, docs and a store sizes page generated from [docs/store-sizes.md](docs/store-sizes.md).
- Store limits: `shotsmith check DIR` checks rendered images for each device's accepted pixel sizes, alpha, file size (Play 8 MB, feature graphic 15 MB) and counts per device and locale (App Store 1 to 10, Play phone 2 to 8, tablets 4 to 8); `validate` warns about counts, and renders note oversize files.
- Fastlane layout: `shotsmith render --layout fastlane` writes `fastlane/screenshots/LOCALE` for `deliver` and `fastlane/metadata/android/LOCALE/images/{phone,sevenInch,tenInch}Screenshots` and `featureGraphic` for `supply`, with locale names mapped to fastlane's (`export.locale_map` for the rest); `check` reads it; an option in the editor's export window.
- Recommended fonts, on request only: `shotsmith fonts` and `shotsmith add-font` (and the editor's Recommended fonts window) download Noto Sans packs for Arabic, Hebrew, Devanagari, Bengali, Tamil, Thai, Japanese, Korean and Chinese into `assets/fonts`, verified against pinned SHA-256 sums, with the license saved and the sources recorded in `assets/fonts/NOTICE.md`; `--mirror DIR` works offline; missing-glyph notes name the pack to add.
- Apple `.strings` text export and import (`--format strings`, and `.strings` files in the editor's Translations window): one locale per file, UTF-8 or UTF-16, with the locale taken from an Xcode `LOCALE.lproj` folder.
- `shotsmith completions SHELL` prints or writes shell completion scripts (bash, zsh, fish, elvish, PowerShell).
- Release packaging ([docs/RELEASES.md](docs/RELEASES.md)): Linux tarballs and zips with a per-user `install.sh`, deb, rpm and Arch packages (with the desktop entry, and standalone), a Nix flake, Windows zips, standalone exes and per-user WiX 7 installers, a macOS app, dmg and tarball, and FreeBSD and OpenBSD builds, for x86_64 and ARM64; released with the shared `weirdnet-release` tool.
- `export::run_report`, returning the render notes with the files.
- Core editing model for front ends: undo/redo history, documents (dirty tracking, save as with asset copying, importing files, autosave and recovery), hit-testing, drag and snap math, scoped style edits (all screens or this screen), screen list and locale operations.
