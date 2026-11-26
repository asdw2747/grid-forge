use std::fs;
use std::path::PathBuf;

use grid_forge::model::{
    AssetSource, BaseMap, Board, BoardPreset, Document, FootprintKind, Item, ItemKind, Layer,
    LayerId, LegendPlacement, Pin,
};
use grid_forge::project::{load_document, save_document};

fn sample_document() -> Document {
    let mut document = Document::new();
    document.title = "The Ashen Carnival".to_owned();
    document.board = Board {
        width_in: 19.0,
        height_in: 19.0,
        preset: BoardPreset::Sheets19,
    };
    document.grid.pixels_per_inch = 51.2;
    document.grid.snap = grid_forge::model::SnapMode::Half;
    document.export.legend = LegendPlacement::SeparateSheet;
    document.layers = vec![
        Layer::new(LayerId::BaseMap),
        Layer::new(LayerId::Tokens),
        Layer::new(LayerId::Props),
        Layer::new(LayerId::GmPins),
    ];
    document.items.push(Item {
        id: 7,
        name: "Gilded Wagon".to_owned(),
        layer: LayerId::Props,
        kind: ItemKind::Footprint {
            footprint: FootprintKind::Large2x2,
        },
        x: 3.5,
        y: 4.0,
        width_in: 2.0,
        height_in: 2.0,
        rotation: 15.0,
        opacity: 0.9,
        locked: false,
        flip_h: true,
        flip_v: false,
    });
    document.pins.push(Pin {
        id: 2,
        number: 1,
        x: 7.25,
        y: 8.5,
        title: "Room 1: Carnival Entrance".to_owned(),
        notes: "The shield gate groans open. Read this aloud.".to_owned(),
        enemies: vec!["2 goblins".to_owned(), "1 bugbear".to_owned()],
        visible: true,
    });
    document.next_pin = 2;
    document
}

#[test]
fn gforge_project_round_trips_through_disk() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("ashen-carnival.gforge");
    let document = sample_document();
    save_document(&path, &document).unwrap();
    let raw = fs::read_to_string(&path).unwrap();
    assert!(raw.contains("The Ashen Carnival"));
    assert!(raw.contains("\"schema_version\": 1"));
    let restored = load_document(&path).unwrap();
    assert_eq!(restored, document);
}

#[test]
fn embedded_base_map_survives_source_deletion() {
    let temp = tempfile::tempdir().unwrap();
    let source_path = temp.path().join("base.png");
    let image = image::RgbImage::from_pixel(4, 4, image::Rgb([12, 34, 56]));
    image.save(&source_path).unwrap();

    let mut document = sample_document();
    document.embed_assets = true;
    document.base_map = Some(BaseMap {
        source: AssetSource::Path {
            path: source_path.to_string_lossy().into_owned(),
        },
        width_px: 4,
        height_px: 4,
        brightness: 5,
        contrast: -2,
        opacity: 0.85,
    });
    let path = temp.path().join("portable.gforge");
    save_document(&path, &document).unwrap();
    fs::remove_file(&source_path).unwrap();

    let restored = load_document(&path).unwrap();
    let base = restored.base_map.expect("embedded base map");
    assert!(base.source.is_embedded());
    let bytes = grid_forge::project::load_asset_bytes(&base.source, temp.path()).unwrap();
    assert!(!bytes.is_empty());
}

fn jxl_fixture(name: &str) -> PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

fn jxl_document() -> Document {
    let mut document = sample_document();
    document.base_map = Some(BaseMap {
        source: AssetSource::Path {
            path: "base.jxl".to_owned(),
        },
        width_px: 8,
        height_px: 8,
        brightness: 0,
        contrast: 0,
        opacity: 1.0,
    });
    document.items.push(Item {
        id: 8,
        name: "JXL Prop".to_owned(),
        layer: LayerId::Props,
        kind: ItemKind::Asset {
            source: AssetSource::Path {
                path: "prop.jxl".to_owned(),
            },
        },
        x: 1.0,
        y: 1.0,
        width_in: 2.0,
        height_in: 2.0,
        rotation: 0.0,
        opacity: 1.0,
        locked: false,
        flip_h: false,
        flip_v: false,
    });
    document
}

#[test]
fn jxl_relative_paths_round_trip() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("base.jxl");
    let prop = temp.path().join("prop.jxl");
    fs::copy(jxl_fixture("opaque_rgb_8.jxl"), &base).unwrap();
    fs::copy(jxl_fixture("transparent_rgba_8.jxl"), &prop).unwrap();
    let project_path = temp.path().join("jxl.gforge");
    let document = jxl_document();
    save_document(&project_path, &document).unwrap();
    let raw = fs::read_to_string(&project_path).unwrap();
    assert!(raw.contains("\"path\": \"base.jxl\""));
    assert!(raw.contains("\"path\": \"prop.jxl\""));

    let restored = load_document(&project_path).unwrap();
    let base_source = &restored.base_map.unwrap().source;
    assert!(base_source.path().unwrap().ends_with("base.jxl"));
    let base_image = grid_forge::project::load_asset_image(base_source, temp.path()).unwrap();
    assert_eq!(base_image.width(), 8);
    let prop_source = match &restored.items.last().unwrap().kind {
        ItemKind::Asset { source } => source,
        _ => panic!("expected prop asset"),
    };
    let prop_image = grid_forge::project::load_asset_image(prop_source, temp.path()).unwrap();
    assert_eq!(prop_image.to_rgba8().get_pixel(7, 7).0[3], 0);
}

#[test]
fn embedded_jxl_preserves_original_bytes_and_mime() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("base.jxl");
    let prop = temp.path().join("prop.jxl");
    fs::copy(jxl_fixture("opaque_rgb_8.jxl"), &base).unwrap();
    fs::copy(jxl_fixture("transparent_rgba_8.jxl"), &prop).unwrap();
    let base_bytes = fs::read(&base).unwrap();
    let prop_bytes = fs::read(&prop).unwrap();
    let project_path = temp.path().join("portable-jxl.gforge");
    let mut document = jxl_document();
    document.embed_assets = true;
    save_document(&project_path, &document).unwrap();
    let raw = fs::read_to_string(&project_path).unwrap();
    assert!(raw.contains("\"mime\": \"image/jxl\""));
    assert!(raw.contains("\"embedded\""));
    fs::remove_file(&base).unwrap();
    fs::remove_file(&prop).unwrap();

    let restored = load_document(&project_path).unwrap();
    let base_source = &restored.base_map.unwrap().source;
    assert!(base_source.is_embedded());
    assert_eq!(
        base_source.mime().map(str::to_owned),
        Some("image/jxl".to_owned())
    );
    assert_eq!(
        grid_forge::project::load_asset_bytes(base_source, temp.path()).unwrap(),
        base_bytes
    );
    let base_image = grid_forge::project::load_asset_image(base_source, temp.path()).unwrap();
    assert_eq!(base_image.width(), 8);

    let prop_source = match &restored.items.last().unwrap().kind {
        ItemKind::Asset { source } => source,
        _ => panic!("expected prop asset"),
    };
    assert_eq!(
        grid_forge::project::load_asset_bytes(prop_source, temp.path()).unwrap(),
        prop_bytes
    );
    let prop_image = grid_forge::project::load_asset_image(prop_source, temp.path()).unwrap();
    assert_eq!(prop_image.to_rgba8().get_pixel(7, 7).0[3], 0);
}
