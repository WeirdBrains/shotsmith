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

## Fastlane layout

`shotsmith render --layout fastlane --out APP_REPO` writes the folders fastlane's `deliver` (App Store) and
`supply` (Google Play) upload from, under `APP_REPO/fastlane`:

```
fastlane/
  screenshots/                          deliver
    en-US/ios-iphone-6.9-01-today.png
    en-US/ios-ipad-13-01-today.png
    de-DE/ios-iphone-6.9-01-today.png
  metadata/android/                     supply
    en-US/images/phoneScreenshots/01-today.png
    en-US/images/sevenInchScreenshots/01-today.png
    en-US/images/tenInchScreenshots/01-today.png
    en-US/images/featureGraphic.png
```

This follows what the fastlane sources and docs say (checked 2026-12-05):

- `deliver` reads every PNG or JPEG in `fastlane/screenshots/LANGUAGE/`, tells the device apart by pixel size
  (every size in the catalog is one it recognizes) and uploads each device's images in file-name order, at
  most 10. The names lead with the size id and a two-digit position, so they sort in upload order, and
  they never end in `_framed`, which makes `deliver` skip the originals.
- `supply` reads `fastlane/metadata/android/LANGUAGE/images/`: a folder per kind of screenshot
  (`phoneScreenshots`, `sevenInchScreenshots`, `tenInchScreenshots`) in file-name order, and one
  `featureGraphic` file. `play-phone` and `play-phone-hd` share a folder, so only one of them can be
  exported at a time; the feature graphic is the first screen's.
- Locale names are fastlane's, not the project's: an exact match first (`en-GB`), then `en` to `en-US`,
  `de` to `de-DE`, `pt` to `pt-BR`, `zh-Hans` to `zh-Hans` (Play: `zh-CN`), `he` to `he` (Play: `iw-IL`),
  and any other language that has one entry in fastlane's list (`ja` is `ja` for `deliver`, `ja-JP` for
  Play). A region fastlane does not list (`en-NZ`) is an error: map it in `export.locale_map` (see
  [Project format](project-format.md#fastlane-locale-names)). Two locales that end up in one folder are an
  error too.

`shotsmith check APP_REPO` checks this layout as well as the default one.

## Which screens render at which size

A screen renders at every size except the opt-in ones (the Play feature graphic), unless its `sizes` list
says otherwise. See [Project format](project-format.md).

## Files are opaque RGB PNGs

Both stores reject images with an alpha channel, so Shotsmith always writes 8-bit RGB. Pixel sizes are the
exact store sizes, in portrait; `--landscape` swaps width and height for the sizes that allow it.

## Store limits

`shotsmith validate` warns when a size would get too many or too few screens, and `shotsmith render` notes a
file over a store's size limit. `shotsmith check DIR` checks a rendered folder (also one you edited or added to):

| Rule | App Store | Google Play |
|---|---|---|
| Images per device and locale | 1 to 10 | phone 2 to 8, tablets 4 to 8, feature graphic exactly 1 |
| Pixel size | one of the sizes App Store Connect lists for the display class, in either orientation | sides 320 to 3,840 px, long side at most 2.3 times the short; tablets 1,080 to 7,680 px at 9:16 or 16:9; feature graphic exactly 1024 x 500 |
| Alpha channel | not allowed | not allowed |
| File size | none stated | 8 MB; feature graphic 15 MB |

Wrong sizes, alpha and oversize files are errors; a count outside the limits is a warning (images past the
maximum are not uploaded). The editor's export window runs the same check after it writes.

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
