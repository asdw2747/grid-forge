//! Serializable document model. Runtime image caches and egui handles live
//! outside this module so `.gforge` files stay human-readable.

use serde::{Deserialize, Serialize};

use crate::{DEFAULT_EXPORT_DPI, PROJECT_SCHEMA_VERSION};

pub const MM_PER_INCH: f64 = 25.4;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BoardPreset {
    BossRoom12,
    Sheets19,
    #[default]
    Poster22x28,
    Custom,
}

impl BoardPreset {
    pub fn label(self) -> &'static str {
        match self {
            Self::BossRoom12 => "12 x 12 in (Boss Room)",
            Self::Sheets19 => "19 x 19 in (3 x 3 Letter Sheets)",
            Self::Poster22x28 => "22 x 28 in (Full Poster Board)",
            Self::Custom => "Custom",
        }
    }

    pub fn dimensions(self) -> Option<(f64, f64)> {
        match self {
            Self::BossRoom12 => Some((12.0, 12.0)),
            Self::Sheets19 => Some((19.0, 19.0)),
            Self::Poster22x28 => Some((22.0, 28.0)),
            Self::Custom => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Board {
    pub width_in: f64,
    pub height_in: f64,
    pub preset: BoardPreset,
}

impl Default for Board {
    fn default() -> Self {
        Self {
            width_in: 22.0,
            height_in: 28.0,
            preset: BoardPreset::Poster22x28,
        }
    }
}

impl Board {
    pub fn apply_preset(&mut self, preset: BoardPreset) {
        if let Some((w, h)) = preset.dimensions() {
            self.width_in = w;
            self.height_in = h;
        }
        self.preset = preset;
    }

    pub fn pixel_dimensions(&self, dpi: f64) -> (u32, u32) {
        let w = (self.width_in * dpi).round().max(1.0) as u32;
        let h = (self.height_in * dpi).round().max(1.0) as u32;
        (w, h)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SnapMode {
    #[default]
    Full,
    Half,
    Free,
}

impl SnapMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Full => "Full Square",
            Self::Half => "Half Square",
            Self::Free => "Free",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PaperSize {
    #[default]
    Letter,
    A4,
}

impl PaperSize {
    pub fn label(self) -> &'static str {
        match self {
            Self::Letter => "Letter (8.5 x 11 in)",
            Self::A4 => "A4 (210 x 297 mm)",
        }
    }

    pub fn dimensions_in(self) -> (f64, f64) {
        match self {
            Self::Letter => (8.5, 11.0),
            Self::A4 => (210.0 / MM_PER_INCH, 297.0 / MM_PER_INCH),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GridSettings {
    pub pixels_per_inch: f64,
    pub show: bool,
    pub color: [u8; 4],
    pub opacity: f32,
    pub thickness_px: f32,
    pub snap: SnapMode,
    pub rotation_snap: bool,
    pub show_guides: bool,
    pub show_poster_guide: bool,
    pub show_sheet_guides: bool,
    pub include_in_export: bool,
    pub paper: PaperSize,
    pub sheet_overlap_in: f64,
}

impl Default for GridSettings {
    fn default() -> Self {
        Self {
            pixels_per_inch: 100.0,
            show: true,
            color: [0x38, 0xBD, 0xF8, 255],
            opacity: 0.42,
            thickness_px: 1.0,
            snap: SnapMode::Full,
            rotation_snap: true,
            show_guides: true,
            show_poster_guide: false,
            show_sheet_guides: false,
            include_in_export: true,
            paper: PaperSize::Letter,
            sheet_overlap_in: 0.25,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum AssetSource {
    Path {
        path: String,
    },
    Embedded {
        name: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        mime: Option<String>,
        data: String,
    },
}

impl AssetSource {
    pub fn path(&self) -> Option<&str> {
        match self {
            Self::Path { path } => Some(path),
            Self::Embedded { .. } => None,
        }
    }

    pub fn display_name(&self) -> String {
        match self {
            Self::Path { path } => std::path::Path::new(path)
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or(path)
                .to_owned(),
            Self::Embedded { name, .. } => name.clone(),
        }
    }

    pub fn is_embedded(&self) -> bool {
        matches!(self, Self::Embedded { .. })
    }

    pub fn mime(&self) -> Option<&str> {
        match self {
            Self::Embedded { mime, .. } => mime.as_deref(),
            Self::Path { .. } => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BaseMap {
    pub source: AssetSource,
    pub width_px: u32,
    pub height_px: u32,
    pub brightness: i32,
    pub contrast: i32,
    pub opacity: f32,
}

impl BaseMap {
    pub fn physical_size_in(&self, pixels_per_inch: f64) -> (f64, f64) {
        let ppi = pixels_per_inch.max(1.0);
        (self.width_px as f64 / ppi, self.height_px as f64 / ppi)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LayerId {
    BaseMap,
    Props,
    Tokens,
    GmPins,
}

impl LayerId {
    pub const ALL: [Self; 4] = [Self::BaseMap, Self::Props, Self::Tokens, Self::GmPins];

    pub fn name(self) -> &'static str {
        match self {
            Self::BaseMap => "Base Map",
            Self::Props => "Props & Furniture",
            Self::Tokens => "Tokens & Footprints",
            Self::GmPins => "GM Callout Pins",
        }
    }

    pub fn short_name(self) -> &'static str {
        match self {
            Self::BaseMap => "BASE",
            Self::Props => "PROPS",
            Self::Tokens => "TOKENS",
            Self::GmPins => "PINS",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Layer {
    pub id: LayerId,
    pub visible: bool,
    pub locked: bool,
    pub opacity: f32,
}

impl Layer {
    pub fn new(id: LayerId) -> Self {
        Self {
            id,
            visible: true,
            locked: id == LayerId::BaseMap,
            opacity: 1.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FootprintKind {
    Standard25mm,
    Hero35mm,
    Large2x2,
    Huge3x3,
    Gargantuan4x4,
}

impl FootprintKind {
    pub const ALL: [Self; 5] = [
        Self::Standard25mm,
        Self::Hero35mm,
        Self::Large2x2,
        Self::Huge3x3,
        Self::Gargantuan4x4,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Standard25mm => "1x1 Standard (25 mm / 1 in)",
            Self::Hero35mm => "1x1 Large Hero (35 mm / 1.4 in ring)",
            Self::Large2x2 => "2x2 Large Enemy (2 x 2 in)",
            Self::Huge3x3 => "3x3 Huge Boss (3 x 3 in)",
            Self::Gargantuan4x4 => "4x4 Gargantuan (4 x 4 in)",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            Self::Standard25mm => "25 mm",
            Self::Hero35mm => "35 mm",
            Self::Large2x2 => "2x2",
            Self::Huge3x3 => "3x3",
            Self::Gargantuan4x4 => "4x4",
        }
    }

    pub fn size_in(self) -> (f64, f64) {
        match self {
            Self::Standard25mm => (1.0, 1.0),
            Self::Hero35mm => (1.378, 1.378),
            Self::Large2x2 => (2.0, 2.0),
            Self::Huge3x3 => (3.0, 3.0),
            Self::Gargantuan4x4 => (4.0, 4.0),
        }
    }

    pub fn ring_diameter_in(self) -> f64 {
        match self {
            Self::Standard25mm => 25.0 / MM_PER_INCH,
            Self::Hero35mm => 35.0 / MM_PER_INCH,
            Self::Large2x2 => 2.0,
            Self::Huge3x3 => 3.0,
            Self::Gargantuan4x4 => 4.0,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ItemKind {
    Asset { source: AssetSource },
    Footprint { footprint: FootprintKind },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Item {
    pub id: u64,
    pub name: String,
    pub layer: LayerId,
    pub kind: ItemKind,
    /// Top-left of the unrotated box, in inches.
    pub x: f64,
    pub y: f64,
    pub width_in: f64,
    pub height_in: f64,
    pub rotation: f32,
    pub opacity: f32,
    pub locked: bool,
    pub flip_h: bool,
    pub flip_v: bool,
}

impl Item {
    pub fn center(&self) -> (f64, f64) {
        (self.x + self.width_in / 2.0, self.y + self.height_in / 2.0)
    }

    pub fn contains_point(&self, x: f64, y: f64) -> bool {
        let (cx, cy) = self.center();
        let angle = -self.rotation.to_radians() as f64;
        let dx = x - cx;
        let dy = y - cy;
        let lx = cx + dx * angle.cos() - dy * angle.sin();
        let ly = cy + dx * angle.sin() + dy * angle.cos();
        lx >= self.x
            && lx <= self.x + self.width_in
            && ly >= self.y
            && ly <= self.y + self.height_in
    }

    pub fn corners(&self) -> [(f64, f64); 4] {
        let (cx, cy) = self.center();
        let hw = self.width_in / 2.0;
        let hh = self.height_in / 2.0;
        let (sin, cos) = (self.rotation as f64).to_radians().sin_cos();
        [(-hw, -hh), (hw, -hh), (hw, hh), (-hw, hh)]
            .map(|(x, y)| (cx + x * cos - y * sin, cy + x * sin + y * cos))
    }

    pub fn ensure_sane(&mut self) {
        self.width_in = self.width_in.clamp(0.05, 500.0);
        self.height_in = self.height_in.clamp(0.05, 500.0);
        self.opacity = self.opacity.clamp(0.0, 1.0);
        self.rotation = self.rotation.rem_euclid(360.0);
        if !self.x.is_finite() {
            self.x = 0.0;
        }
        if !self.y.is_finite() {
            self.y = 0.0;
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Pin {
    pub id: u64,
    pub number: u32,
    pub x: f64,
    pub y: f64,
    pub title: String,
    pub notes: String,
    pub enemies: Vec<String>,
    pub visible: bool,
}

impl Pin {
    pub fn enemy_line(&self) -> String {
        self.enemies
            .iter()
            .filter(|tag| !tag.trim().is_empty())
            .map(|tag| tag.trim())
            .collect::<Vec<_>>()
            .join(", ")
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LegendPlacement {
    None,
    #[default]
    InsideBoard,
    SeparateSheet,
}

impl LegendPlacement {
    pub fn label(self) -> &'static str {
        match self {
            Self::None => "Off",
            Self::InsideBoard => "Inside board footer",
            Self::SeparateSheet => "Separate Letter sheet",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ExportSettings {
    pub dpi: f64,
    pub legend: LegendPlacement,
    pub scale_ruler: bool,
    pub print_pin_titles: bool,
}

impl Default for ExportSettings {
    fn default() -> Self {
        Self {
            dpi: DEFAULT_EXPORT_DPI,
            legend: LegendPlacement::InsideBoard,
            scale_ruler: true,
            print_pin_titles: false,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Document {
    pub schema_version: u32,
    pub title: String,
    pub board: Board,
    pub grid: GridSettings,
    pub base_map: Option<BaseMap>,
    pub asset_folders: Vec<String>,
    pub embed_assets: bool,
    pub layers: Vec<Layer>,
    pub items: Vec<Item>,
    pub pins: Vec<Pin>,
    pub next_pin: u32,
    pub export: ExportSettings,
}

impl Default for Document {
    fn default() -> Self {
        Self::new()
    }
}

impl Document {
    pub fn new() -> Self {
        Self {
            schema_version: PROJECT_SCHEMA_VERSION,
            title: "Untitled Map".to_owned(),
            board: Board::default(),
            grid: GridSettings::default(),
            base_map: None,
            asset_folders: Vec::new(),
            embed_assets: false,
            layers: LayerId::ALL.into_iter().map(Layer::new).collect(),
            items: Vec::new(),
            pins: Vec::new(),
            next_pin: 1,
            export: ExportSettings::default(),
        }
    }

    pub fn layer(&self, id: LayerId) -> &Layer {
        self.layers
            .iter()
            .find(|layer| layer.id == id)
            .unwrap_or_else(|| {
                // The model always contains all four layers, but defaults keep
                // malformed project files renderable instead of panicking.
                static BASE: Layer = Layer {
                    id: LayerId::BaseMap,
                    visible: true,
                    locked: false,
                    opacity: 1.0,
                };
                &BASE
            })
    }

    pub fn layer_mut(&mut self, id: LayerId) -> &mut Layer {
        if !self.layers.iter().any(|layer| layer.id == id) {
            self.layers.push(Layer::new(id));
        }
        self.layers
            .iter_mut()
            .find(|layer| layer.id == id)
            .expect("layer was just inserted")
    }

    pub fn normalize(&mut self) {
        self.board.width_in = self.board.width_in.clamp(1.0, 120.0);
        self.board.height_in = self.board.height_in.clamp(1.0, 120.0);
        self.grid.pixels_per_inch = self.grid.pixels_per_inch.clamp(1.0, 4000.0);
        self.grid.opacity = self.grid.opacity.clamp(0.0, 1.0);
        self.grid.thickness_px = self.grid.thickness_px.clamp(0.5, 6.0);
        self.grid.sheet_overlap_in = self.grid.sheet_overlap_in.clamp(0.0, 2.0);
        self.export.dpi = self.export.dpi.clamp(72.0, 600.0);
        for id in LayerId::ALL {
            if !self.layers.iter().any(|layer| layer.id == id) {
                self.layers.push(Layer::new(id));
            }
        }
        self.layers.retain(|layer| LayerId::ALL.contains(&layer.id));
        let mut seen = Vec::new();
        self.layers.retain(|layer| {
            if seen.contains(&layer.id) {
                false
            } else {
                seen.push(layer.id);
                true
            }
        });
        for item in &mut self.items {
            item.ensure_sane();
            if !LayerId::ALL.contains(&item.layer) {
                item.layer = LayerId::Props;
            }
        }
        for layer in &mut self.layers {
            layer.opacity = layer.opacity.clamp(0.0, 1.0);
        }
        if let Some(base) = &mut self.base_map {
            base.brightness = base.brightness.clamp(-100, 100);
            base.contrast = base.contrast.clamp(-100, 100);
            base.opacity = base.opacity.clamp(0.0, 1.0);
        }
        if self.next_pin < 1 {
            self.next_pin = 1;
        }
    }

    pub fn next_item_id(&self) -> u64 {
        self.items.iter().map(|item| item.id).max().unwrap_or(0) + 1
    }

    pub fn next_pin_id(&self) -> u64 {
        self.pins.iter().map(|pin| pin.id).max().unwrap_or(0) + 1
    }

    pub fn allocate_pin_number(&mut self) -> u32 {
        let number = self.next_pin.max(
            self.pins
                .iter()
                .map(|pin| pin.number)
                .max()
                .unwrap_or(0)
                .saturating_add(1),
        );
        self.next_pin = number.saturating_add(1);
        number
    }

    pub fn visible_pins(&self) -> impl Iterator<Item = &Pin> {
        self.pins.iter().filter(|pin| pin.visible)
    }
}

pub fn snap_value(value: f64, mode: SnapMode) -> f64 {
    match mode {
        SnapMode::Full => value.round(),
        SnapMode::Half => (value * 2.0).round() / 2.0,
        SnapMode::Free => value,
    }
}

pub fn sanitize_stem(stem: &str) -> String {
    let mut sanitized = String::with_capacity(stem.len());
    let mut last_dash = false;
    for character in stem.chars() {
        if character.is_alphanumeric() {
            for lowercase in character.to_lowercase() {
                sanitized.push(lowercase);
            }
            last_dash = false;
        } else if !last_dash {
            sanitized.push('-');
            last_dash = true;
        }
    }
    let trimmed = sanitized.trim_matches('-').to_owned();
    if trimmed.is_empty() {
        "battle-map".to_owned()
    } else {
        trimmed
    }
}

pub fn format_inches(value: f64) -> String {
    if (value.fract()).abs() < 0.005 {
        format!("{value:.0}\"")
    } else {
        format!("{value:.2}\"")
    }
}

pub fn format_deg(value: f32) -> String {
    format!("{:.1} deg", value.rem_euclid(360.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snap_full_rounds_to_squares() {
        assert_eq!(snap_value(1.24, SnapMode::Full), 1.0);
        assert_eq!(snap_value(1.76, SnapMode::Full), 2.0);
        assert_eq!(snap_value(-0.6, SnapMode::Full), -1.0);
    }

    #[test]
    fn snap_half_rounds_to_half_squares() {
        assert_eq!(snap_value(1.24, SnapMode::Half), 1.0);
        assert_eq!(snap_value(1.26, SnapMode::Half), 1.5);
        assert_eq!(snap_value(1.76, SnapMode::Half), 2.0);
    }

    #[test]
    fn snap_free_is_identity() {
        assert_eq!(snap_value(1.2345, SnapMode::Free), 1.2345);
    }

    #[test]
    fn board_pixels_match_physical_dimensions() {
        let board = Board {
            width_in: 22.0,
            height_in: 28.0,
            preset: BoardPreset::Poster22x28,
        };
        assert_eq!(board.pixel_dimensions(300.0), (6600, 8400));
    }

    #[test]
    fn footprint_sizes_are_physical() {
        assert!((FootprintKind::Standard25mm.ring_diameter_in() - 25.0 / MM_PER_INCH).abs() < 1e-9);
        assert!((FootprintKind::Hero35mm.ring_diameter_in() - 35.0 / MM_PER_INCH).abs() < 1e-9);
        assert_eq!(FootprintKind::Gargantuan4x4.ring_diameter_in(), 4.0);
    }

    #[test]
    fn sanitize_stem_is_stable() {
        assert_eq!(
            sanitize_stem("Room 1: Carnival Entrance!"),
            "room-1-carnival-entrance"
        );
        assert_eq!(sanitize_stem("///"), "battle-map");
    }
}
