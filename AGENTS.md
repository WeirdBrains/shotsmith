# Shotsmith agents

The collective `AGENTS.md` in `WeirdBrains/weirdnet-agents` is mandatory for this project and wins on
conflict. Read it first. This file only adds Shotsmith-specific rules.

- Shotsmith is an app. Crates are `shotsmith-*` and hold only Shotsmith code. If something turns out to
  be reusable across WeirdBrains projects, propose a `weirdnet-<thing>` crate rather than copying it.
- The render core (`shotsmith-core`) is the single source of truth for what an image looks like. The
  CLI and the editor are thin front ends: no layout, drawing or validation logic in them.
- Output is deterministic. Never read system fonts, the clock or randomness while rendering; load only
  the bundled font and the fonts a project lists.
- Never add Apple or Google device artwork or trademarked marks. Built-in device frames are our own
  generic vector drawings; user frame PNGs are the user's responsibility.
- Store sizes live in the catalog in `shotsmith-core` with their official source and verification
  date, and are mirrored in `docs/store-sizes.md`. Change both together.
- Exported images are always opaque RGB (neither store accepts alpha).
- Tests use temp directories and never touch real home or config directories. GUI launches and
  screenshots run only in a virtual display with a clean environment.
- Licensed BSD-3-Clause (`LICENSE`), copyright Weird Brains LLC; every crate sets
  `license = "BSD-3-Clause"`. The bundled Inter font keeps its own OFL license next to the font files.
- Public repo: no host names, IPs, home paths or secrets anywhere; refer to the owner as m3talsmith;
  link prose mentions of Weird Brains to <https://weirdbrains.com>.
- Build scratch for cargo goes to `CARGO_TARGET_DIR` outside the repo checkout; never let `target/` land
  in the checkout. The man pages in `man/` are generated (`shotsmith man --out man` and `shotsmith-editor --man-out man`); don't hand-edit them.
