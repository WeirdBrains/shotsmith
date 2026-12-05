# Export

`shotsmith render` (see [Command line](cli.md)) renders every screen at every selected size and locale and
writes PNG files.

## Folder layout

```
out/
  app-store/
    ios-iphone-6.9/
      en/01-today.png
      en/02-activity.png
      de/01-today.png
  play-store/
    play-phone/en/01-today.png
    play-feature/en/01-today.png
```

`out/STORE/SIZE/LOCALE/NN-SCREEN.png`:

- `STORE` is `app-store` or `play-store`; `SIZE` is a size id from [Store sizes](store-sizes.md).
- `NN` is the screen's position among the screens that render at that size (1, 2, ...), so files sort in
  upload order. Filtering with `--screen` does not renumber.
- Only the sizes asked for are written. With no `--size`, the project's `export.sizes` is used, or the
  default set when that is empty.

## Which screens render at which size

A screen renders at every size except the opt-in ones (the Play feature graphic), unless its `sizes` list
says otherwise. See [Project format](project-format.md).

## Files are opaque RGB PNGs

Both stores reject images with an alpha channel, so Shotsmith always writes 8-bit RGB. Pixel sizes are the
exact store sizes, in portrait; `--landscape` swaps width and height for the sizes that allow it.

## Speed and repeatability

Images render in parallel (`--jobs`, default the number of CPU cores up to 8). Each screenshot is decoded
once and shared. Output does not depend on the job count. Re-running overwrites the files; it does not
delete other files in the output directory.

## In CI

```sh
shotsmith validate my-listing --strict
shotsmith render my-listing --out build/store --quiet
```

`validate --strict` fails on warnings too (missing translations, missing screenshots for a size). Because
rendering is deterministic, the images can be committed and diffed.

## Not yet

The fastlane layout (`fastlane/screenshots/<locale>/` and `fastlane/metadata/android/<locale>/images/`) is
planned for milestone 4 in [PLAN.md](../PLAN.md).
