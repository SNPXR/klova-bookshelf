# Bookshelf — standalone native port (KLOVA working name)

This project is a separate Kindle application. It does not load KOReader, does not use `.koplugin` files and does not place any files in `koreader/`.

## Design preservation

The UI port is based on the user's uploaded `bookshelf.koplugin(1).zip`. It reuses the original Bookshelf assets directly: Bookshelf logo, Leafy wallpaper, oak plank left/middle/right textures, original shadows, and the included Roboto Condensed, Inter ExtraBold and Caveat fonts. The initial screen retains the original component order: hero panel, chip strip, shelf rows and pagination footer. No replacement visual theme was added.

The original Bookshelf plugin is licensed under AGPL-3.0. Its license is included in `docs/UPSTREAM-BOOKSHELF-AGPL-3.0.txt`; fonts retain their own notices under `app/assets/fonts/`. The standalone port must preserve attribution and comply with applicable licenses. See `THIRD_PARTY_NOTICES.md`.

## Current implementation

- Native UI shell in Slint, using the experimental Kindle framebuffer backend.
- Local library scanner for EPUB, PDF and TXT filenames.
- Pre-rasterised spine-title labels for the Kindle software renderer (which does not support transforms).
- Local Wi-Fi upload server on port 8787 with one-session six-digit code, 100 MiB per file, and filename sanitisation.
- KPM package template, launch scriptlet and GitHub Actions build workflow.
- Laptop browser preview in `preview/index.html`, using the exact assets from the uploaded plugin.

## Important limitations

This is a development build, not yet a device-tested release. The Slint Kindle backend is experimental and its published tested-device list does not include Kindle Basic 11th Gen 2024 (KT6). The app currently scans and displays supported file names, but a full independent EPUB/PDF rendering engine, cover/OPF metadata extraction, real collection manager, progress/bookmarks, and robust library settings are not complete. Do not distribute an untested binary as stable.

The browser preview is only a visual/demo prototype. File imports in the preview do not transfer to the Kindle; the actual native app's upload service does.

## Data location

`/mnt/us/books/KlovaBookshelf/Library`

Wireless upload page: `http://<Kindle-IP>:8787` on the same trusted Wi-Fi network. The one-session code appears in the native transfer panel. Do not expose this HTTP endpoint to public networks.

## Build

For the guided Windows/GitHub Desktop route, see [`BUILD-ON-WINDOWS.md`](BUILD-ON-WINDOWS.md).

The Kindle target is ARMv7 musl:

```sh
rustup target add armv7-unknown-linux-musleabihf
cargo install cargo-zigbuild --locked
./scripts/build-kpm.sh
```

Or push to GitHub and run **Build standalone Kindle package** in Actions. The workflow attempts to produce a KPM `.kpkg` artifact. A successful CI build does not establish KT6 compatibility; hardware testing is still required.

## KPM install

A `.kpkg` is produced from `kpm-package/` using the official KindleModding `kpm-helper.py`. The package is targeted to `kindlehf`. Once a built package has been tested on KT6, it can be added to a KPM repository and released.
