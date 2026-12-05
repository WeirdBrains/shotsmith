# Handoff

Running notes for whoever picks up Shotsmith next. Dated entries, newest first.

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
