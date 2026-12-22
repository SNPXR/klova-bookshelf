# Port notes

The submitted plugin's README identifies its screen concepts and required environment: KOReader, the file manager/reader widget tree, and Cover Browser integration. The `main.lua` entrypoint directly requires `ui/widget/container/widgetcontainer` and `ui/uimanager`. Consequently the original plugin cannot be made standalone by renaming or repackaging the ZIP.

This native project keeps the screen's visual structure and supplied assets while replacing the runtime with Rust + Slint + the Kindle framebuffer backend. Porting the original plugin's entire implementation is not a mechanical translation: the original package includes a large Lua application (book repository, cover decoding, settings, filters, OPDS, details, action menus, and the reader hand-off). The native port is an incremental reimplementation.

The original plugin's spine-shelf renderer paints rotated title runs into offscreen buffers. The Slint software renderer currently documents element transforms as unavailable, so the port pre-rasterises title labels before placing them as images. This keeps the Kindle UI independent from KOReader and avoids unsupported element transforms.
