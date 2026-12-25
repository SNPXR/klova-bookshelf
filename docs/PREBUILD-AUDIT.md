# KLOVA Bookshelf — pre-build audit

This patch addresses issues found by reviewing the current public repository source on 23 December 2026.

## Changes in this patch

1. **Fontconfig / Slint dependency graph** — removed the app's unused direct `fontique 0.12` dependency, pinned Slint and slint-build to the `1.18.x` line used by `slint-backend-kindle 0.7.1`, and removed `RUST_FONTCONFIG_DLOPEN` from the workflow. The app does not call Fontique directly; the Kindle backend configures its own compatible Fontique/fontdb feature set.
2. **Slint math** — replaced Rust `%` usage with `Math.mod()` and integer row calculations with `Math.floor()`.
3. **Slint callback typing** — the book selection callback now carries both title and author, matching the Rust callback handler.
4. **Covers/List views** — both upper and lower shelf models are displayed; Flickable content dimensions are explicit.
5. **Shelf positioning** — book x positions restart at the start of the second physical shelf row.
6. **Software-renderer transparency** — converted the original translucency values into equivalent alpha-channel background colours. Slint documents that its software renderer does not implement group opacity; this preserves the intended translucent panels without changing layout, assets, text or shelf geometry.
7. **Library cache and error conversion** — title cache filenames are hash-based to avoid collisions from title sanitisation; filename normalisation uses simple chained `replace` calls; font-load errors are converted into `io::Error` because `String` cannot be propagated as a boxed standard error.
8. **Refresh and selection** — one refresh implementation is reused for startup and the Refresh action; selecting a book updates both title and author. Wireless-server startup failure no longer prevents the library UI from opening.
9. **Wireless transfer** — serves the Roboto Condensed font URL used by the transfer page, converts `Header::from_bytes` errors into `io::Error`, streams uploads to a temporary file rather than buffering a 100 MiB file in RAM, uses unique temporary names, and binds the server before advertising the URL.
10. **KPM workflow** — creates `dist/out` before package creation, validates the manifest, checks that the binary and `.kpkg` output exist, and fails the artifact upload if no package was produced.

## Additional cleanup in the merged project

- Removed an unused import of `VerticalLayout` and `HorizontalLayout` from `std-widgets.slint`. These are Slint basic layout elements, not standard-widget exports, and neither was used by this UI file.
- Hardened the local build script so it checks for `cargo-zigbuild`, validates the manifest, verifies the ARM executable, and confirms that a `.kpkg` was produced.

## Static checks run

- Cargo manifest parsed as TOML.
- KPM manifest parsed as JSON.
- Shell scripts checked with `sh -n`.
- Slint file scanned for unsupported `%` arithmetic, callback arity and image paths.
- Wireless-transfer HTML routes checked against the Rust server routes.
- Workflow checked for removal of the Fontconfig environment workaround and creation of the KPM output directory.

## Not verified

- Rust/Cargo/Slint compiler is not installed in this execution environment; the project has **not** been compiled here.
- GitHub Actions must still perform the real ARM cross-compile.
- A successful ARM build still requires runtime testing on the physical Kindle KT6. The Slint Kindle backend is experimental and KT6 is not among its documented tested devices.
- This build is currently a native bookshelf shell and wireless file-transfer prototype. A full EPUB/PDF reading engine, metadata parser and pagination are future work.
