# Releases

Shotsmith releases with the shared `weirdnet-release` tool from `weirdnet-project-helpers`, vendored in
[`scripts/weirdnet-release/`](../scripts/weirdnet-release) (never edit it here; change the helpers repo and
re-vendor) and configured in [`release.toml`](../release.toml). Versions follow semantic versioning: before
1.0 every new feature bumps the minor version and a fix the patch version.

## What a release ships

| Platform | Files | Signing |
|---|---|---|
| Linux x86_64, aarch64 | `tar.gz` and `zip` with both binaries, man pages, completions, the desktop entry, icons and `install.sh` (per-user install into `~/.local`); `deb`, `rpm` and Arch `pkg.tar.zst`, each as `shotsmith` (with the desktop entry and icons) and `shotsmith-standalone` (without); the Nix flake in the repo (`nix run github:WeirdBrains/shotsmith`) | Arch packages: detached gpg `.sig` |
| macOS Apple Silicon | `Shotsmith.app` (the editor, with `shotsmith` inside) in `zip` and `dmg`; `tar.gz` with both binaries, man pages and completions | ad-hoc (`codesign -s -`), not notarized |
| Windows x86_64, ARM64 | standalone `shotsmith-editor-…exe` and `shotsmith-…exe`; `zip` with both; per-user `msi` and `setup.exe` built with WiX 7 (install folder on the user's `PATH`, Start menu entry) | none |
| FreeBSD x86_64, aarch64 | `tar.gz` and `pkg` (the command line; the editor on x86_64) | none |
| OpenBSD x86_64, aarch64 | `tar.gz` (the command line) | none |
| crates.io | `shotsmith-core`, `shotsmith-cli` (`cargo install shotsmith-cli`), `shotsmith-editor` | — |
| TAUR | `shotsmith-bin` (the Linux tarball, repackaged) | — |

One `SHA256SUMS` covers every file on the release. Release files are minisign-signed by the Release workflow
when the repository has a `MINISIGN_SECRET_KEY` secret; without it the workflow skips signing with a notice.
No Apple Developer ID or Windows code-signing certificate is set up for WeirdBrains projects, so the macOS app
asks once on first open (right-click, Open) and Windows SmartScreen may warn about the installer.

The [Release workflow](../.github/workflows/release.yml) builds every row natively on GitHub-hosted runners
(Ubuntu 22.04 for glibc 2.35, so the Linux binaries run on Debian 12 and newer; `macos-15`; `windows-2022`
and `windows-11-arm`; FreeBSD and OpenBSD VMs through `cross-platform-actions`), runs `--version` and a
render with every binary, installs and removes the deb (Ubuntu), rpm (Fedora container), Arch (Arch container,
x86_64) and MSI packages, and checks that no runner path is in a binary.

## WiX

The Windows installers use WiX Toolset 7, which is licensed under the Open Source Maintenance Fee EULA v1.1
(https://docs.firegiant.com/wix/osmf/). [Weird Brains](https://weirdbrains.com) LLC accepted it on 2026-11-12,
so every `wix` command passes `-acceptEula wix7`. The WiX CLI MSI is pinned by version and SHA-256 in the
workflow.

## Cutting a release

Export a scratch `CARGO_TARGET_DIR` outside the checkout first (`release.toml` sets none, so no host path is
in the public repo).

1. `scripts/weirdnet-release/run --dry-run "Title" "More notes"`, then the same without `--dry-run`. It
   checks the tree, runs fmt, clippy and the tests, bumps the version (Cargo.toml, Cargo.lock, man pages),
   moves the CHANGELOG's Unreleased section, commits `release: vX.Y.Z`, tags `vX.Y.Z` (annotated), pushes
   main and the tag in one atomic push and publishes `shotsmith-core`, `shotsmith-cli` and
   `shotsmith-editor` to crates.io.
2. The tag starts the Release workflow. When it is green, download every artifact into `dist/`
   (`gh run download RUN -D dist/`, then move the files out of their folders).
3. Sign each Arch package on the release machine with the WeirdBrains package key (AGENTS.md):
   `gpg --detach-sign --local-user KEY dist/*.pkg.tar.zst`.
4. `scripts/weirdnet-release/run github X.Y.Z` creates the GitHub release with every file and `SHA256SUMS`;
   `scripts/weirdnet-release/run assets X.Y.Z` checks every platform's files are on it.
5. Update `packaging/arch/shotsmith-bin/PKGBUILD` (`pkgver`, `_ver`, both tarballs' sha256 from
   `SHA256SUMS`), regenerate `.SRCINFO` (`scripts/weirdnet-release/run taur-srcinfo
   packaging/arch/shotsmith-bin`) and `packaging/nix/release.json`; commit and push (the Nix workflow builds
   both flake packages on x86_64 and aarch64).
6. `scripts/weirdnet-release/run taur X.Y.Z --dry-run`, then without `--dry-run`, publishes the recipe to
   TAUR. Install it with `yay --aururl https://pkg.taur.weirdbrains.com --aurrpcurl
   'https://pkg.taur.weirdbrains.com/rpc?' -S shotsmith-bin`.
7. Set `latestVersion` in `site/lib/site.dart`; the download page links that release's files by name. Check
   every link resolves after the Pages deploy.

The first release (0.1.0) used `--first`, which releases the version already in the files.
