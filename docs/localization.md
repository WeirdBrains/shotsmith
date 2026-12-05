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

## In the output

The locale is a folder level: `app-store/ios-iphone-6.9/de/01-today.png`.

## Fonts and scripts

The bundled font covers Latin, Greek and Cyrillic. For other scripts add a font to the project's `fonts` and
set `family` in the template's text styles. See [Rendering](rendering.md).

## Not yet

Per-locale screenshots, right-to-left layout checks, strings import and export, and the fastlane folder
layout are planned for milestone 4 in [PLAN.md](../PLAN.md).
