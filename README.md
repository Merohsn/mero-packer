# Mero Packer

Archive manager for Windows, written in Rust. Opens and extracts 7z, zip, rar,
tar, tar.gz, tar.bz2, tar.xz, tar.zst and single-file gz, bz2, xz and zst.
Creates 7z, zip, tar and tar.gz. Adds Explorer right-click entries for
Extract Here, Extract to folder and Add to archive.

Windows 11 interface: Mica window backdrop, Segoe UI Variable, light and dark
follow the system, English and Arabic with right-to-left layout.

## Stack

| Layer | Choice | Licence |
| --- | --- | --- |
| Window | Tauri v2 (WebView2 + Rust) | MIT OR Apache-2.0 |
| RAR | `rars` | Apache-2.0 |
| 7z | `sevenz-rust2` | Apache-2.0 |
| zip | `zip` | MIT |
| tar | `tar` + `flate2`, `bzip2`, `xz2`, `zstd` | MIT / Apache-2.0 |

No C or C++ shell extension. The Explorer entries are plain per-user registry
verbs under `HKCU\Software\Classes`, written by the app itself (Settings →
Explorer right-click entries).

## Layout

```
crates/engine/       archive engine, no UI, unit-tested on its own
  src/format.rs      format detection (magic bytes first, extension second)
  src/listing.rs     read the member list
  src/extract.rs     extract, with zip-slip protection and passwords
  src/create.rs      create 7z, zip, tar, tar.gz
  tests/roundtrip.rs create → list → extract → compare
src-tauri/           Tauri shell: commands, shell verbs, installer config
ui/                  the window (plain HTML/CSS/JS, no bundler)
artwork/             Amr's icon drawing, and the sheet that shows the cuts
scripts/icons_from_artwork.py  builds the .ico (256/48/32/16) from the drawing
.github/workflows/windows.yml  builds the MSI and setup.exe
```

## Build

Local, on Windows with Rust and the Visual Studio build tools:

```
cargo test -p mero-archive
npx @tauri-apps/cli@^2 build --bundles msi,nsis
```

CI does the same on `windows-latest` and uploads two files, named after the app:

- `MeroPacker-<version>-x64.msi`
- `MeroPacker-Setup-<version>.exe`

## What is not in this build yet

- RAR creation. `rars` can write RAR, but its own README calls the writer
  young, so it stays behind a switch until it has been tested on real archives.
- The Windows 11 top-level context menu. That needs an `IExplorerCommand`
  inside a signed sparse package; the registry verbs land under "Show more
  options" for now.
- Drag files out of the window into Explorer.
- Split archives, self-extracting exe, archive repair UI, search inside an
  archive, benchmark.

## Naming

The app, the executable, the installer and the release assets all carry
"Mero Packer" / `MeroPacker`. Changing the name means editing `productName`,
`identifier` and `version` in `src-tauri/tauri.conf.json`, the `name` in
`src-tauri/Cargo.toml`, the title in `ui/index.html`, and the rename step in
`.github/workflows/windows.yml`.
