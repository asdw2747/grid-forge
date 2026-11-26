//! `.gforge` project serialization with relative paths and optional embedded
//! image bytes.

use std::fs;
use std::path::{Path, PathBuf};

use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;
use image::DynamicImage;

use crate::decode;
use crate::model::{AssetSource, Document};
use crate::PROJECT_SCHEMA_VERSION;

pub fn load_document(path: &Path) -> Result<Document, String> {
    let text = fs::read_to_string(path)
        .map_err(|error| format!("Could not read {}: {error}", path.display()))?;
    let mut document: Document = serde_json::from_str(&text)
        .map_err(|error| format!("{} is not a valid .gforge project: {error}", path.display()))?;
    if document.schema_version > PROJECT_SCHEMA_VERSION {
        return Err(format!(
            "This project was written by a newer GridForge schema ({} > {}).",
            document.schema_version, PROJECT_SCHEMA_VERSION
        ));
    }
    let base = path.parent().unwrap_or_else(|| Path::new("."));
    resolve_document_paths(&mut document, base);
    document.normalize();
    Ok(document)
}

pub fn save_document(path: &Path, document: &Document) -> Result<(), String> {
    let base = path.parent().unwrap_or_else(|| Path::new("."));
    let mut stored = document.clone();
    stored.schema_version = PROJECT_SCHEMA_VERSION;
    stored.normalize();
    if stored.embed_assets {
        embed_document_assets(&mut stored, base)?;
    } else {
        for folder in &mut stored.asset_folders {
            *folder = make_project_relative(folder, base);
        }
        if let Some(base_map) = &mut stored.base_map {
            make_source_relative(&mut base_map.source, base);
        }
        for item in &mut stored.items {
            if let crate::model::ItemKind::Asset { source } = &mut item.kind {
                make_source_relative(source, base);
            }
        }
    }

    let json = serde_json::to_string_pretty(&stored)
        .map_err(|error| format!("Could not serialize the project: {error}"))?;
    let temporary = path.with_extension("gforge.tmp");
    fs::write(&temporary, json)
        .map_err(|error| format!("Could not write {}: {error}", temporary.display()))?;
    if path.exists() {
        fs::remove_file(path)
            .map_err(|error| format!("Could not replace {}: {error}", path.display()))?;
    }
    fs::rename(&temporary, path)
        .map_err(|error| format!("Could not finish saving {}: {error}", path.display()))?;
    Ok(())
}

pub fn load_asset_bytes(source: &AssetSource, project_dir: &Path) -> Result<Vec<u8>, String> {
    match source {
        AssetSource::Path { path } => {
            let resolved = resolve_path(path, project_dir);
            fs::read(&resolved)
                .map_err(|error| format!("Could not read asset {}: {error}", resolved.display()))
        }
        AssetSource::Embedded { name, data, .. } => BASE64
            .decode(data)
            .map_err(|error| format!("Embedded asset {name} is corrupt: {error}")),
    }
}

pub fn load_asset_image(source: &AssetSource, project_dir: &Path) -> Result<DynamicImage, String> {
    let bytes = load_asset_bytes(source, project_dir)?;
    decode::decode_bytes(&bytes, &source.display_name())
}

pub fn resolve_path(path: &str, project_dir: &Path) -> PathBuf {
    let candidate = Path::new(path);
    if candidate.is_absolute() {
        candidate.to_path_buf()
    } else {
        project_dir.join(candidate)
    }
}

pub fn embedded_from_bytes(name: String, bytes: &[u8]) -> AssetSource {
    AssetSource::Embedded {
        name,
        mime: Some(decode::detect_mime(bytes).to_owned()),
        data: BASE64.encode(bytes),
    }
}

fn resolve_document_paths(document: &mut Document, base: &Path) {
    for folder in &mut document.asset_folders {
        *folder = resolve_path(folder, base).to_string_lossy().into_owned();
    }
    if let Some(base_map) = &mut document.base_map {
        resolve_source(&mut base_map.source, base);
    }
    for item in &mut document.items {
        if let crate::model::ItemKind::Asset { source } = &mut item.kind {
            resolve_source(source, base);
        }
    }
}

fn resolve_source(source: &mut AssetSource, base: &Path) {
    if let AssetSource::Path { path } = source {
        *path = resolve_path(path, base).to_string_lossy().into_owned();
    }
}

fn make_source_relative(source: &mut AssetSource, base: &Path) {
    if let AssetSource::Path { path } = source {
        *path = make_project_relative(path, base);
    }
}

fn make_project_relative(path: &str, base: &Path) -> String {
    let candidate = Path::new(path);
    if !candidate.is_absolute() {
        return path.to_owned();
    }
    match candidate.strip_prefix(base) {
        Ok(relative) if !relative.as_os_str().is_empty() => relative.to_string_lossy().into_owned(),
        _ => candidate.to_string_lossy().into_owned(),
    }
}

fn embed_document_assets(document: &mut Document, project_dir: &Path) -> Result<(), String> {
    if let Some(base_map) = &mut document.base_map {
        embed_source(&mut base_map.source, project_dir)?;
    }
    for item in &mut document.items {
        if let crate::model::ItemKind::Asset { source } = &mut item.kind {
            embed_source(source, project_dir)?;
        }
    }
    Ok(())
}

fn embed_source(source: &mut AssetSource, project_dir: &Path) -> Result<(), String> {
    if source.is_embedded() {
        return Ok(());
    }
    let name = source.display_name();
    let bytes = load_asset_bytes(source, project_dir)?;
    *source = embedded_from_bytes(name, &bytes);
    Ok(())
}

pub fn default_export_path(project_path: Option<&Path>, title: &str, suffix: &str) -> PathBuf {
    let stem = crate::model::sanitize_stem(title);
    let directory = project_path
        .and_then(Path::parent)
        .map(Path::to_path_buf)
        .or_else(|| {
            std::env::var_os("HOME")
                .or_else(|| std::env::var_os("USERPROFILE"))
                .map(PathBuf::from)
        })
        .unwrap_or_else(|| PathBuf::from("."));
    directory.join(format!("{stem}-{suffix}.png"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Board, BoardPreset, GridSettings, Layer, LayerId, Pin};

    fn sample_document() -> Document {
        let mut document = Document::new();
        document.title = "Crypt of the Ember King".to_owned();
        document.board = Board {
            width_in: 19.0,
            height_in: 19.0,
            preset: BoardPreset::Sheets19,
        };
        document.grid = GridSettings {
            pixels_per_inch: 51.2,
            ..Default::default()
        };
        document.layers = vec![
            Layer::new(LayerId::BaseMap),
            Layer::new(LayerId::Tokens),
            Layer::new(LayerId::Props),
            Layer::new(LayerId::GmPins),
        ];
        document.pins.push(Pin {
            id: 1,
            number: 1,
            x: 4.0,
            y: 5.0,
            title: "Room 1: Carnival Entrance".to_owned(),
            notes: "The shield gate groans open.".to_owned(),
            enemies: vec!["2 goblins".to_owned(), "1 bugbear".to_owned()],
            visible: true,
        });
        document.next_pin = 2;
        document
    }

    #[test]
    fn project_json_round_trip() {
        let document = sample_document();
        let json = serde_json::to_string_pretty(&document).unwrap();
        let restored: Document = serde_json::from_str(&json).unwrap();
        assert_eq!(document, restored);
    }

    #[test]
    fn relative_paths_resolve_against_project_directory() {
        let temp = tempfile::tempdir().unwrap();
        let project_path = temp.path().join("map.gforge");
        let mut document = sample_document();
        document.asset_folders = vec![temp.path().join("assets").to_string_lossy().into_owned()];
        save_document(&project_path, &document).unwrap();
        let raw = fs::read_to_string(&project_path).unwrap();
        assert!(raw.contains("\"assets\""));
        let restored = load_document(&project_path).unwrap();
        assert_eq!(restored.board, document.board);
        assert_eq!(restored.pins, document.pins);
        assert!(Path::new(&restored.asset_folders[0]).is_absolute());
    }

    #[test]
    fn embedded_asset_round_trip() {
        let temp = tempfile::tempdir().unwrap();
        let project_path = temp.path().join("map.gforge");
        let mut document = sample_document();
        document.embed_assets = true;
        let mut image = image::RgbaImage::new(2, 2);
        image.put_pixel(0, 0, image::Rgba([0x38, 0xBD, 0xF8, 0xFF]));
        let image_path = temp.path().join("token.png");
        image.save(&image_path).unwrap();
        document.base_map = Some(crate::model::BaseMap {
            source: AssetSource::Path {
                path: image_path.to_string_lossy().into_owned(),
            },
            width_px: 2,
            height_px: 2,
            brightness: 0,
            contrast: 0,
            opacity: 1.0,
        });
        save_document(&project_path, &document).unwrap();
        let raw = fs::read_to_string(&project_path).unwrap();
        assert!(raw.contains("\"embedded\""));
        fs::remove_file(image_path).unwrap();
        let restored = load_document(&project_path).unwrap();
        let base = restored.base_map.unwrap();
        assert!(base.source.is_embedded());
        let bytes = load_asset_bytes(&base.source, temp.path()).unwrap();
        assert!(!bytes.is_empty());
    }
}
