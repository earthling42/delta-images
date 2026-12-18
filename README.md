# deltaImages

A GTK4 desktop app (Rust) for comparing images along multiple dimensions.

## What it does

- Comparison rows are ordered **Left | Delta | Right**.
- Drag an image from the file system onto a Left or Right box to load or
  replace it. The Delta box is derived and is not a drop target.
- Images of different sizes are compared on a common canvas of
  `max(widths) × max(heights)` pixels. Each original is uniformly scaled up
  (aspect ratio preserved) to fit the canvas and centered; areas it does not
  cover stay transparent.
- Delta is `Left − Right`, per pixel and per R, G, B channel, stored as signed
  values. The display maps `0` to mid-grey, positive values brighter, and
  negative values darker (128-based offset). Pixels with no counterpart in the
  other image are fully transparent.
- Transparent regions are shown over a dark checkerboard.
- **Add row** appends another independent comparison row.
- Supported input formats: PNG, JPEG, WebP, GIF, BMP, TIFF, ICO, QOI, TGA,
  and PNM. Files are decoded to 8-bit RGB; source alpha and color profiles are
  ignored for now.

Not yet implemented: general spreadsheet formulas/cell references, camera
input, color management, other display modes, export/persistence, and
background processing (decoding/scaling currently run on the GTK main thread,
so very large images may briefly freeze the UI).

## Design

See [docs/design.md](docs/design.md) for the comparison model and the path to
the general spreadsheet matrix.

## Toolchain

The workspace ships a portable toolchain in `../.toolchain`:

- `rust/` — Rust 1.100.1, `x86_64-pc-windows-msvc`
- `gtk4/` — GTK 4.24.1 from the [gvsbuild](https://github.com/wingtk/gvsbuild) prebuilt MSVC bundle
- `cargo-home/` — Cargo home / crate cache

The gtk4 crate is built with the `v4_24` feature, so GTK 4.24 or newer is
required.

## Build and run

From this directory, in PowerShell:

```powershell
. .\scripts\env.ps1
cargo run
```

`scripts/env.ps1` puts `cargo` and the GTK DLLs on `PATH`, points
`pkg-config` at the bundled GTK `.pc` files, and redirects `TMP`/`TEMP`
into `.toolchain/tmp` so the MSVC linker has a writable temp directory
inside the sandbox.

## Tests

```powershell
. .\scripts\env.ps1
cargo test
```

## Layout

```
delta-images/
  src/
    main.rs      # GTK application shell, window, header, rows container
    imaging.rs   # image decoding and load errors
    canvas.rs    # canvas dimensions, fit-scaling, centering, placement
    ops.rs       # signed delta, coverage alpha, 128-offset display mapping
    sheet.rs     # Comparison: one Left / Delta / Right row computation
    ui.rs        # GTK widgets, drag-and-drop, checkerboard, textures
  scripts/env.ps1
  docs/design.md
```
