use std::collections::HashMap;
use std::io::BufReader;
use std::sync::atomic::AtomicU32;
use std::sync::Arc;

use grid_forge::decode;
use grid_forge::export::{asset_key, export_png, ExportKind, ExportScene};
use grid_forge::model::{
    AssetSource, BaseMap, Document, Item, ItemKind, LayerId, LegendPlacement, Pin,
};
use grid_forge::PIXELS_PER_METRE_AT_300_DPI;

fn test_scene() -> ExportScene {
    let mut document = Document::new();
    document.title = "Integration Export".to_owned();
    document.board.width_in = 2.0;
    document.board.height_in = 2.0;
    document.grid.pixels_per_inch = 300.0;
    document.grid.show = false;
    document.grid.include_in_export = false;
    document.export.legend = LegendPlacement::None;
    document.export.scale_ruler = false;
    document.base_map = Some(BaseMap {
        source: AssetSource::Path {
            path: "base.png".to_owned(),
        },
        width_px: 600,
        height_px: 600,
        brightness: 0,
        contrast: 0,
        opacity: 1.0,
    });
    document.pins.push(Pin {
        id: 1,
        number: 1,
        x: 1.0,
        y: 1.0,
        title: "Shield Gate".to_owned(),
        notes: "Trigger when the party crosses the threshold.".to_owned(),
        enemies: vec!["2 goblins".to_owned()],
        visible: true,
    });
    document.next_pin = 2;

    let base = image::DynamicImage::ImageRgb8(image::RgbImage::from_pixel(
        600,
        600,
        image::Rgb([15, 80, 190]),
    ));
    ExportScene {
        document,
        base_image: Some(Arc::new(base)),
        item_images: HashMap::new(),
        project_dir: std::path::PathBuf::from("."),
    }
}

#[test]
fn player_export_is_exact_300_dpi_and_omits_gm_pins() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("player.png");
    let progress = AtomicU32::new(0);
    let summary = export_png(&path, &test_scene(), ExportKind::Player, &progress).unwrap();
    assert_eq!((summary.width, summary.height), (600, 600));
    assert_eq!(summary.pins, 0);

    let decoder = png::Decoder::new(BufReader::new(std::fs::File::open(&path).unwrap()));
    let reader = decoder.read_info().unwrap();
    let dims = reader.info().pixel_dims.expect("pHYs chunk");
    assert_eq!(dims.xppu, PIXELS_PER_METRE_AT_300_DPI);
    assert_eq!(dims.yppu, PIXELS_PER_METRE_AT_300_DPI);
    assert_eq!(dims.unit, png::Unit::Meter);

    let image = image::open(&path).unwrap().to_rgb8();
    assert_eq!(image.get_pixel(300, 300).0, [15, 80, 190]);
    for y in 250..350 {
        for x in 250..350 {
            let pixel = image.get_pixel(x, y).0;
            assert!(
                !(pixel[0] > 180 && pixel[1] > 90 && pixel[2] < 100),
                "player export must not contain amber GM pin pixels"
            );
        }
    }
}

#[test]
fn gm_export_contains_numbered_pin_badge() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("gm.png");
    let progress = AtomicU32::new(0);
    let summary = export_png(&path, &test_scene(), ExportKind::Gm, &progress).unwrap();
    assert_eq!(summary.pins, 1);
    let image = image::open(&path).unwrap().to_rgb8();
    let mut amber_pixels = 0;
    for y in 240..360 {
        for x in 240..360 {
            let pixel = image.get_pixel(x, y).0;
            if pixel[0] > 180 && pixel[1] > 90 && pixel[2] < 100 {
                amber_pixels += 1;
            }
        }
    }
    assert!(amber_pixels > 100, "GM pin badge should be visibly amber");
}

#[test]
fn grid_exports_even_when_canvas_preview_is_hidden() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("grid.png");
    let mut scene = test_scene();
    scene.document.grid.show = false;
    scene.document.grid.include_in_export = true;
    scene.document.grid.opacity = 1.0;
    scene.document.grid.thickness_px = 3.0;
    scene.document.grid.color = [245, 158, 11, 255];
    let progress = AtomicU32::new(0);
    export_png(&path, &scene, ExportKind::Player, &progress).unwrap();
    let image = image::open(&path).unwrap().to_rgb8();
    let on_line = image.get_pixel(300, 120).0;
    assert_ne!(on_line, [15, 80, 190]);
}

#[test]
fn separate_legend_sheet_is_written_when_requested() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("gm.png");
    let mut scene = test_scene();
    scene.document.export.legend = LegendPlacement::SeparateSheet;
    let progress = AtomicU32::new(0);
    let summary = export_png(&path, &scene, ExportKind::Gm, &progress).unwrap();
    let legend = summary.legend_output.expect("separate legend path");
    assert!(legend.exists());
    let info = image::image_dimensions(&legend).unwrap();
    assert_eq!(info, (2550, 3300));
    let decoder = png::Decoder::new(BufReader::new(std::fs::File::open(&legend).unwrap()));
    let reader = decoder.read_info().unwrap();
    assert_eq!(
        reader.info().pixel_dims.unwrap().xppu,
        PIXELS_PER_METRE_AT_300_DPI
    );
}

#[test]
fn jxl_base_map_and_prop_export_at_full_resolution() {
    let temp = tempfile::tempdir().unwrap();
    let output = temp.path().join("jxl-export.png");
    let fixture_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let base_path = fixture_dir.join("opaque_rgb_8.jxl");
    let prop_path = fixture_dir.join("transparent_rgba_8.jxl");
    let base_image = decode::decode_file(&base_path).unwrap();
    let prop_image = decode::decode_file(&prop_path).unwrap();

    let base_source = AssetSource::Path {
        path: base_path.to_string_lossy().into_owned(),
    };
    let prop_source = AssetSource::Path {
        path: prop_path.to_string_lossy().into_owned(),
    };
    let mut document = Document::new();
    document.title = "JXL Export".to_owned();
    document.board.width_in = 2.0;
    document.board.height_in = 2.0;
    document.grid.pixels_per_inch = 4.0;
    document.grid.show = false;
    document.grid.include_in_export = false;
    document.export.legend = LegendPlacement::None;
    document.export.scale_ruler = false;
    document.base_map = Some(BaseMap {
        source: base_source,
        width_px: 8,
        height_px: 8,
        brightness: 0,
        contrast: 0,
        opacity: 1.0,
    });
    document.pins.push(Pin {
        id: 1,
        number: 1,
        x: 1.0,
        y: 1.0,
        title: "JXL Pin".to_owned(),
        notes: "GM-only marker.".to_owned(),
        enemies: vec!["1 test".to_owned()],
        visible: true,
    });
    document.next_pin = 2;
    document.items.push(Item {
        id: 1,
        name: "JXL Prop".to_owned(),
        layer: LayerId::Props,
        kind: ItemKind::Asset {
            source: prop_source.clone(),
        },
        x: 0.5,
        y: 0.5,
        width_in: 1.0,
        height_in: 1.0,
        rotation: 0.0,
        opacity: 1.0,
        locked: false,
        flip_h: false,
        flip_v: false,
    });

    let mut item_images = HashMap::new();
    item_images.insert(asset_key(&prop_source), Arc::new(prop_image));
    let scene = ExportScene {
        document,
        base_image: Some(Arc::new(base_image)),
        item_images,
        project_dir: fixture_dir.clone(),
    };
    let progress = AtomicU32::new(0);
    let summary = export_png(&output, &scene, ExportKind::Player, &progress).unwrap();
    assert_eq!((summary.width, summary.height), (600, 600));
    let decoder = png::Decoder::new(BufReader::new(std::fs::File::open(&output).unwrap()));
    let reader = decoder.read_info().unwrap();
    assert_eq!(
        reader.info().pixel_dims.unwrap().xppu,
        PIXELS_PER_METRE_AT_300_DPI
    );

    let image = image::open(&output).unwrap().to_rgb8();
    assert_eq!(image.get_pixel(200, 200).0, [255, 0, 0]);
    assert_eq!(image.get_pixel(200, 400).0, [0, 0, 255]);
    assert_eq!(image.get_pixel(400, 400).0, [255, 255, 0]);
    assert!(
        !(300..350).any(|y| {
            let pixel = image.get_pixel(300, y).0;
            pixel[0] > 180 && pixel[1] > 90 && pixel[2] < 100
        }),
        "player JXL export must not include the GM pin"
    );

    let gm_output = temp.path().join("jxl-gm.png");
    let gm_summary = export_png(&gm_output, &scene, ExportKind::Gm, &progress).unwrap();
    assert_eq!((gm_summary.width, gm_summary.height), (600, 600));
    assert_eq!(gm_summary.pins, 1);
    let gm_image = image::open(&gm_output).unwrap().to_rgb8();
    let mut amber = false;
    for y in 250..350 {
        for x in 250..350 {
            let pixel = gm_image.get_pixel(x, y).0;
            if pixel[0] > 180 && pixel[1] > 90 && pixel[2] < 100 {
                amber = true;
            }
        }
    }
    assert!(amber, "GM JXL export must include the numbered pin badge");
}
