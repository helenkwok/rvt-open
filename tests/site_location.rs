//! A project's site, as `rvt-info --site` reports it and as the IFC export
//! writes it, against Revit's own IFC4 export.
//!
//! Real files: the Nordic LCA (BIM4LCA) office as built, whose site is turned
//! about +40.33° (VTT, Granlund, Gravicon, Insinööritoimisto Kallinen; CC
//! BY-SA 4.0, <https://cris.vtt.fi/en/publications/bim-files-to-download/>),
//! from `RVT_NORDIC_LCA_DIR`. Skips when absent. Expected values are those of
//! Revit's own IFC4 export of the model: `IfcSite` `RefLatitude` and
//! `RefLongitude`, and the `IfcSite` placement's x axis, written with the
//! site placed at its shared position.

use crate::json_schema_contracts::{load_schema, validate};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const OFFICE: &str = "ARK_NordicLCA_Office_Concrete_As-Built.rvt";
/// Revit's export of the office: `IfcSite` `RefLatitude` and `RefLongitude`.
const REVIT_LATITUDE: [i64; 4] = [60, 28, 29, 46936];
const REVIT_LONGITUDE: [i64; 4] = [25, 5, 41, 750335];
/// Revit's export of the office: the `IfcSite` placement's x axis.
const REVIT_SITE_X_AXIS: [f64; 2] = [0.7623286790906052, 0.6471900687093189];

fn office() -> Option<PathBuf> {
    let Some(dir) = std::env::var_os("RVT_NORDIC_LCA_DIR") else {
        eprintln!("skip: RVT_NORDIC_LCA_DIR not set");
        return None;
    };
    let path = PathBuf::from(dir).join(OFFICE);
    if !path.exists() {
        eprintln!("skip: {OFFICE} not in RVT_NORDIC_LCA_DIR");
        return None;
    }
    Some(path)
}

fn rvt_info(args: &[&std::ffi::OsStr]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_rvt-info"))
        .args(args)
        .output()
        .expect("run rvt-info")
}

fn info_json(path: &Path, extra: &[&str]) -> Value {
    let mut args = vec![path.as_os_str(), "--json".as_ref()];
    args.extend(extra.iter().map(std::ffi::OsStr::new));
    let out = rvt_info(&args);
    assert!(
        out.status.success(),
        "rvt-info {extra:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let json: Value = serde_json::from_slice(&out.stdout).expect("rvt-info JSON");
    let schema = load_schema("summary.schema.json");
    validate(&schema, &json)
        .unwrap_or_else(|e| panic!("rvt-info {extra:?} against summary.schema.json: {e}"));
    json
}

/// Millionths of a second of a compound angle whose parts carry its sign.
fn millionths(parts: [i64; 4]) -> i64 {
    ((parts[0] * 60 + parts[1]) * 60 + parts[2]) * 1_000_000 + parts[3]
}

/// The degrees fall in Revit's cut: at or past it, by less than one
/// millionth of a second, away from zero.
fn in_cut(degrees: f64, cut: [i64; 4]) -> bool {
    let at = degrees * 3_600_000_000.0 - millionths(cut) as f64;
    let at = if degrees < 0.0 { -at } else { at };
    (-1e-3..1.0 + 1e-3).contains(&at)
}

#[test]
fn site_location_reported_as_revit_exports_it() {
    let Some(path) = office() else { return };
    let site = &info_json(&path, &["--site"])["site"];
    assert_eq!(site["name"], "Internal");
    let latitude = site["latitude_degrees"].as_f64().expect("latitude");
    let longitude = site["longitude_degrees"].as_f64().expect("longitude");
    // The messages leave the values out: a site's position stays out of logs.
    assert!(
        in_cut(latitude, REVIT_LATITUDE),
        "latitude outside Revit's cut"
    );
    assert!(
        in_cut(longitude, REVIT_LONGITUDE),
        "longitude outside Revit's cut"
    );
    let origin: Vec<f64> = site["internal_origin_in_shared_feet"]
        .as_array()
        .expect("origin")
        .iter()
        .map(|v| v.as_f64().expect("number"))
        .collect();
    assert!(origin.iter().all(|v| v.abs() < 1e-6), "origin {origin:?}");
    let turn = site["internal_x_axis_turn_degrees"].as_f64().expect("turn");
    let revit = REVIT_SITE_X_AXIS[1]
        .atan2(REVIT_SITE_X_AXIS[0])
        .to_degrees();
    assert!(
        (turn - revit).abs() < 1e-6,
        "turn {turn} vs Revit's {revit}"
    );
    assert!(turn > 40.0, "the office's site is turned counter-clockwise");
}

#[test]
fn site_location_needs_the_flag_and_redacts_to_its_marker() {
    let Some(path) = office() else { return };
    assert!(info_json(&path, &[]).get("site").is_none());
    let redacted = info_json(&path, &["--site", "--redact"]);
    assert_eq!(redacted["site"], rvt::site::REDACTED);

    let text = rvt_info(&[path.as_os_str(), "--site".as_ref()]);
    assert!(text.status.success());
    let text = String::from_utf8_lossy(&text.stdout);
    assert!(text.contains("=== site ==="), "no site block");
    assert!(text.contains("turned 40.33"), "turn not printed");
    let text = rvt_info(&[path.as_os_str(), "--site".as_ref(), "--redact".as_ref()]);
    let text = String::from_utf8_lossy(&text.stdout);
    assert!(text.contains(rvt::site::REDACTED), "no marker");
    assert!(!text.contains("latitude:"), "a value was printed");

    // A folder inventory never reads a site, so the flag is refused, not
    // ignored.
    let folder = path.parent().expect("folder");
    let out = rvt_info(&[folder.as_os_str(), "--site".as_ref()]);
    assert!(!out.status.success());
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("--site reads one file's site"),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn site_location_written_to_the_ifc_as_revit_writes_it() {
    let Some(path) = office() else { return };
    let dir = std::env::temp_dir().join(format!("rvt-site-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temp dir");
    let ifc = dir.join("office.ifc");
    let out = Command::new(env!("CARGO_BIN_EXE_rvt-ifc"))
        .arg(&path)
        .arg("-o")
        .arg(&ifc)
        .output()
        .expect("run rvt-ifc");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let step = std::fs::read_to_string(&ifc).expect("read export");
    let _ = std::fs::remove_dir_all(&dir);
    let angle = |a: [i64; 4]| format!("({},{},{},{})", a[0], a[1], a[2], a[3]);
    let written = format!(
        ".ELEMENT.,{},{},",
        angle(REVIT_LATITUDE),
        angle(REVIT_LONGITUDE)
    );
    let site = step
        .lines()
        .find(|l| l.contains("=IFCSITE("))
        .expect("IfcSite");
    assert!(
        site.contains(&written),
        "IfcSite angles differ from Revit's"
    );
}
