# JPEG XL test fixtures

These are tiny deterministic fixtures used only by the test suite. GridForge does
not require `cjxl` or `djxl` at runtime; JPEG XL decoding is handled by the pure
Rust `jxl-oxide` crate.

All JXL files were generated with **cjxl v0.13.0**:

```sh
cjxl -d 0 -e 9 opaque_rgb_8.png            opaque_rgb_8.jxl
cjxl -d 0 -e 9 transparent_rgba_8.png      transparent_rgba_8.jxl
cjxl -d 0 -e 9 opaque_rgb_16.png           opaque_rgb_16.jxl
cjxl -d 0 -e 9 transparent_rgba_16.png     transparent_rgba_16.jxl
cjxl --lossless_jpeg=1 exif144.jpg         exif144.jxl
```

Fixture contents:

| File | Format | Expected content |
|---|---|---|
| `opaque_rgb_8.jxl` | 8-bit RGB, 8x8 | red / green / blue / yellow quadrants |
| `transparent_rgba_8.jxl` | 8-bit RGBA, 8x8 | opaque red, 50% green, opaque blue, fully transparent |
| `opaque_rgb_16.jxl` | 16-bit RGB, 8x8 | 16-bit red / green / blue / 50% gray quadrants |
| `transparent_rgba_16.jxl` | 16-bit RGBA, 8x8 | opaque red, 50% alpha green, opaque blue, transparent |
| `exif144.jxl` | 8-bit RGB, 8x8 | JPEG-reconstruction container with EXIF 144 DPI |

The matching PNG/JPG sources are kept beside the JXL files for reproducibility.
`exif144.jpg` was written with Pillow using EXIF tags 282/283 (`144/1`) and
296 (`2`, inches), then losslessly transcoded with `cjxl --lossless_jpeg=1`.
