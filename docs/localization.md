# Localization

Every headline and subtitle can differ per locale. One layout, one set of screenshots, any number of
languages.

## In the project file

```json
{
  "default_locale": "en",
  "locales": ["en", "de"],
  "screens": [
    {
      "id": "today",
      "screenshot": "assets/phone-today.png",
      "headline": { "en": "Your day at a glance", "de": "Dein Tag auf einen Blick" },
      "subtitle": "Steps, sleep and goals in one place"
    }
  ]
}
```

- A plain string is used for every locale (the subtitle above).
- A map gives one string per locale code. Codes are letters, digits, `-` or `_` (`en`, `pt-BR`, `zh_Hans`).
- `locales` lists what to export. Empty means only `default_locale`. If it is set it must include the
  default locale.
- When a locale has no entry, the default locale's text is used. `shotsmith validate` warns about each
  missing entry so gaps are visible in CI, and warns about text for a locale that is not in `locales`.

## On the command line

```sh
shotsmith render my-listing                    # every locale in the project
shotsmith render my-listing --locale de        # one locale
shotsmith render my-listing --locale en,de
```

Asking for a locale that is not in the project is an error.

## Per-locale screenshots and adjustments

A screen's `by_locale` entry changes it in one locale: a screenshot of the app in that language, its own
group or background, or a nudge (`shot` or `text` offsets and scale) for a longer translation. Unset fields
keep the screen's values. See the [project format](project-format.md#screens).

```json
"by_locale": { "de": { "screenshot": "assets/de/phone-today.png", "text": { "scale": 0.92 } } }
```

In the editor, switch the canvas to a locale other than the default: the Screen section shows
**Screenshot in LOCALE** with **Use a LOCALE screenshot…** (one image for every size in that locale) and
**Use the DEFAULT screenshot** to go back. Removing a locale removes its entries.

## Right-to-left locales

Arabic, Hebrew, Persian, Urdu and the other right-to-left languages (`ar`, `he`/`iw`, `fa`, `ur`, `ps`, `sd`,
`ug`, `yi`, `dv`, `ckb`, `ks`, `arc`, with or without a region) are shaped right to left by the text engine
(bidirectional text, with Latin words and numbers inside it, works too). With the template's `mirror_rtl`
(on by default) the layout follows: left- and right-aligned text swap, and the side layout's text column
moves to the other side, with the screenshot opposite. Centered text, offsets and panoramas are not
mirrored. Turn it off with `"mirror_rtl": false` or **Mirror for right-to-left** in the editor's Layout
section.

The bundled font has no Arabic or Hebrew letters: add a font that covers the script. A render notes
characters no loaded font has a glyph for, naming the script.

## Long translations

Set `max_lines` on the text styles or `max_height` on the text block and turn on `shrink`: text over a
limit is made smaller until it fits, only where it is too long. Without `shrink` it is noted instead. See
[fitting text](rendering.md#fitting-text).

## Translating: text export and import

Hand translators a file instead of the project. Every string has a key, `SCREEN.FIELD`
(`today.headline`, `today.subtitle`, and `today.badge-1` for the first badge).

```sh
shotsmith export-text my-listing --out text.csv               # every locale, one column each
shotsmith export-text my-listing --locale fr --out fr.json    # flat JSON for one locale
shotsmith export-text my-listing --locale fr --missing        # only what French still lacks
shotsmith import-text my-listing text.csv
shotsmith import-text my-listing fr.json --locale fr --dry-run
```

**CSV** (RFC 4180: quote cells with commas, quotes or line breaks; a byte order mark is ignored) has a
header row `key,en,de,...` with the default locale first, then one row per string:

```csv
key,en,de
today.headline,Your day at a glance,Dein Tag auf einen Blick
today.subtitle,"Steps, sleep and goals",
```

With `--locale fr` the CSV has the `key`, the default locale's column for reference, and `fr`.

**JSON** maps each key to its text per locale, or, with `--locale`, straight to that locale's text (the
flat shape most translation tools and services read):

```json
{ "today.headline": { "en": "Your day at a glance", "de": "Dein Tag auf einen Blick" } }
{ "today.headline": "Votre journée" }
```

Importing sets every non-empty cell; empty cells are skipped, so a partial file never removes text.
A locale the project lacks is added to `locales`. Keys that match no screen are listed as warnings and
ignored; a flat JSON file needs `--locale`. After an import the command lists how many strings are still
untranslated per locale. Strings that are one text for every locale (a plain string in the project file)
are exported in every column; importing a different text for one locale turns them into a per-locale map.

In the editor, **Translations…** in the Project section opens a grid of every string by locale, with
**Export text…**, **Import text…** (a flat JSON file is taken as the locale shown on the canvas) and an
**Only missing** filter.

## In the output

The locale is a folder level: `app-store/ios-iphone-6.9/de/01-today.png`. With `--layout fastlane` it is
mapped to the folder names `deliver` and `supply` use (`de` becomes `de-DE`, Hebrew `he` becomes `iw-IL` for
Play); see [Export](export.md#fastlane-layout).

## Fonts and scripts

The bundled font covers Latin, Greek and Cyrillic. For other scripts add a font to the project's `fonts` and
set `family` in the template's text styles. See [Rendering](rendering.md).
