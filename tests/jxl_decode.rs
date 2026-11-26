use grid_forge::decode;

const RGB8: &[u8] = include_bytes!("fixtures/opaque_rgb_8.jxl");
const RGBA8: &[u8] = include_bytes!("fixtures/transparent_rgba_8.jxl");
const RGB16: &[u8] = include_bytes!("fixtures/opaque_rgb_16.jxl");
const RGBA16: &[u8] = include_bytes!("fixtures/transparent_rgba_16.jxl");

#[test]
fn decodes_opaque_rgb_jxl_to_rgb8() {
    let image = decode::decode_bytes(RGB8, "opaque_rgb_8.jxl").unwrap();
    let rgb = image.to_rgb8();
    assert_eq!(rgb.dimensions(), (8, 8));
    assert_eq!(rgb.get_pixel(0, 0).0, [255, 0, 0]);
    assert_eq!(rgb.get_pixel(7, 0).0, [0, 255, 0]);
    assert_eq!(rgb.get_pixel(0, 7).0, [0, 0, 255]);
    assert_eq!(rgb.get_pixel(7, 7).0, [255, 255, 0]);
}

#[test]
fn decodes_transparent_rgba_jxl_with_alpha() {
    let image = decode::decode_bytes(RGBA8, "transparent_rgba_8.jxl").unwrap();
    assert!(matches!(image, image::DynamicImage::ImageRgba8(_)));
    let rgba = image.to_rgba8();
    assert_eq!(rgba.get_pixel(0, 0).0, [255, 0, 0, 255]);
    assert_eq!(rgba.get_pixel(7, 0).0, [0, 255, 0, 128]);
    assert_eq!(rgba.get_pixel(0, 7).0, [0, 0, 255, 255]);
    assert_eq!(rgba.get_pixel(7, 7).0, [0, 0, 0, 0]);
}

#[test]
fn decodes_16_bit_rgb_jxl_and_downsamples_cleanly() {
    let image = decode::decode_bytes(RGB16, "opaque_rgb_16.jxl").unwrap();
    let rgb = image.to_rgb8();
    assert_eq!(rgb.get_pixel(0, 0).0, [255, 0, 0]);
    assert_eq!(rgb.get_pixel(7, 0).0, [0, 255, 0]);
    assert_eq!(rgb.get_pixel(0, 7).0, [0, 0, 255]);
    assert_eq!(rgb.get_pixel(7, 7).0, [128, 128, 128]);
}

#[test]
fn decodes_16_bit_rgba_jxl_with_alpha() {
    let image = decode::decode_bytes(RGBA16, "transparent_rgba_16.jxl").unwrap();
    let rgba = image.to_rgba8();
    assert_eq!(rgba.get_pixel(0, 0).0, [255, 0, 0, 255]);
    assert_eq!(rgba.get_pixel(7, 0).0, [0, 255, 0, 128]);
    assert_eq!(rgba.get_pixel(0, 7).0, [0, 0, 255, 255]);
    assert_eq!(rgba.get_pixel(7, 7).0, [0, 0, 0, 0]);
}

#[test]
fn detects_jxl_mime_and_decodes_from_file() {
    assert_eq!(decode::detect_mime(RGB8), "image/jxl");
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/transparent_rgba_8.jxl");
    let image = decode::decode_file(&path).unwrap();
    assert_eq!(image.width(), 8);
    assert_eq!(image.height(), 8);
    assert_eq!(image.to_rgba8().get_pixel(7, 7).0[3], 0);
}

#[test]
fn malformed_jxl_is_reported_as_an_error() {
    let error = decode::decode_bytes(&[0xFF, 0x0A, 0x00, 0x01, 0x02], "broken.jxl").unwrap_err();
    assert!(error.contains("JPEG XL"));
}

#[test]
fn reads_exif_dpi_from_jxl_container() {
    let bytes = include_bytes!("fixtures/exif144.jxl");
    let ppi = grid_forge::grid::jxl_pixels_per_inch_from_bytes(bytes);
    assert_eq!(ppi, Some(144.0));
}

#[test]
fn jxl_is_indexed_by_the_asset_library_and_searchable() {
    let temp = tempfile::tempdir().unwrap();
    std::fs::copy(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/transparent_rgba_8.jxl"),
        temp.path().join("hero-token.jxl"),
    )
    .unwrap();
    let mut library = grid_forge::assets::AssetLibrary::default();
    library.set_folders(vec![temp.path().to_path_buf()]);
    assert_eq!(library.count(), 1);
    assert!(library
        .visible_entries()
        .any(|entry| entry.name == "hero-token.jxl"));
    library.query = "HERO".to_owned();
    assert_eq!(library.visible_entries().count(), 1);
    library.query = "missing".to_owned();
    assert_eq!(library.visible_entries().count(), 0);
    let image = library
        .load_image(&temp.path().join("hero-token.jxl"))
        .unwrap();
    assert_eq!(image.to_rgba8().get_pixel(0, 0).0, [255, 0, 0, 255]);
}

#[test]
fn jxl_exif_dpi_is_used_by_the_generic_auto_dpi_helper() {
    let bytes = include_bytes!("fixtures/exif144.jxl");
    assert_eq!(
        grid_forge::grid::image_pixels_per_inch_from_bytes(bytes),
        Some(144.0)
    );
    assert_eq!(
        grid_forge::grid::image_pixels_per_inch_from_bytes(include_bytes!(
            "fixtures/opaque_rgb_8.jxl"
        )),
        None
    );
}

#[test]
fn combined_decode_returns_jxl_exif_dpi_without_a_second_decode() {
    let (image, ppi) =
        decode::decode_bytes_with_ppi(include_bytes!("fixtures/exif144.jxl"), "exif144.jxl")
            .unwrap();
    assert_eq!(image.width(), 8);
    assert_eq!(ppi, Some(144.0));
    let (_, ppi) =
        decode::decode_bytes_with_ppi(include_bytes!("fixtures/opaque_rgb_8.jxl"), "opaque.jxl")
            .unwrap();
    assert_eq!(ppi, None);
}
