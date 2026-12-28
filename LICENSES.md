# Third-party components in Mero Packer

Mero Packer is Amr Hassan's own application. It contains no code from 7-Zip,
WinRAR or unRAR; the archive handling is the Rust crates listed below.

| Component | Licence | What it does |
| --- | --- | --- |
| rars | Apache-2.0 | RAR reading, extraction and repair |
| sevenz-rust2 | Apache-2.0 | 7z reading and writing |
| zip | MIT | zip reading and writing |
| tar | MIT OR Apache-2.0 | tar archives |
| flate2 | MIT OR Apache-2.0 | gzip and deflate |
| bzip2 | MIT | bzip2 |
| xz2 | MIT OR Apache-2.0 | xz and lzma |
| zstd | MIT | zstd |
| Tauri | MIT OR Apache-2.0 | application shell and installer |
| WebView2 (Microsoft) | Microsoft distribution terms | the window renderer, installed by Microsoft |

## What the licences require

Apache-2.0 components (rars, sevenz-rust2, part of Tauri): keep the copyright
notices, ship the licence text, and state any files that were changed. Nothing
in this repository modifies those crates, so the plain licence text and this
file are enough. Both are installed with the app and listed in About.

MIT components (zip, bzip2, zstd, part of tar, flate2, xz2, Tauri): keep the
copyright notice and the permission notice with the distribution. This file is
that notice, and it ships with the installer.

The full licence texts are in each crate's repository and are reproduced in the
`licences/` folder of the installer output.
