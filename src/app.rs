//! Application controller: document lifecycle, undo, assets, shortcuts,
//! file drops, export jobs, and the three-pane frame.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use egui::{Color32, Context, Pos2, Rect, TextureHandle, TextureOptions, Vec2, ViewportCommand};
use image::{DynamicImage, RgbaImage};

use crate::assets::AssetLibrary;
use crate::decode;
use crate::export::{self, ExportJob, ExportKind, ExportScene};
use crate::geometry::Viewport;
use crate::grid as grid_math;
use crate::model::{
    snap_value, AssetSource, BaseMap, Document, FootprintKind, Item, ItemKind, LayerId, Pin,
};
use crate::project;
use crate::theme;

#[derive(Clone, Debug, PartialEq)]
pub enum Tool {
    Select,
    CalibrateGrid,
    AddPin,
    StampAsset { path: PathBuf, name: String },
    StampFootprint(FootprintKind),
}

impl Tool {
    pub fn hint(&self) -> String {
        match self {
            Self::Select => "Select, move, scale, and rotate items".to_owned(),
            Self::CalibrateGrid => {
                "Grid calibration: click two intersections on the base map".to_owned()
            }
            Self::AddPin => "GM pin: click the map to drop a numbered callout".to_owned(),
            Self::StampAsset { name, .. } => format!("Click to stamp {name}"),
            Self::StampFootprint(kind) => format!("Click to stamp {}", kind.short_label()),
        }
    }

    pub fn is_stamp(&self) -> bool {
        matches!(self, Self::StampAsset { .. } | Self::StampFootprint(_))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Selection {
    None,
    Item(u64),
    Pin(u64),
}

#[derive(Clone, Debug)]
pub enum DragState {
    None,
    MoveItem {
        id: u64,
        start_pointer: Pos2,
        original: Item,
    },
    ScaleItem {
        id: u64,
        corner: usize,
        fixed_world: Vec2,
        original: Item,
    },
    RotateItem {
        id: u64,
        start_pointer: Pos2,
        original: Item,
    },
    MovePin {
        id: u64,
        start_pointer: Pos2,
        original_x: f64,
        original_y: f64,
    },
}

#[derive(Clone, Debug)]
pub struct CalibrationState {
    pub first: Option<(f64, f64)>,
    pub second: Option<(f64, f64)>,
    pub squares: f64,
    pub result: Option<f64>,
}

impl Default for CalibrationState {
    fn default() -> Self {
        Self {
            first: None,
            second: None,
            squares: 10.0,
            result: None,
        }
    }
}

impl CalibrationState {
    pub fn reset(&mut self) {
        self.first = None;
        self.second = None;
        self.result = None;
    }

    pub fn push(&mut self, image_point: (f64, f64)) {
        if self.first.is_none() || self.second.is_some() {
            self.first = Some(image_point);
            self.second = None;
            self.result = None;
        } else {
            self.second = Some(image_point);
            self.recompute();
        }
    }

    pub fn recompute(&mut self) {
        self.result = match (self.first, self.second) {
            (Some((ax, ay)), Some((bx, by))) => {
                grid_math::calibration_ppi(ax, ay, bx, by, self.squares)
            }
            _ => None,
        };
    }
}

#[derive(Clone, Debug)]
pub struct Notice {
    pub text: String,
    pub color: Color32,
    pub born: Instant,
}

impl Notice {
    pub fn new(text: impl Into<String>, color: Color32) -> Self {
        Self {
            text: text.into(),
            color,
            born: Instant::now(),
        }
    }

    pub fn expired(&self) -> bool {
        self.born.elapsed() > Duration::from_secs(8)
    }
}

#[derive(Clone, Debug)]
pub enum PendingAction {
    New,
    Open(PathBuf),
    Quit,
}

pub struct GridForgeApp {
    pub(crate) doc: Document,
    pub(crate) project_path: Option<PathBuf>,
    pub(crate) dirty: bool,
    pub(crate) undo_stack: Vec<Document>,
    pub(crate) redo_stack: Vec<Document>,
    pub(crate) assets: AssetLibrary,
    pub(crate) base_image: Option<Arc<DynamicImage>>,
    pub(crate) base_preview: Option<TextureHandle>,
    pub(crate) base_preview_key: String,
    pub(crate) base_preview_base: Option<(String, RgbaImage)>,
    pub(crate) base_loaded_key: String,
    pub(crate) item_images: HashMap<String, Arc<DynamicImage>>,
    pub(crate) item_textures: HashMap<String, TextureHandle>,
    failed_assets: HashSet<String>,
    pub(crate) view: Viewport,
    pub(crate) tool: Tool,
    pub(crate) selection: Selection,
    pub(crate) drag: DragState,
    pub(crate) calibration: CalibrationState,
    pub(crate) export_job: Option<ExportJob>,
    pub(crate) notice: Option<Notice>,
    pub(crate) pending_action: Option<PendingAction>,
    pub(crate) pending_fit: bool,
    pub(crate) hover_world: Option<Vec2>,
    pub(crate) last_canvas_rect: Rect,
    pub(crate) last_window_title: String,
}

impl GridForgeApp {
    pub fn new(cc: &eframe::CreationContext<'_>, startup_path: Option<PathBuf>) -> Self {
        theme::apply(&cc.egui_ctx);
        let mut app = Self {
            doc: Document::new(),
            project_path: None,
            dirty: false,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            assets: AssetLibrary::default(),
            base_image: None,
            base_preview: None,
            base_preview_key: String::new(),
            base_preview_base: None,
            base_loaded_key: String::new(),
            item_images: HashMap::new(),
            item_textures: HashMap::new(),
            failed_assets: HashSet::new(),
            view: Viewport::default(),
            tool: Tool::Select,
            selection: Selection::None,
            drag: DragState::None,
            calibration: CalibrationState::default(),
            export_job: None,
            notice: None,
            pending_action: None,
            pending_fit: true,
            hover_world: None,
            last_canvas_rect: Rect::NOTHING,
            last_window_title: String::new(),
        };
        if let Some(path) = startup_path {
            if path.extension().and_then(|e| e.to_str()) == Some("gforge") {
                app.load_project_path(&path);
            }
        }
        app
    }

    pub fn project_dir(&self) -> PathBuf {
        self.project_path
            .as_ref()
            .and_then(|path| path.parent())
            .map(Path::to_path_buf)
            .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")))
    }

    pub fn document_title(&self) -> String {
        self.doc.title.clone()
    }

    pub fn set_notice(&mut self, text: impl Into<String>, color: Color32) {
        self.notice = Some(Notice::new(text, color));
    }

    pub fn push_undo(&mut self) {
        if self.undo_stack.len() >= 100 {
            self.undo_stack.remove(0);
        }
        self.undo_stack.push(self.doc.clone());
        self.redo_stack.clear();
        self.dirty = true;
    }

    pub fn undo(&mut self, ctx: &Context) {
        let Some(previous) = self.undo_stack.pop() else {
            return;
        };
        self.redo_stack.push(self.doc.clone());
        self.doc = previous;
        self.after_document_replaced(ctx);
        self.dirty = true;
    }

    pub fn redo(&mut self, ctx: &Context) {
        let Some(next) = self.redo_stack.pop() else {
            return;
        };
        self.undo_stack.push(self.doc.clone());
        self.doc = next;
        self.after_document_replaced(ctx);
        self.dirty = true;
    }

    fn after_document_replaced(&mut self, _ctx: &Context) {
        self.selection = match self.selection {
            Selection::Item(id) if self.doc.items.iter().any(|item| item.id == id) => {
                Selection::Item(id)
            }
            Selection::Pin(id) if self.doc.pins.iter().any(|pin| pin.id == id) => {
                Selection::Pin(id)
            }
            _ => Selection::None,
        };
        self.drag = DragState::None;
        self.sync_asset_folders();
        self.refresh_base_image(false);
        self.base_preview_key.clear();
    }

    fn sync_asset_folders(&mut self) {
        let folders: Vec<PathBuf> = self.doc.asset_folders.iter().map(PathBuf::from).collect();
        if folders != self.assets.folders {
            self.assets.set_folders(folders);
        }
    }

    pub fn new_project(&mut self) {
        self.doc = Document::new();
        self.project_path = None;
        self.dirty = false;
        self.undo_stack.clear();
        self.redo_stack.clear();
        self.assets = AssetLibrary::default();
        self.base_image = None;
        self.base_preview = None;
        self.base_preview_key.clear();
        self.base_preview_base = None;
        self.base_loaded_key.clear();
        self.item_images.clear();
        self.item_textures.clear();
        self.failed_assets.clear();
        self.selection = Selection::None;
        self.tool = Tool::Select;
        self.drag = DragState::None;
        self.calibration.reset();
        self.pending_fit = true;
        self.set_notice("New 22 x 28 in poster project created", theme::CYAN);
    }

    pub fn load_project_path(&mut self, path: &Path) {
        match project::load_document(path) {
            Ok(document) => {
                self.doc = document;
                self.project_path = Some(path.to_path_buf());
                self.dirty = false;
                self.undo_stack.clear();
                self.redo_stack.clear();
                self.item_images.clear();
                self.item_textures.clear();
                self.failed_assets.clear();
                self.selection = Selection::None;
                self.tool = Tool::Select;
                self.drag = DragState::None;
                self.calibration.reset();
                self.pending_fit = true;
                self.assets
                    .set_folders(self.doc.asset_folders.iter().map(PathBuf::from).collect());
                self.base_loaded_key.clear();
                self.refresh_base_image(true);
                self.set_notice(format!("Opened {}", path.display()), theme::SUCCESS);
            }
            Err(error) => self.set_notice(error, theme::ERROR),
        }
    }

    pub fn save_project(&mut self, force_dialog: bool) -> bool {
        let path = if force_dialog || self.project_path.is_none() {
            let default_name = format!("{}.gforge", crate::model::sanitize_stem(&self.doc.title));
            let Some(mut chosen) = rfd::FileDialog::new()
                .add_filter("GridForge project", &["gforge"])
                .set_file_name(default_name)
                .save_file()
            else {
                return false;
            };
            if chosen.extension().and_then(|e| e.to_str()) != Some("gforge") {
                chosen.set_extension("gforge");
            }
            chosen
        } else {
            self.project_path
                .clone()
                .expect("project path checked above")
        };

        match project::save_document(&path, &self.doc) {
            Ok(()) => {
                self.project_path = Some(path.clone());
                self.dirty = false;
                self.set_notice(format!("Saved {}", path.display()), theme::SUCCESS);
                true
            }
            Err(error) => {
                self.set_notice(error, theme::ERROR);
                false
            }
        }
    }

    pub fn request_new(&mut self) {
        if self.dirty {
            self.pending_action = Some(PendingAction::New);
        } else {
            self.new_project();
        }
    }

    pub fn request_open(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("GridForge project", &["gforge"])
            .pick_file()
        else {
            return;
        };
        if self.dirty {
            self.pending_action = Some(PendingAction::Open(path));
        } else {
            self.load_project_path(&path);
        }
    }

    pub fn execute_pending(&mut self, action: PendingAction) {
        match action {
            PendingAction::New => {
                self.new_project();
            }
            PendingAction::Open(path) => self.load_project_path(&path),
            PendingAction::Quit => {
                // The viewport command is sent by the close handler on the
                // next frame after dirty has been cleared.
            }
        }
    }

    pub fn import_base_map_dialog(&mut self, ctx: &Context) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter(
                "Map images (PNG, JPEG, WebP, JXL)",
                &["png", "jpg", "jpeg", "webp", "jxl"],
            )
            .pick_file()
        else {
            return;
        };
        self.set_base_map_from_path(&path, ctx);
    }

    pub fn set_base_map_from_path(&mut self, path: &Path, ctx: &Context) {
        let source = AssetSource::Path {
            path: path.to_string_lossy().into_owned(),
        };
        let bytes = match std::fs::read(path) {
            Ok(bytes) => bytes,
            Err(error) => {
                self.set_notice(
                    format!("Could not read {}: {error}", path.display()),
                    theme::ERROR,
                );
                return;
            }
        };
        let label = path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("base map");
        match decode::decode_bytes_with_ppi(&bytes, label) {
            Ok((image, detected)) => {
                let width_px = image.width();
                let height_px = image.height();
                self.push_undo();
                self.doc.base_map = Some(BaseMap {
                    source,
                    width_px,
                    height_px,
                    brightness: 0,
                    contrast: 0,
                    opacity: 1.0,
                });
                if let Some(ppi) = detected.filter(|ppi| ppi.is_finite() && *ppi > 5.0) {
                    self.doc.grid.pixels_per_inch = (ppi * 100.0).round() / 100.0;
                }
                self.base_image = Some(Arc::new(image));
                self.base_preview = None;
                self.base_preview_key.clear();
                self.base_preview_base = None;
                self.base_loaded_key = self
                    .doc
                    .base_map
                    .as_ref()
                    .map(|base| export::asset_key(&base.source))
                    .unwrap_or_default();
                if self.doc.title == "Untitled Map" {
                    if let Some(stem) = path.file_stem().and_then(|stem| stem.to_str()) {
                        self.doc.title = stem.replace(['_', '-'], " ");
                    }
                }
                self.selection = Selection::None;
                self.dirty = true;
                self.pending_fit = true;
                let note = if let Some(ppi) = detected {
                    format!(
                        "Imported {} x {} px - detected {:.1} source pixels per inch",
                        width_px, height_px, ppi
                    )
                } else {
                    format!(
                        "Imported {} x {} px - calibrate the 1-inch grid",
                        width_px, height_px
                    )
                };
                self.set_notice(note, theme::CYAN);
                let _ = ctx;
            }
            Err(error) => self.set_notice(error, theme::ERROR),
        }
    }

    pub fn refresh_base_image(&mut self, force: bool) {
        let Some(base) = &self.doc.base_map else {
            self.base_image = None;
            self.base_loaded_key.clear();
            self.base_preview = None;
            self.base_preview_key.clear();
            self.base_preview_base = None;
            return;
        };
        let key = export::asset_key(&base.source);
        if !force && key == self.base_loaded_key && self.base_image.is_some() {
            return;
        }
        match project::load_asset_image(&base.source, &self.project_dir()) {
            Ok(image) => {
                self.base_image = Some(Arc::new(image));
                self.base_loaded_key = key;
                self.base_preview = None;
                self.base_preview_key.clear();
                self.base_preview_base = None;
            }
            Err(error) => {
                self.base_image = None;
                self.base_loaded_key.clear();
                self.base_preview = None;
                self.base_preview_key.clear();
                self.base_preview_base = None;
                self.set_notice(error, theme::ERROR);
            }
        }
    }

    pub fn add_asset_folder(&mut self) {
        let Some(folder) = rfd::FileDialog::new().pick_folder() else {
            return;
        };
        let folder_string = folder.to_string_lossy().into_owned();
        if self.doc.asset_folders.contains(&folder_string) {
            self.set_notice("That asset folder is already in the tray", theme::MUTED);
            return;
        }
        self.push_undo();
        self.doc.asset_folders.push(folder_string);
        self.sync_asset_folders();
        self.dirty = true;
        self.set_notice(
            format!(
                "Scanning {} - {} assets found",
                folder.display(),
                self.assets.count()
            ),
            theme::SUCCESS,
        );
    }

    pub fn remove_asset_folder(&mut self, index: usize) {
        if index >= self.doc.asset_folders.len() {
            return;
        }
        self.push_undo();
        let removed = self.doc.asset_folders.remove(index);
        self.sync_asset_folders();
        self.dirty = true;
        self.set_notice(format!("Removed asset folder {removed}"), theme::MUTED);
    }

    pub fn rescan_assets(&mut self) {
        self.assets.rescan();
        self.set_notice(
            format!("Asset tray rescanned - {} files", self.assets.count()),
            theme::CYAN,
        );
    }

    pub fn ensure_base_preview(&mut self, ctx: &Context) {
        let Some(base) = &self.doc.base_map else {
            self.base_preview = None;
            self.base_preview_key.clear();
            self.base_preview_base = None;
            return;
        };
        let Some(image) = &self.base_image else {
            return;
        };
        let source_key = format!(
            "{}|{}x{}",
            export::asset_key(&base.source),
            image.width(),
            image.height()
        );
        if self
            .base_preview_base
            .as_ref()
            .is_none_or(|(cached, _)| cached != &source_key)
        {
            let rgba = image.to_rgba8();
            let rgba = if image.width() > 1600 || image.height() > 1600 {
                let scale = 1600.0 / image.width().max(image.height()) as f64;
                let width = (image.width() as f64 * scale).round().max(1.0) as u32;
                let height = (image.height() as f64 * scale).round().max(1.0) as u32;
                crate::raster::resize_lanczos(&rgba, width, height)
            } else {
                rgba
            };
            self.base_preview_base = Some((source_key.clone(), rgba));
        }
        let key = format!("{source_key}|{}|{}", base.brightness, base.contrast);
        if key == self.base_preview_key && self.base_preview.is_some() {
            return;
        }
        let toned = self
            .base_preview_base
            .as_ref()
            .map(|(_, rgba)| crate::raster::apply_tone(rgba, base.brightness, base.contrast))
            .unwrap_or_default();
        let color_image = egui::ColorImage::from_rgba_unmultiplied(
            [toned.width() as usize, toned.height() as usize],
            toned.as_raw(),
        );
        self.base_preview = Some(ctx.load_texture(
            format!("base-preview:{key}"),
            color_image,
            TextureOptions::LINEAR,
        ));
        self.base_preview_key = key;
    }

    pub fn ensure_item_assets(&mut self, ctx: &Context) {
        let mut needed: Vec<(String, AssetSource)> = Vec::new();
        for item in &self.doc.items {
            if !self.doc.layer(item.layer).visible || item.layer == LayerId::GmPins {
                continue;
            }
            if let ItemKind::Asset { source } = &item.kind {
                let key = export::asset_key(source);
                if !self.item_textures.contains_key(&key) && !self.failed_assets.contains(&key) {
                    needed.push((key, source.clone()));
                }
            }
        }
        for (key, source) in needed {
            match project::load_asset_image(&source, &self.project_dir()) {
                Ok(image) => {
                    let display = if image.width() > 2048 || image.height() > 2048 {
                        image.thumbnail(2048, 2048)
                    } else {
                        image.clone()
                    };
                    let rgba = display.to_rgba8();
                    let color_image = egui::ColorImage::from_rgba_unmultiplied(
                        [rgba.width() as usize, rgba.height() as usize],
                        rgba.as_raw(),
                    );
                    let texture = ctx.load_texture(
                        format!("item:{key}"),
                        color_image,
                        TextureOptions::LINEAR,
                    );
                    self.item_textures.insert(key.clone(), texture);
                    self.item_images.insert(key, Arc::new(image));
                }
                Err(error) => {
                    self.failed_assets.insert(key);
                    self.set_notice(error, theme::ERROR);
                }
            }
        }
    }

    pub fn place_asset_path(&mut self, path: &Path, world: Vec2) {
        let source = AssetSource::Path {
            path: path.to_string_lossy().into_owned(),
        };
        let image = match project::load_asset_image(&source, &self.project_dir()) {
            Ok(image) => image,
            Err(error) => {
                self.set_notice(error, theme::ERROR);
                return;
            }
        };
        let ppi = self.doc.grid.pixels_per_inch.max(1.0);
        let mut width = image.width() as f64 / ppi;
        let mut height = image.height() as f64 / ppi;
        let longest = width.max(height);
        if longest > 8.0 {
            let scale = 8.0 / longest;
            width *= scale;
            height *= scale;
        } else if longest < 0.5 && longest > 0.0 {
            let scale = 0.5 / longest;
            width *= scale;
            height *= scale;
        }
        width = width.max(0.15);
        height = height.max(0.15);
        let snap = self.doc.grid.snap;
        let x = snap_value(world.x as f64 - width / 2.0, snap);
        let y = snap_value(world.y as f64 - height / 2.0, snap);
        let name = path
            .file_stem()
            .and_then(|stem| stem.to_str())
            .unwrap_or("Prop")
            .replace(['_', '-'], " ");
        let key = export::asset_key(&source);
        self.item_images
            .entry(key)
            .or_insert_with(|| Arc::new(image));
        let id = self.doc.next_item_id();
        self.push_undo();
        self.doc.items.push(Item {
            id,
            name,
            layer: LayerId::Props,
            kind: ItemKind::Asset { source },
            x,
            y,
            width_in: width,
            height_in: height,
            rotation: 0.0,
            opacity: 1.0,
            locked: false,
            flip_h: false,
            flip_v: false,
        });
        self.selection = Selection::Item(id);
        self.tool = Tool::Select;
        self.dirty = true;
    }

    pub fn place_footprint(&mut self, kind: FootprintKind, world: Vec2) {
        let (width, height) = kind.size_in();
        let snap = self.doc.grid.snap;
        let x = snap_value(world.x as f64 - width / 2.0, snap);
        let y = snap_value(world.y as f64 - height / 2.0, snap);
        let id = self.doc.next_item_id();
        self.push_undo();
        self.doc.items.push(Item {
            id,
            name: kind.label().to_owned(),
            layer: LayerId::Tokens,
            kind: ItemKind::Footprint { footprint: kind },
            x,
            y,
            width_in: width,
            height_in: height,
            rotation: 0.0,
            opacity: 0.78,
            locked: false,
            flip_h: false,
            flip_v: false,
        });
        self.selection = Selection::Item(id);
        self.tool = Tool::Select;
        self.dirty = true;
    }

    pub fn add_pin_at(&mut self, world: Vec2) {
        let number = self.doc.allocate_pin_number();
        let id = self.doc.next_pin_id();
        self.push_undo();
        self.doc.pins.push(Pin {
            id,
            number,
            x: world.x as f64,
            y: world.y as f64,
            title: format!("Room {number}"),
            notes: String::new(),
            enemies: Vec::new(),
            visible: true,
        });
        self.selection = Selection::Pin(id);
        self.dirty = true;
        self.set_notice(format!("GM pin {number} added"), theme::AMBER);
    }

    pub fn calibration_click(&mut self, world: Vec2) {
        let ppi = self.doc.grid.pixels_per_inch.max(0.1);
        let image_point = (world.x as f64 * ppi, world.y as f64 * ppi);
        self.calibration.push(image_point);
        if self.calibration.second.is_some() {
            self.calibration.recompute();
        }
    }

    pub fn apply_calibration(&mut self) {
        let Some(ppi) = self.calibration.result else {
            self.set_notice(
                "Calibration needs two points and a square count",
                theme::ERROR,
            );
            return;
        };
        self.push_undo();
        self.doc.grid.pixels_per_inch = (ppi * 100.0).round() / 100.0;
        self.dirty = true;
        self.base_preview_key.clear();
        self.tool = Tool::Select;
        self.calibration.reset();
        self.set_notice(
            format!("Grid calibrated to {:.2} source pixels per inch", ppi),
            theme::SUCCESS,
        );
    }

    pub fn selected_item(&self) -> Option<&Item> {
        match self.selection {
            Selection::Item(id) => self.doc.items.iter().find(|item| item.id == id),
            _ => None,
        }
    }

    pub fn selected_item_mut(&mut self) -> Option<&mut Item> {
        match self.selection {
            Selection::Item(id) => self.doc.items.iter_mut().find(|item| item.id == id),
            _ => None,
        }
    }

    pub fn selected_pin(&self) -> Option<&Pin> {
        match self.selection {
            Selection::Pin(id) => self.doc.pins.iter().find(|pin| pin.id == id),
            _ => None,
        }
    }

    pub fn selected_pin_mut(&mut self) -> Option<&mut Pin> {
        match self.selection {
            Selection::Pin(id) => self.doc.pins.iter_mut().find(|pin| pin.id == id),
            _ => None,
        }
    }

    pub fn delete_selection(&mut self) {
        match self.selection {
            Selection::Item(id) => {
                if let Some(index) = self.doc.items.iter().position(|item| item.id == id) {
                    let item = &self.doc.items[index];
                    if item.locked || self.doc.layer(item.layer).locked {
                        self.set_notice(
                            "Unlock the item or its layer before deleting it",
                            theme::WARNING,
                        );
                        return;
                    }
                    self.push_undo();
                    self.doc.items.remove(index);
                    self.selection = Selection::None;
                    self.dirty = true;
                }
            }
            Selection::Pin(id) => {
                if let Some(index) = self.doc.pins.iter().position(|pin| pin.id == id) {
                    self.push_undo();
                    self.doc.pins.remove(index);
                    self.selection = Selection::None;
                    self.dirty = true;
                }
            }
            Selection::None => {}
        }
    }

    pub fn duplicate_selected(&mut self) {
        match self.selection {
            Selection::Item(id) => {
                if let Some(original) = self.doc.items.iter().find(|item| item.id == id).cloned() {
                    let new_id = self.doc.next_item_id();
                    self.push_undo();
                    let mut copy = original;
                    copy.id = new_id;
                    copy.x += 0.5;
                    copy.y += 0.5;
                    copy.name = format!("{} copy", copy.name);
                    self.doc.items.push(copy);
                    self.selection = Selection::Item(new_id);
                    self.dirty = true;
                }
            }
            Selection::Pin(id) => {
                if let Some(original) = self.doc.pins.iter().find(|pin| pin.id == id).cloned() {
                    let number = self.doc.allocate_pin_number();
                    let new_id = self.doc.next_pin_id();
                    self.push_undo();
                    let mut copy = original;
                    copy.id = new_id;
                    copy.number = number;
                    copy.x += 0.25;
                    copy.y += 0.25;
                    copy.title = format!("{} copy", copy.title);
                    self.doc.pins.push(copy);
                    self.selection = Selection::Pin(new_id);
                    self.dirty = true;
                }
            }
            Selection::None => {}
        }
    }

    pub fn flip_selected(&mut self, horizontal: bool) {
        if self.selected_item().is_none() {
            return;
        }
        self.push_undo();
        if let Some(item) = self.selected_item_mut() {
            if horizontal {
                item.flip_h = !item.flip_h;
            } else {
                item.flip_v = !item.flip_v;
            }
            self.dirty = true;
        }
    }

    pub fn bring_forward(&mut self) {
        let Selection::Item(id) = self.selection else {
            return;
        };
        let Some(index) = self.doc.items.iter().position(|item| item.id == id) else {
            return;
        };
        let layer = self.doc.items[index].layer;
        if let Some(next) = (index + 1..self.doc.items.len())
            .find(|candidate| self.doc.items[*candidate].layer == layer)
        {
            self.push_undo();
            self.doc.items.swap(index, next);
            self.dirty = true;
        }
    }

    pub fn send_backward(&mut self) {
        let Selection::Item(id) = self.selection else {
            return;
        };
        let Some(index) = self.doc.items.iter().position(|item| item.id == id) else {
            return;
        };
        let layer = self.doc.items[index].layer;
        if let Some(previous) = (0..index)
            .rev()
            .find(|candidate| self.doc.items[*candidate].layer == layer)
        {
            self.push_undo();
            self.doc.items.swap(index, previous);
            self.dirty = true;
        }
    }

    pub fn build_export_scene(&mut self) -> Result<ExportScene, String> {
        let project_dir = self.project_dir();
        let mut item_images = self.item_images.clone();
        for item in &self.doc.items {
            if !self.doc.layer(item.layer).visible || item.layer == LayerId::GmPins {
                continue;
            }
            if let ItemKind::Asset { source } = &item.kind {
                let key = export::asset_key(source);
                if let std::collections::hash_map::Entry::Vacant(entry) = item_images.entry(key) {
                    let image = project::load_asset_image(source, &project_dir)?;
                    entry.insert(Arc::new(image));
                }
            }
        }
        let base_image = if self.doc.base_map.is_some() {
            if self.base_image.is_none() {
                self.refresh_base_image(true);
            }
            if self.base_image.is_none() {
                return Err("The base map image could not be loaded for export.".to_owned());
            }
            self.base_image.clone()
        } else {
            None
        };
        Ok(ExportScene {
            document: self.doc.clone(),
            base_image,
            item_images,
            project_dir,
        })
    }

    pub fn start_export(&mut self, kind: ExportKind, ctx: &Context) {
        if self.export_job.is_some() {
            self.set_notice("An export is already running", theme::WARNING);
            return;
        }
        let scene = match self.build_export_scene() {
            Ok(scene) => scene,
            Err(error) => {
                self.set_notice(error, theme::ERROR);
                return;
            }
        };
        let dpi = self.doc.export.dpi.round() as u32;
        let suffix = match kind {
            ExportKind::Player => format!("player-{dpi}dpi"),
            ExportKind::Gm => format!("gm-{dpi}dpi"),
        };
        let default =
            project::default_export_path(self.project_path.as_deref(), &self.doc.title, &suffix);
        let Some(mut path) = rfd::FileDialog::new()
            .add_filter("PNG image", &["png"])
            .set_file_name(
                default
                    .file_name()
                    .and_then(|name| name.to_str())
                    .unwrap_or("gridforge-export.png"),
            )
            .save_file()
        else {
            return;
        };
        if path.extension().and_then(|e| e.to_str()) != Some("png") {
            path.set_extension("png");
        }
        self.export_job = Some(export::start_export(path, scene, kind));
        self.set_notice(format!("Rendering {} export...", kind.label()), theme::CYAN);
        ctx.request_repaint();
    }

    fn poll_export(&mut self, ctx: &Context) {
        let result = self.export_job.as_ref().and_then(ExportJob::poll);
        if let Some(result) = result {
            self.export_job = None;
            match result {
                Ok(summary) => {
                    self.set_notice(summary.headline(), theme::SUCCESS);
                }
                Err(error) => self.set_notice(error, theme::ERROR),
            }
        }
        if self.export_job.is_some() {
            ctx.request_repaint_after(Duration::from_millis(80));
        }
    }

    pub fn handle_shortcuts(&mut self, ctx: &Context) {
        if ctx.egui_wants_keyboard_input() {
            return;
        }
        use egui::Key;
        let mut save = false;
        let mut undo = false;
        let mut redo = false;
        let mut duplicate = false;
        let mut delete = false;
        let mut flip_h = false;
        let mut flip_v = false;
        let mut fit = false;
        let mut escape = false;
        ctx.input_mut(|input| {
            save = input.consume_key(egui::Modifiers::CTRL, Key::S);
            undo = input.consume_key(egui::Modifiers::CTRL, Key::Z);
            redo = input.consume_key(egui::Modifiers::CTRL, Key::Y)
                || input.consume_key(
                    egui::Modifiers {
                        ctrl: true,
                        shift: true,
                        ..Default::default()
                    },
                    Key::Z,
                );
            duplicate = input.consume_key(egui::Modifiers::CTRL, Key::D);
            delete = input.consume_key(egui::Modifiers::NONE, Key::Delete)
                || input.consume_key(egui::Modifiers::NONE, Key::Backspace);
            flip_h = input.consume_key(egui::Modifiers::NONE, Key::H);
            flip_v = input.consume_key(egui::Modifiers::NONE, Key::V);
            fit = input.consume_key(egui::Modifiers::NONE, Key::F);
            escape = input.consume_key(egui::Modifiers::NONE, Key::Escape);
        });
        if save {
            self.save_project(false);
        }
        if undo {
            self.undo(ctx);
        }
        if redo {
            self.redo(ctx);
        }
        if duplicate {
            self.duplicate_selected();
        }
        if delete {
            self.delete_selection();
        }
        if flip_h {
            self.flip_selected(true);
        }
        if flip_v {
            self.flip_selected(false);
        }
        if fit {
            self.pending_fit = true;
        }
        if escape {
            self.tool = Tool::Select;
            self.calibration.reset();
            self.drag = DragState::None;
        }
    }

    pub fn handle_file_drops(&mut self, ctx: &Context) {
        let dropped: Vec<PathBuf> = ctx.input(|input| {
            input
                .raw
                .dropped_files
                .iter()
                .map(|file| file.path().to_path_buf())
                .collect()
        });
        if dropped.is_empty() {
            return;
        }
        let pointer = ctx
            .input(|input| input.pointer.hover_pos())
            .unwrap_or_else(|| self.last_canvas_rect.center());
        for path in dropped {
            let extension = path
                .extension()
                .and_then(|extension| extension.to_str())
                .unwrap_or_default()
                .to_ascii_lowercase();
            match extension.as_str() {
                "gforge" => {
                    if self.dirty {
                        self.pending_action = Some(PendingAction::Open(path));
                    } else {
                        self.load_project_path(&path);
                    }
                }
                "png" | "jpg" | "jpeg" | "webp" | "jxl" => {
                    if self.doc.base_map.is_none() {
                        self.set_base_map_from_path(&path, ctx);
                    } else {
                        let world = if self.last_canvas_rect.contains(pointer) {
                            self.view.screen_to_world(self.last_canvas_rect, pointer)
                        } else {
                            Vec2::new(
                                self.doc.board.width_in as f32 / 2.0,
                                self.doc.board.height_in as f32 / 2.0,
                            )
                        };
                        self.place_asset_path(&path, world);
                    }
                }
                _ => self.set_notice(
                    format!("Unsupported drop: {}", path.display()),
                    theme::WARNING,
                ),
            }
        }
    }

    pub fn handle_close_request(&mut self, ctx: &Context) {
        if ctx.input(|input| input.viewport().close_requested()) && self.dirty {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            if self.pending_action.is_none() {
                self.pending_action = Some(PendingAction::Quit);
            }
        }
    }

    fn update_window_title(&mut self, ctx: &Context) {
        let title = if self.dirty {
            format!("GridForge - {} *", self.doc.title)
        } else {
            format!("GridForge - {}", self.doc.title)
        };
        if title != self.last_window_title {
            ctx.send_viewport_cmd(ViewportCommand::Title(title.clone()));
            self.last_window_title = title;
        }
    }

    fn draw_workspace(&mut self, ui: &mut egui::Ui) {
        crate::ui::top::top_bar(self, ui);
        crate::ui::status::status_bar(self, ui);
        egui::CentralPanel::default_margins()
            .frame(egui::Frame::new().fill(theme::BG))
            .show(ui, |ui| {
                let outer = ui.max_rect();
                let left_width = 266.0_f32.min(outer.width() * 0.28);
                let right_width = 296.0_f32.min(outer.width() * 0.30);
                let left_rect =
                    egui::Rect::from_min_size(outer.min, egui::vec2(left_width, outer.height()));
                let right_rect = egui::Rect::from_min_max(
                    egui::pos2(outer.right() - right_width, outer.top()),
                    outer.right_bottom(),
                );
                let center_rect = egui::Rect::from_min_max(
                    egui::pos2(left_rect.right(), outer.top()),
                    egui::pos2(right_rect.left(), outer.bottom()),
                );

                let mut left_ui = ui.new_child(
                    egui::UiBuilder::new()
                        .id_salt("gridforge_left_ui")
                        .max_rect(left_rect)
                        .layout(egui::Layout::top_down(egui::Align::Min)),
                );
                left_ui.shrink_clip_rect(left_rect);
                crate::ui::left::left_panel(self, &mut left_ui);

                let mut center_ui = ui.new_child(
                    egui::UiBuilder::new()
                        .id_salt("gridforge_canvas_ui")
                        .max_rect(center_rect)
                        .layout(egui::Layout::top_down(egui::Align::Min)),
                );
                center_ui.shrink_clip_rect(center_rect);
                self.canvas_contents(&mut center_ui);

                let mut right_ui = ui.new_child(
                    egui::UiBuilder::new()
                        .id_salt("gridforge_right_ui")
                        .max_rect(right_rect)
                        .layout(egui::Layout::top_down(egui::Align::Min)),
                );
                right_ui.shrink_clip_rect(right_rect);
                crate::ui::right::right_panel(self, &mut right_ui);
            });
    }
}

impl eframe::App for GridForgeApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.poll_export(&ctx);
        self.handle_shortcuts(&ctx);
        self.handle_file_drops(&ctx);
        self.handle_close_request(&ctx);
        self.ensure_base_preview(&ctx);
        self.ensure_item_assets(&ctx);
        self.draw_workspace(ui);
        crate::ui::show_unsaved_modal(self, &ctx);
        self.update_window_title(&ctx);
        if let Some(notice) = &self.notice {
            if notice.expired() {
                self.notice = None;
            }
        }
        if self.notice.is_some() || self.export_job.is_some() {
            ctx.request_repaint_after(Duration::from_millis(200));
        }
    }
}

/// Shared helper for drag-value/slider controls: snapshot the document at the
/// start of a drag or when a field gains focus, not on every frame.
pub fn snapshot_on_edit(app: &mut GridForgeApp, response: &egui::Response) {
    if response.drag_started() || response.gained_focus() {
        app.push_undo();
    }
}
