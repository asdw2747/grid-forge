use grid_forge::grid::{calibration_distance_px, calibration_ppi, sheet_layout};
use grid_forge::model::{snap_value, SnapMode};

#[test]
fn two_point_calibration_computes_pixels_per_inch() {
    let ppi = calibration_ppi(120.0, 240.0, 520.0, 240.0, 10.0).expect("valid calibration");
    assert!((ppi - 40.0).abs() < 1e-9);
    assert!((calibration_distance_px(120.0, 240.0, 520.0, 240.0) - 400.0).abs() < 1e-9);
}

#[test]
fn vertical_and_diagonal_calibration_are_supported() {
    let vertical = calibration_ppi(10.0, 10.0, 10.0, 310.0, 6.0).unwrap();
    assert!((vertical - 50.0).abs() < 1e-9);
    let diagonal = calibration_ppi(0.0, 0.0, 300.0, 400.0, 5.0).unwrap();
    assert!((diagonal - 100.0).abs() < 1e-9);
}

#[test]
fn calibration_rejects_invalid_inputs() {
    assert!(calibration_ppi(0.0, 0.0, 100.0, 0.0, 0.0).is_none());
    assert!(calibration_ppi(0.0, 0.0, 0.0, 0.0, 10.0).is_none());
    assert!(calibration_ppi(f64::INFINITY, 0.0, 100.0, 0.0, 10.0).is_none());
}

#[test]
fn snap_modes_round_as_expected() {
    assert_eq!(snap_value(2.24, SnapMode::Full), 2.0);
    assert_eq!(snap_value(2.76, SnapMode::Full), 3.0);
    assert_eq!(snap_value(2.24, SnapMode::Half), 2.0);
    assert_eq!(snap_value(2.26, SnapMode::Half), 2.5);
    assert_eq!(snap_value(2.267, SnapMode::Free), 2.267);
}

#[test]
fn letter_sheet_layout_covers_nineteen_inch_board() {
    let sheets = sheet_layout(19.0, 19.0, 8.5, 11.0, 0.25);
    assert!(sheets.len() >= 6);
    assert!(sheets.iter().any(|sheet| sheet.label == "A1"));
    for sheet in &sheets {
        assert!(sheet.x >= 0.0);
        assert!(sheet.y >= 0.0);
        assert!(sheet.width > 0.0);
        assert!(sheet.height > 0.0);
    }
}
