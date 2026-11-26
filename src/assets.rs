//! Recursive PNG/JPEG/WebP asset folder browser and texture caches.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use egui::{ColorImage, Context, TextureHandle, TextureOptions};
use image::DynamicImage;

use crate::decode;

#[derive(Clone, Debug)]
pub struct AssetEntry {
    pub path: PathBuf,
    pub name: String,
    pub search_key: String,
}

#[derive(Default)]
pub struct AssetLibrary {
    pub folders: Vec<PathBuf>,
    pub entries: Vec<AssetEntry>,
    pub query: String,
    pub last_error: Option<String>,
    thumbnails: HashMap<PathBuf, TextureHandle>,
    images: HashMap<PathBuf, Arc<DynamicImage>>,
}

impl AssetLibrary {
    pub fn set_folders(&mut self, folders: Vec<PathBuf>) {
        self.folders = folders;
        self.rescan();
    }

    pub fn rescan(&mut self) {
        self.thumbnails.clear();
        self.entries.clear();
        self.last_error = None;
        for folder in &self.folders {
            if !folder.is_dir() {
                self.last_error = Some(format!("Asset folder not found: {}", folder.display()));
                continue;
            }
            scan_folder(folder, 0, &mut self.entries, &mut self.last_error);
        }
        self.entries.sort_by(|a, b| {
            a.name
                .to_lowercase()
                .cmp(&b.name.to_lowercase())
                .then_with(|| a.path.cmp(&b.path))
        });
        self.entries.dedup_by(|a, b| a.path == b.path);
    }

    pub fn visible_entries(&self) -> impl Iterator<Item = &AssetEntry> {
        let query = self.query.trim().to_lowercase();
        self.entries
            .iter()
            .filter(move |entry| query.is_empty() || entry.search_key.contains(&query))
    }

    pub fn count(&self) -> usize {
        self.entries.len()
    }

    pub fn thumbnail(&mut self, ctx: &Context, entry: &AssetEntry) -> Option<TextureHandle> {
        if let Some(texture) = self.thumbnails.get(&entry.path) {
            return Some(texture.clone());
        }
        let image = self.load_image(&entry.path).ok()?;
        let thumb = image.thumbnail(112, 112).to_rgba8();
        let (width, height) = thumb.dimensions();
        let color =
            ColorImage::from_rgba_unmultiplied([width as usize, height as usize], thumb.as_raw());
        let texture = ctx.load_texture(
            format!("asset-thumb:{}", entry.path.display()),
            color,
            TextureOptions::LINEAR,
        );
        self.thumbnails.insert(entry.path.clone(), texture.clone());
        Some(texture)
    }

    pub fn load_image(&mut self, path: &Path) -> Result<Arc<DynamicImage>, String> {
        if let Some(image) = self.images.get(path) {
            return Ok(Arc::clone(image));
        }
        let image = decode::decode_file(path)?;
        let image = Arc::new(image);
        self.images.insert(path.to_path_buf(), Arc::clone(&image));
        Ok(image)
    }

    pub fn cached_image(&self, path: &Path) -> Option<Arc<DynamicImage>> {
        self.images.get(path).cloned()
    }

    pub fn clear_images(&mut self) {
        self.images.clear();
        self.thumbnails.clear();
    }
}

fn scan_folder(
    folder: &Path,
    depth: usize,
    entries: &mut Vec<AssetEntry>,
    error: &mut Option<String>,
) {
    if depth > 12 || entries.len() >= 20_000 {
        return;
    }
    let read_dir = match std::fs::read_dir(folder) {
        Ok(read_dir) => read_dir,
        Err(problem) => {
            *error = Some(format!("Could not scan {}: {problem}", folder.display()));
            return;
        }
    };
    for entry in read_dir.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') {
            continue;
        }
        let file_type = match entry.file_type() {
            Ok(file_type) => file_type,
            Err(_) => continue,
        };
        if file_type.is_dir() {
            if !file_type.is_symlink() {
                scan_folder(&path, depth + 1, entries, error);
            }
            continue;
        }
        if !file_type.is_file() {
            continue;
        }
        let extension = path
            .extension()
            .and_then(|extension| extension.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase();
        if !matches!(extension.as_str(), "png" | "jpg" | "jpeg" | "webp" | "jxl") {
            continue;
        }
        let relative = path
            .strip_prefix(folder)
            .unwrap_or(&path)
            .to_string_lossy()
            .into_owned();
        entries.push(AssetEntry {
            path,
            name,
            search_key: relative.to_lowercase(),
        });
    }
}

#[derive(Clone, Debug)]
pub struct AssetDrag {
    pub path: PathBuf,
    pub name: String,
}
