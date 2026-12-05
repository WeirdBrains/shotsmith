#!/usr/bin/env bash
# Release build for macOS on Apple Silicon (aarch64 only), into dist/:
#   shotsmith-VER-aarch64-apple-darwin.zip and .dmg   Shotsmith.app (the editor) with shotsmith (the command
#       line) in Contents/MacOS, so the app folder carries both
#   shotsmith-VER-aarch64-apple-darwin.tar.gz          bin/shotsmith and bin/shotsmith-editor, man pages,
#       completions, licenses and install.sh (per-user install into ~/.local)
# The app is ad-hoc signed (codesign -s -), not Developer ID signed or notarized (no Apple signing
# identity is set up for WeirdBrains projects): Gatekeeper asks the first time (right-click, Open).
# Set CARGO_TARGET_DIR to keep the build out of the checkout.
set -euo pipefail
cd "$(dirname "$0")/.."
root=$(pwd)
. scripts/dist-common.sh
export MACOSX_DEPLOYMENT_TARGET="${MACOSX_DEPLOYMENT_TARGET:-11.0}"
t=aarch64-apple-darwin
cargo build --release --locked -p shotsmith-cli -p shotsmith-editor --target "$t"
bin="$target_dir/$t/release"
lipo -info "$bin/shotsmith" "$bin/shotsmith-editor"
name="shotsmith-$ver-$t"
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT

app="$stage/app/Shotsmith.app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp "$bin/shotsmith-editor" "$bin/shotsmith" "$app/Contents/MacOS/"
cp brand/png/macos/shotsmith.icns "$app/Contents/Resources/shotsmith.icns"
cp LICENSE crates/shotsmith-core/fonts/Inter-OFL.txt "$app/Contents/Resources/"
sed "s/@VERSION@/$ver/g" packaging/macos/Info.plist > "$app/Contents/Info.plist"
plutil -lint "$app/Contents/Info.plist"
# The command line first: it is not the bundle's main executable, so signing the app alone leaves it unsigned.
codesign --force --sign - --timestamp=none "$app/Contents/MacOS/shotsmith"
codesign --force --sign - --timestamp=none "$app"
codesign --verify --verbose "$app"
mkdir -p dist
rm -f "dist/$name".*
( cd "$stage/app" && ditto -c -k --keepParent Shotsmith.app "$root/dist/$name.zip" )
ln -s /Applications "$stage/app/Applications"
# hdiutil's own size guess for -srcfolder can come up short, so the image is sized from the folder with room
# to spare, and a failed create is tried again.
dmg_mb=$(( $(du -sm "$stage/app" | cut -f1) * 12 / 10 + 32 ))
for attempt in 1 2 3; do
  hdiutil create -volname "Shotsmith $ver" -srcfolder "$stage/app" -size "${dmg_mb}m" -ov -format UDZO "dist/$name.dmg" && break
  [[ $attempt == 3 ]] && exit 1
  echo "hdiutil create failed (attempt $attempt), trying again" >&2
  sleep 5
done

stage_unix "$stage/tar/$name" "$bin" editor-bin
pack "$stage/tar" "$name" nozip
ls -l dist/
