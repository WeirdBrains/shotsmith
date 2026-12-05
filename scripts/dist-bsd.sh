#!/usr/bin/env bash
# Release build on FreeBSD or OpenBSD (the host architecture), into dist/:
#   shotsmith-VER-TRIPLE.tar.gz   bin/shotsmith, man pages, completions, licenses and install.sh (per-user
#                                 install into ~/.local)
#   shotsmith-VER-TRIPLE.pkg      FreeBSD only: a package (pkg create) installing into /usr/local
# The command line only by default; SHOTSMITH_EDITOR=1 adds shotsmith-editor (eframe with X11 and Wayland).
# Run it inside a FreeBSD or OpenBSD VM (the Release workflow uses cross-platform-actions). Set
# CARGO_TARGET_DIR to keep the build out of the checkout.
set -euo pipefail
cd "$(dirname "$0")/.."
root=$(pwd)
. scripts/dist-common.sh
triple=$(rustc -vV | sed -n 's/^host: //p')
case "$triple" in *-freebsd|*-openbsd) ;; *) echo "not a BSD host: $triple" >&2; exit 1 ;; esac
pkgs=(-p shotsmith-cli)
editor=
if [[ "${SHOTSMITH_EDITOR:-0}" == 1 ]]; then pkgs+=(-p shotsmith-editor); editor=editor; fi
# A distribution's Rust may be older than the workspace's rust-version; edition 2024 is what the code needs.
cargo build --release --locked --ignore-rust-version "${pkgs[@]}"
name="shotsmith-$ver-$triple"
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
stage_unix "$stage/$name" "$target_dir/release" $editor
pack "$stage" "$name" nozip

if [[ "$triple" == *-freebsd ]] && command -v pkg >/dev/null; then
  root_dir="$stage/pkgroot"
  mkdir -p "$root_dir/usr/local"
  cp -R "$stage/$name/bin" "$stage/$name/share" "$root_dir/usr/local/"
  put LICENSE "$root_dir/usr/local/share/licenses/shotsmith/LICENSE" 644
  put crates/shotsmith-core/fonts/Inter-OFL.txt "$root_dir/usr/local/share/licenses/shotsmith/Inter-OFL.txt" 644
  put README.md "$root_dir/usr/local/share/doc/shotsmith/README.md" 644
  (cd "$root_dir/usr/local" && find . -type f | sed 's|^\./||' | sort) > "$stage/plist"
  cat > "$stage/+MANIFEST" <<JSON
{
  "name": "shotsmith",
  "version": "$ver",
  "origin": "graphics/shotsmith",
  "comment": "Make App Store and Google Play screenshots from raw app screenshots",
  "desc": "Shotsmith turns raw app screenshots into finished store listing images, rendered at every App Store and Google Play size. https://shotsmith.weirdbrains.com",
  "maintainer": "m3talsmith@gmail.com",
  "www": "https://shotsmith.weirdbrains.com",
  "prefix": "/usr/local",
  "licenselogic": "single",
  "licenses": ["BSD3CLAUSE"],
  "categories": ["graphics"]
}
JSON
  mkdir -p "$stage/out"
  pkg create -M "$stage/+MANIFEST" -p "$stage/plist" -r "$root_dir" -o "$stage/out"
  made=("$stage"/out/shotsmith-*.pkg)
  [[ ${#made[@]} == 1 && -f "${made[0]}" ]] || { echo "pkg create made: $(ls "$stage/out")" >&2; exit 1; }
  mv "${made[0]}" "dist/$name.pkg"
fi
ls -l dist/
