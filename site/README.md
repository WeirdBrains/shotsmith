# Shotsmith site

The site at [shotsmith.weirdbrains.com](https://shotsmith.weirdbrains.com/): Jaspr in static mode, deployed to
GitHub Pages by [the Pages workflow](../.github/workflows/pages.yml) on every push to `main` that touches the site,
the docs it is generated from or the brand files (same pattern as the other Weird Brains sites).

```sh
dart pub global activate jaspr_cli 0.24.0-beta.1
dart pub get
jaspr serve                                                  # local
jaspr build --sitemap-domain https://shotsmith.weirdbrains.com
```

## Hosting

`web/CNAME` holds the custom domain, so the build serves from `/`. DNS has a `CNAME` record of `shotsmith` to
`weirdbrains.github.io`; the repository's Pages settings use GitHub Actions as the source, with the custom domain
and Enforce HTTPS.

## Content

- The store sizes page is generated from the catalog table in [docs/store-sizes.md](../docs/store-sizes.md):
  `python3 tool/gen_sizes.py` (CI runs it with `--check`).
- `web/images/gallery/` holds images rendered by `shotsmith render` from [examples/trailmix](../examples/trailmix),
  the same as `docs/images/`.
- `web/images/editor/` holds screenshots of the built editor, taken in a private Xvfb display with a clean
  environment and the example project in a temporary folder, never on a live desktop.
- Brand files (`favicon.*`, `images/shotsmith-*.svg`, icons, `images/social.png`) are copies from
  [brand/](../brand/) ([BRAND.md](../BRAND.md)).

## Checks

CI runs `dart analyze`, `python3 tool/gen_sizes.py --check` and `python3 tool/check_links.py` (every reference to
another document or URL in the page sources and READMEs is a link).
