#!/usr/bin/env bash
# Release build for Linux on the host architecture (x86_64 or aarch64), into dist/:
#   shotsmith-VER-ARCH-unknown-linux-gnu.tar.gz and .zip   bin/shotsmith and bin/shotsmith-editor, man pages,
#       completions, desktop entry and icons, licenses, install.sh (per-user install into ~/.local)
#   shotsmith_VER-1_ARCH.deb, shotsmith-VER-1.ARCH.rpm, shotsmith-VER-1-ARCH.pkg.tar.zst
#       the desktop form: both binaries, the desktop entry and icons, man pages and completions
#   shotsmith-standalone_..., the same packages without the desktop entry and icons
# The packages are made with nfpm (packaging/nfpm/); without nfpm on PATH only the archives are made.
# The Arch packages are gpg-signed afterwards on the release machine (docs/RELEASES.md), not here.
# Set CARGO_TARGET_DIR to keep the build out of the checkout.
set -euo pipefail
cd "$(dirname "$0")/.."
root=$(pwd)
. scripts/dist-common.sh
arch=$(uname -m)
cargo build --release --locked -p shotsmith-cli -p shotsmith-editor

name="shotsmith-$ver-$arch-unknown-linux-gnu"
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
stage_unix "$stage/$name" "$target_dir/release" editor
pack "$stage" "$name"

if command -v nfpm >/dev/null; then
  case "$arch" in x86_64) deb_arch=amd64 ;; aarch64) deb_arch=arm64 ;; *) echo "unknown arch $arch" >&2; exit 1 ;; esac
  export SHOTSMITH_VERSION="$ver" SHOTSMITH_ARCH="$deb_arch" SHOTSMITH_BUNDLE="$stage/$name"
  for cfg in shotsmith shotsmith-standalone; do
    # Expand ${SHOTSMITH_*} here so nothing depends on which fields nfpm expands itself.
    envsubst '${SHOTSMITH_VERSION} ${SHOTSMITH_ARCH} ${SHOTSMITH_BUNDLE}' < "packaging/nfpm/$cfg.yaml" > "$stage/$cfg.yaml"
    for p in deb rpm archlinux; do
      nfpm package --config "$stage/$cfg.yaml" --packager "$p" --target dist/
    done
  done
else
  echo "nfpm not found: archives only (no deb, rpm or pkg.tar.zst)" >&2
fi
ls -l dist/
