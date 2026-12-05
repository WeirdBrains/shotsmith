# Shared by the dist-*.sh scripts (sourced, not run; set `root` first): the version, the cargo target
# directory, path remapping so no build machine path ends up in a binary, and the Unix archive layout.
# Portable to Linux, macOS and the BSDs (no `install -D`, no GNU-only tar flags).
ver=$(sed -n '/^\[workspace.package\]/,/^\[/s/^version = "\(.*\)"/\1/p' Cargo.toml)
[[ -n "$ver" ]] || { echo "no [workspace.package] version in Cargo.toml" >&2; exit 1; }
target_dir="${CARGO_TARGET_DIR:-$root/target}"
# rustc lets the last matching prefix win, so the widest (home) comes first.
export RUSTFLAGS="${RUSTFLAGS:-} --remap-path-prefix=$HOME=/home/user --remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=/cargo --remap-path-prefix=$root=/build/shotsmith"

# put SRC DST MODE: copy one file, creating DST's folder.
put() {
  mkdir -p "$(dirname "$2")"
  cp "$1" "$2"
  chmod "$3" "$2"
}

# stage_unix DIR BIN_DIR [editor|editor-bin]: the archive layout in DIR from the binaries in BIN_DIR:
#   bin/shotsmith, share/man/man1, bash, zsh and fish completions, LICENSE, README.md, the bundled Inter
#   font's license and install.sh (a per-user install into ~/.local); with `editor-bin`, also
#   bin/shotsmith-editor and its man page; with `editor`, also the desktop entry and the hicolor icons.
stage_unix() {
  local d=$1 bin=$2 editor=${3:-} m
  put "$bin/shotsmith" "$d/bin/shotsmith" 755
  mkdir -p "$d/share/man/man1"
  for m in man/*.1; do
    [[ -z "$editor" && "$m" == man/shotsmith-editor.1 ]] && continue
    put "$m" "$d/share/man/man1/$(basename "$m")" 644
  done
  [[ -n "$editor" ]] && put "$bin/shotsmith-editor" "$d/bin/shotsmith-editor" 755
  if [[ "$editor" == editor ]]; then
    put packaging/linux/shotsmith-editor.desktop "$d/share/applications/shotsmith-editor.desktop" 644
    mkdir -p "$d/share/icons" && cp -R brand/png/hicolor "$d/share/icons/"
  fi
  "$bin/shotsmith" completions bash --out "$d/share/bash-completion/completions" 2>/dev/null
  mv "$d/share/bash-completion/completions/shotsmith.bash" "$d/share/bash-completion/completions/shotsmith"
  "$bin/shotsmith" completions zsh --out "$d/share/zsh/site-functions" 2>/dev/null
  "$bin/shotsmith" completions fish --out "$d/share/fish/vendor_completions.d" 2>/dev/null
  put LICENSE "$d/LICENSE" 644
  put README.md "$d/README.md" 644
  put crates/shotsmith-core/fonts/Inter-OFL.txt "$d/Inter-OFL.txt" 644
  put packaging/unix/install.sh "$d/install.sh" 755
}

# pack PARENT NAME [nozip]: dist/NAME.tar.gz, and dist/NAME.zip unless `nozip`, from PARENT/NAME.
pack() {
  local parent=$1 name=$2 nozip=${3:-}
  mkdir -p dist
  rm -f "dist/$name.tar.gz"
  local tv
  tv=$(tar --version 2>/dev/null || true)
  if [[ "$tv" == *"GNU tar"* ]]; then
    tar -C "$parent" --owner=0 --group=0 --numeric-owner -czf "dist/$name.tar.gz" "$name"
  elif [[ "$tv" == *bsdtar* ]]; then
    tar -C "$parent" --uid 0 --gid 0 -czf "dist/$name.tar.gz" "$name"
  else
    tar -C "$parent" -czf "dist/$name.tar.gz" "$name"   # OpenBSD's tar has no owner options
  fi
  if [[ -z "$nozip" ]]; then
    rm -f "dist/$name.zip"
    (cd "$parent" && zip -qry "$root/dist/$name.zip" "$name")
  fi
}
