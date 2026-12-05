# Shotsmith

Turn raw app screenshots into finished App Store and Google Play listing images: padding, backgrounds,
rounded corners, shadows, headlines, and every store size in one go. A native Rust app and
command-line tool from [Weird Brains](https://weirdbrains.com). Website: [shotsmith.weirdbrains.com](https://shotsmith.weirdbrains.com/).

Status: the render core, the `shotsmith` command line, the `shotsmith-editor` desktop editor, device frames
and multi-screenshot layouts, localization and the fastlane export work (milestones 1 to 4). Packaging and
release are next. See [PLAN.md](PLAN.md) for the roadmap and design.

## What it makes

One project, every store size, every language. These are rendered from [examples/trailmix](examples/trailmix) by `shotsmith render`:

![Four iPhone 6.9-inch screenshots rendered from the example project](docs/images/iphone-set.png)

![The Google Play feature graphic rendered from the example project](docs/images/play-feature.png)

## The editor

`shotsmith-editor` shows each screen exactly as it will be exported (the preview is drawn by the same
renderer) and lets you drag, resize and tilt the screenshot and text, edit every property, add screens
by dropping screenshots on the window, reorder them, undo anything and export.

```sh
cargo install --path crates/shotsmith-editor
shotsmith-editor my-listing
```

![The Shotsmith editor](docs/images/editor.png)

See the [editor guide](docs/editor.md).

## Quick start

```sh
cargo install --path crates/shotsmith-cli          # or build with cargo build --release
shotsmith new my-listing                           # a project with sample screenshots
shotsmith render my-listing/shotsmith.json --out out
```

`out/` then holds opaque PNGs in folders by store, device and locale, for example
`out/app-store/ios-iphone-6.9/en/01-home.png`.

- `shotsmith sizes` lists the store sizes and where each one was checked.
- `shotsmith validate my-listing/shotsmith.json` checks a project (good for CI).
- `shotsmith render ... --size play-feature --locale de` renders a subset.
- `shotsmith render ... --layout fastlane --out my-app` writes the folders fastlane's `deliver` and `supply` upload from.
- `shotsmith check out` checks rendered images against the stores' size, alpha, file-size and count limits.
- `shotsmith export-text` and `import-text` round-trip the text through CSV, JSON or Apple `.strings` for translators.

## Documentation

The guides are in [docs/](docs/README.md): the [project format](docs/project-format.md), the
[editor](docs/editor.md), the [command line](docs/cli.md), [store sizes](docs/store-sizes.md), [rendering](docs/rendering.md),
[localization](docs/localization.md) and [export](docs/export.md). Man pages are in [man/](man/).

## Fonts

Shotsmith bundles Inter (SIL Open Font License 1.1, see
[the license](crates/shotsmith-core/fonts/Inter-OFL.txt)). It never reads system fonts, so output is the
same on every machine. A project can add its own fonts, and `shotsmith add-font` can download Noto Sans for
Arabic, Hebrew, Indic, Thai, Japanese, Korean and Chinese text on request (nothing is downloaded otherwise).

## Brand

The logo, icons and colours are described in [BRAND.md](BRAND.md).

## License

BSD-3-Clause, copyright Weird Brains LLC. See [LICENSE](LICENSE).
