#!/bin/sh
# Per-user install of this Shotsmith archive: copies bin/, share/ and the licenses into PREFIX
# (default ~/.local). Nothing outside PREFIX is touched and no root is needed.
#   ./install.sh                  # into ~/.local
#   PREFIX=/opt/shotsmith ./install.sh
#   ./install.sh --uninstall      # remove what this archive installs
set -eu
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
prefix=${PREFIX:-$HOME/.local}
files=$(cd "$here" && find bin share -type f | sort)
if [ "${1:-}" = "--uninstall" ]; then
  for f in $files; do rm -f "$prefix/$f"; done
  rm -rf "$prefix/share/doc/shotsmith"
  echo "removed Shotsmith from $prefix"
  exit 0
fi
for f in $files; do
  mkdir -p "$prefix/$(dirname "$f")"
  cp "$here/$f" "$prefix/$f"
done
mkdir -p "$prefix/share/doc/shotsmith"
cp "$here/LICENSE" "$here/README.md" "$here/Inter-OFL.txt" "$prefix/share/doc/shotsmith/"
if command -v gtk-update-icon-cache >/dev/null 2>&1 && [ -d "$prefix/share/icons/hicolor" ]; then
  gtk-update-icon-cache -q -t "$prefix/share/icons/hicolor" 2>/dev/null || true
fi
if command -v update-desktop-database >/dev/null 2>&1 && [ -d "$prefix/share/applications" ]; then
  update-desktop-database -q "$prefix/share/applications" 2>/dev/null || true
fi
echo "installed Shotsmith into $prefix"
case ":$PATH:" in *":$prefix/bin:"*) ;; *) echo "add $prefix/bin to your PATH to run shotsmith" ;; esac
