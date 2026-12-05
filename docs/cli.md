# Command line

`shotsmith` is the batch front end of the render core. It does no layout or drawing itself: it loads a
project, plans the images and calls the core. The editor (planned) uses the same core.

Man pages, with every flag and environment variable, are in [man/](../man/): `shotsmith(1)`,
`shotsmith-render(1)`, `shotsmith-new(1)`, `shotsmith-validate(1)`, `shotsmith-sizes(1)`, `shotsmith-export-text(1)`,
`shotsmith-import-text(1)`, `shotsmith-check(1)`, `shotsmith-fonts(1)` and `shotsmith-add-font(1)`. They are generated
from the command definitions (`shotsmith man --out man`, a maintainer command), and a test fails when they
are out of date.

## Commands

### `shotsmith render PROJECT`

Renders every screen at every selected size and locale. `PROJECT` is a `shotsmith.json` file or a directory
that contains one. Output goes to `--out` in the folder layout described in [Export](export.md).

| Option | Meaning |
|---|---|
| `-o, --out DIR` | Output directory. Default `out`. Environment: `SHOTSMITH_OUT` |
| `-s, --size ID` | Only these size ids; repeat or comma-separate. Default: the project's `export.sizes`, or the default set |
| `-l, --locale LOCALE` | Only these locales. Default: every locale in the project |
| `--screen ID` | Only these screen ids. Default: every screen |
| `--layout LAYOUT` | `folders` (default) or `fastlane`, for deliver and supply ([Export](export.md#fastlane-layout)) |
| `--landscape` | Render portrait sizes in landscape |
| `-j, --jobs N` | Images rendered at once. Default: CPU cores, at most 8. Environment: `SHOTSMITH_JOBS` |
| `--dry-run` | Print the files that would be written; render nothing |
| `-q, --quiet` | Do not print one line per image |

The project is validated first: errors stop the render, warnings are printed and the render continues.
Written paths go to standard output (one per line) and the summary to standard error, so
`shotsmith render ... | xargs ...` works.

### `shotsmith new DIR`

Creates `DIR/shotsmith.json` and `DIR/assets/`. By default it is a complete example: four screens of a fictional
app, sample screenshots for phones and tablets drawn by Shotsmith, English and German headlines, and a feature
graphic. `--name NAME` sets the project name (default: the directory name); `--empty` creates a project with no
screens and no screenshots. It never overwrites an existing project file.

### `shotsmith validate PROJECT`

Reports errors and warnings (see [Project format](project-format.md#validation)). Exit status 1 if there are
errors, or warnings with `--strict`.

### `shotsmith check [DIR]`

Checks rendered images (default folder `out`) against the stores' limits: pixel size for the device,
no alpha, file size, and the number of images per device and locale ([Export](export.md#store-limits)).
Exit status 1 for wrong sizes, alpha or oversize files, and for count warnings with `--strict`.

### `shotsmith fonts [PROJECT]`

Lists the recommended font packs (id, family, scripts, download size) and their license. With a project it marks
the packs already installed and those the project's text needs. Downloads nothing.

### `shotsmith add-font PROJECT PACK...`

Downloads font packs into `assets/fonts`, checks them against their pinned checksums, saves the license and
`NOTICE.md`, and adds the files to the project's `fonts`. `--mirror DIR` reads the files from a folder instead of
downloading. See [Localization](localization.md#fonts-and-scripts).

### `shotsmith sizes`

Prints the size catalog: id, store, pixels, class, whether it is in the default set, and the pages it was
checked against, with the date ([Store sizes](store-sizes.md)). `--store app-store|play-store` filters;
`--json` prints machine-readable output.

### `shotsmith export-text PROJECT`

Writes every headline, subtitle and badge text for translators as CSV, JSON or Apple `.strings` ([Localization](localization.md#translating-text-export-and-import)).

| Option | Meaning |
|---|---|
| `-o, --out FILE` | File to write. Default: standard output |
| `-f, --format FORMAT` | `csv`, `json` or `strings`. Default: from the `--out` extension, else `csv` |
| `-l, --locale LOCALE` | Only this locale: flat JSON or `.strings` (default locale otherwise), or CSV with the default locale for reference |
| `--missing` | Only strings that still need a translation |

### `shotsmith import-text PROJECT FILE`

Reads translated text back into the project file. Empty cells are skipped; new locales are added;
unknown keys are reported and ignored.

| Option | Meaning |
|---|---|
| `-f, --format FORMAT` | `csv`, `json` or `strings`. Default: from the file extension |
| `-l, --locale LOCALE` | The locale of a flat JSON or `.strings` file (a `.strings` file in `LOCALE.lproj` names its own) |
| `--dry-run` | Report what would change; write nothing |

### `shotsmith completions SHELL`

Prints the completion script for `bash`, `zsh`, `fish`, `elvish` or `powershell`. With `--out DIR` it writes
the file under the name that shell looks for (`shotsmith.bash`, `_shotsmith`, `shotsmith.fish`). The Linux
packages already install the bash, zsh and fish scripts.

```sh
shotsmith completions bash > ~/.local/share/bash-completion/completions/shotsmith
shotsmith completions zsh --out ~/.zfunc
```

## Exit status

| Code | Meaning |
|---|---|
| 0 | Success |
| 1 | The command failed; the reason is printed to standard error as `shotsmith: error: ...` |
| 2 | Usage error (unknown option, missing argument) |

## Environment variables

| Variable | Meaning |
|---|---|
| `SHOTSMITH_OUT` | Default for `render --out` |
| `SHOTSMITH_JOBS` | Default for `render --jobs` |

Shotsmith reads no other environment variables, no configuration files, and no fonts outside the project.
