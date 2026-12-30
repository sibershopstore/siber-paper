<p align="center"><img src="assets/icon-1024.png" alt="Siber Paper icon" width="140"></p>

<h1 align="center">Siber Paper</h1>

<p align="center">
  A free, open source PDF editor for macOS that works offline.<br>
  Documents are opened, edited and saved on the Mac itself: no account, no upload, no telemetry.
</p>

<p align="center">
  <a href="https://github.com/sibershopstore/siber-paper/releases/latest"><b>Download for Mac</b></a> ·
  <a href="#features">Features</a> ·
  <a href="#install">Install</a> ·
  <a href="#build-from-source">Build from source</a>
</p>

<p align="center">
  <img src="assets/screenshots/home.png" alt="Siber Paper home screen with suggested tools, templates and recent files" width="820">
</p>

## Features

- Edit text and images inside existing PDFs, with undo and find and replace
- Redact content, remove metadata, and protect files with AES-256
- Sign by drawing, typing, or with a `.p12`/`.pfx` certificate
- Merge, split, reorder, rotate, crop and compress pages
- Offline text recognition for scanned documents
- Export to Word, Markdown, HTML and images
- Interface in 21 languages, including Indonesian and English

<p align="center">
  <img src="assets/screenshots/editor.png" alt="A PDF open in the Siber Paper editor with the tool list and page toolbar" width="820">
</p>

## Install

Download the `.dmg` from the [Releases](https://github.com/sibershopstore/siber-paper/releases) page:

| Mac | File |
| :--- | :--- |
| Apple Silicon (M1 or later) | `Siber-Paper_<version>_aarch64.dmg` |
| Intel | `Siber-Paper_<version>_x64.dmg` |

Requires macOS 12 or later. Open the disk image and drag Siber Paper to Applications.

Builds are not notarized by Apple yet, so macOS blocks the first launch. After checking the
file against `SHA256SUMS.txt`, open System Settings > Privacy & Security and choose
**Open Anyway**.

## Build from source

    bash scripts/build-macos.sh

The script installs missing build tools and places both disk images in `release/`.

## Network access

The app goes online only on request: when checking for updates (off at startup by default)
and when downloading the optional Arabic-script text recognition models.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md). Report security issues as described in
[SECURITY.md](SECURITY.md).

## License

[MIT](LICENSE). Siber Paper is a modified version of
[Paperbat](https://github.com/TargetZero1/paperbat) by Vijay Brara and contributors, and is
not affiliated with that project. See [NOTICE.md](NOTICE.md).
