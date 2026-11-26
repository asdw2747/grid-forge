# GridForge

**GridForge** is a lightweight, offline-first tabletop battle map overlay, prop/token assembler, and physical print-prep studio. It sits between **Dungeondraft** (or any image export) and **TableScale**: drop in a base map, calibrate a true 1-inch grid, stamp loose transparent PNG/JXL props and miniature footprints, add numbered GM encounter pins, and export lossless **300 DPI** Player and GM Annotated PNGs with exact physical inch metadata.

Built with Rust + `eframe`/`egui` for Linux and Windows. No Python, no CLI tools, and no runtime services are required.

![GridForge icon](assets/icon.png)

## What it does

- Import PNG, JPEG, WebP, or JPEG XL (`.jxl`) base maps from Dungeondraft or any image source.
- Calibrate source pixels-per-inch with a two-point grid tool, or auto-detect PNG `pHYs` and JPEG XL EXIF resolution metadata.
- Browse any folder of loose transparent PNG/JXL props and tokens recursively.
- Click-to-stamp or drag-and-drop props directly onto the canvas.
- Stamp physical footprint rings: **25 mm**, **35 mm**, **2x2**, **3x3**, and **4x4**.
- Build four reorderable layers with per-layer visibility, lock, and opacity.
- Move, scale, rotate, flip, duplicate, and lock individual props with a visual gizmo.
- Add numbered GM callout pins with titles, read-aloud notes, and enemy roster tags.
- Preview a calibrated 1-inch grid, 22x28-inch poster board, and multi-sheet Letter/A4 trim guides.
- Export at 300 DPI (or 150 DPI draft) with embedded physical DPI metadata for TableScale.
- Save human-readable `.gforge` JSON projects with relative asset paths or optional embedded assets.

## Print workflow

1. **Dungeondraft / image editor** - export your base map as PNG, JPG, WebP, or JPEG XL.
2. **GridForge** - import the map, calibrate the grid, stamp props and tokens, place GM pins, and choose a physical board size.
3. **Export Player PNG** - clean map with props and tokens, no GM annotations.
4. **Export GM Annotated PNG** - the same map with numbered pins and an optional encounter key.
5. **TableScale** - import the PNG. GridForge writes `pHYs = 11811` pixels/metre for 300 DPI (or `5906` for 150 DPI), so TableScale reads the exact physical size with no manual re-entry.

### Board presets

| Preset | Physical size |
|---|---|
| Boss Room | 12 x 12 in |
| Nine-sheet layout | 19 x 19 in |
| Full poster board | 22 x 28 in |
| Custom | Any width/height in 1-inch squares |

### GM legend output

The GM export always includes numbered pin badges. The legend can be:

- **Off** - numbered badges only.
- **Inside board footer** - a compact key inside the bottom of the same 1:1 image, preserving physical dimensions.
- **Separate Letter sheet** - a second 8.5 x 11 in, 300 DPI PNG (`<name>-gm-300dpi-legend.png`) ready to print.

## Canvas controls

| Action | Input |
|---|---|
| Zoom around cursor | Mouse wheel / trackpad pinch |
| Pan | Middle-drag, or hold **Space** and drag |
| Fit board to view | **F** or **Fit to View** |
| 100% nominal scale | **100% Scale** (1 inch = 96 screen px) |
| Undo / redo | **Ctrl+Z** / **Ctrl+Y** (or **Ctrl+Shift+Z**) |
| Save | **Ctrl+S** |
| Delete selection | **Del** or **Backspace** |
| Duplicate | **Ctrl+D** |
| Flip horizontal / vertical | **H** / **V** |
| Cancel active tool | **Esc** |
| Scale with free stretch | Hold **Shift** while dragging a corner |
| Move/reorder | Drag items; use Bring Forward / Send Backward for z-order |

## Project files

`.gforge` files are pretty-printed JSON. They store the board, grid calibration, layer order, props, pins, print settings, and asset folder list. Image paths are written relative to the project file when possible. Enable **Embed assets when saving** for a fully portable project that does not depend on external image files.

## Build

Requirements:

- Rust 1.95 or newer.
- Linux: X11 or Wayland with OpenGL (the same runtime requirements as TableScale, FolioFold, and SurroundPacker).
- Windows: MSVC target. On Linux, `cargo-xwin` supplies the MSVC SDK and CRT.

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release
```

Linux release binary:

```text
target/release/grid-forge
```

Windows static-CRT binary:

```bash
cargo xwin build --release --target x86_64-pc-windows-msvc
```

Linux AppImage:

```bash
./scripts/build-appimage.sh
# dist/GridForge-1.0.0-x86_64.AppImage
```

`GridForge` sets `-C target-feature=+crt-static` for the MSVC target in `.cargo/config.toml`, so the resulting `grid-forge.exe` does not require a separately installed Visual C++ runtime.

### Full release pipeline

```bash
./scripts/build-release.sh
```

This runs formatting, clippy, tests, both release builds, builds the AppImage, verifies the Windows executable has no dynamic VC runtime imports, and writes the release artifacts to `dist/`:

```text
dist/GridForge-1.0.0-x86_64.AppImage
dist/GridForge-1.0.0-windows-x86_64.exe
dist/GridForge-1.0.0-linux-x86_64.tar.gz
dist/GridForge-1.0.0-windows-x86_64.zip
```

## Design

- Background `#131720`, cards `#1B2130`, canvas matte `#0B0E14`.
- Cyan `#38BDF8` for precision/physical controls; amber `#F59E0B` for GM/print annotations.
- JPEG XL (`RGB`, `RGBA`, 8-bit, and 16-bit sources) is decoded in-process with pure-Rust `jxl-oxide` plus `moxcms` color management. No `libjxl`, `cjxl`, or `djxl` is required at runtime.
- All raster export is handled in-process using pure Rust: JPEG XL decoding, Lanczos3 downscaling, Catmull-Rom rotated sampling, anti-aliased grid lines, and `ab_glyph` text from the embedded egui fonts.
- Large exports run on a worker thread with progress in the status footer.

## License

MIT - Copyright (c) 2026 Prisma Chill. See [LICENSE](LICENSE) and [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
