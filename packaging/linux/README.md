# Linux desktop integration

- `shotsmith-editor.desktop`: the launcher entry. Its file name and `StartupWMClass` match the editor's
  window app id (`shotsmith-editor`), so Wayland and X11 docks show the right icon for the running window.
- The icon is `Icon=shotsmith` from the hicolor theme: install `brand/png/hicolor/<size>/apps/shotsmith.png`
  (16 to 512) and `brand/png/hicolor/scalable/apps/shotsmith.svg` under `share/icons/hicolor/`.

A per-user install from a checkout:

```sh
install -Dm644 packaging/linux/shotsmith-editor.desktop ~/.local/share/applications/shotsmith-editor.desktop
for d in brand/png/hicolor/*/apps; do
  install -Dm644 "$d"/shotsmith.* -t ~/.local/share/icons/hicolor/"$(basename "$(dirname "$d")")"/apps/
done
```

The release packages install the same files system-wide (deb, rpm and Arch `shotsmith`; the
`shotsmith-standalone` packages leave them out), and the release tarball's `install.sh` copies them into
`~/.local` per user. See [docs/RELEASES.md](../../docs/RELEASES.md).
