//! A revolved face whose trim loop steps along the surface's pole is read: where a revolved
//! profile touches its axis, every `u` there is one point, and the loop runs along the pole
//! from one edge's end to the next edge's start. The hanging fireplace of Autodesk's public
//! basic sample project (`fire place hang`, ElementId 701300) holds such faces, and was its
//! record's box on every save; it is now drawn from its saved mesh, whose extent matches
//! Revit 2023's own IFC4 export of the 2023 save (1,565.9 by 1,527.4 by 6,420 mm) within
//! 5 mm.
//!
//! The faucet of Autodesk's public Snowdon Towers architectural sample (ElementId 1135956)
//! is drawn so too, within 5 mm of Revit's own export of that file in each extent.
//!
//! A plane beside a curved face keeps its own saved corner where the curved face's edge
//! ends on the plane but a little off that corner, along the curve the two meet on: the
//! plane's ring then meets its other edges there. On the same Snowdon sample the roof
//! 964559 and the bleacher seating 2059997 close most of their gaps (209 open edges to 51,
//! and 72 to 8), with the same points and no edge shared by more than two triangles.
//!
//! Runs against `RVT_AUTODESK_SAMPLES_DIR` (`<year>/rac_basic_sample_project.rvt`, from the
//! download host, see `research/autodesk-sample-projects.tsv`) and
//! `RVT_REVIT2024_SAMPLES_DIR` (`Snowdon Towers Sample Architectural.rvt`); a file that is
//! absent is skipped.

use crate::ramp_flight_volume::{body_volumes, parse};
use rvt::RevitFile;
use rvt::convert::{ConvertOptions, export};
use rvt::ifc::write_step;
use std::collections::BTreeMap;
use std::path::PathBuf;

/// Revit 2023's export of the fireplace, its extent in metres.
const REVIT_EXTENT: [f64; 3] = [1.5659, 1.5274, 6.42];

/// Revit's export of the Snowdon faucet, its extent in metres (1.0953 by 1.3635 by 3.2026 ft).
const REVIT_FAUCET_EXTENT: [f64; 3] = [0.33385, 0.41559, 0.97615];

/// Each extent of `points` within `tolerance` metres of `revit`.
fn assert_extent(what: &str, points: &[[f64; 3]], revit: [f64; 3], tolerance: f64) {
    for (k, revit) in revit.iter().enumerate() {
        let lo = points.iter().map(|p| p[k]).fold(f64::INFINITY, f64::min);
        let hi = points
            .iter()
            .map(|p| p[k])
            .fold(f64::NEG_INFINITY, f64::max);
        assert!(
            (hi - lo - revit).abs() < tolerance,
            "{what}: extent {k} is {} m, Revit's {revit} m",
            hi - lo
        );
    }
}

/// A mesh's edges used by one triangle only, and those used by more than two, its points
/// taken as one where they agree to a micrometre.
fn edge_use(points: &[[f64; 3]], triangles: &[[usize; 3]]) -> (usize, usize) {
    let key = |i: usize| points[i].map(|c| (c * 1e6).round() as i64);
    let mut uses: BTreeMap<([i64; 3], [i64; 3]), usize> = BTreeMap::new();
    for t in triangles {
        for k in 0..3 {
            let (a, b) = (key(t[k]), key(t[(k + 1) % 3]));
            *uses
                .entry(if a <= b { (a, b) } else { (b, a) })
                .or_default() += 1;
        }
    }
    (
        uses.values().filter(|n| **n == 1).count(),
        uses.values().filter(|n| **n > 2).count(),
    )
}

#[test]
fn rac_basic_hanging_fireplace_is_drawn_from_its_saved_mesh_on_every_save() {
    let Some(dir) = std::env::var_os("RVT_AUTODESK_SAMPLES_DIR").map(PathBuf::from) else {
        eprintln!("skipping: RVT_AUTODESK_SAMPLES_DIR is not set");
        return;
    };
    let mut read = 0;
    for year in 2015..=2027 {
        let path = dir.join(format!("{year}/rac_basic_sample_project.rvt"));
        if !path.exists() {
            eprintln!("skipping: {} absent", path.display());
            continue;
        }
        let mut rf = RevitFile::open(&path).expect("open");
        // Every body offered its saved mesh, as `rvt-ifc` does.
        let options = ConvertOptions {
            saved_meshes: true,
            ..ConvertOptions::default()
        };
        let result = export(&mut rf, &options).expect("export");
        let bodies = body_volumes(
            &parse(&write_step(&result.model)),
            &["IFCBUILDINGELEMENTPROXY"],
            &["701300"],
            1.0,
        );
        let body = bodies
            .get("701300")
            .unwrap_or_else(|| panic!("{year}: the fireplace"));
        let (points, triangles) = body
            .mesh
            .as_ref()
            .unwrap_or_else(|| panic!("{year}: the fireplace as a mesh"));
        assert!(
            triangles.len() > 10_000,
            "{year}: {} triangles",
            triangles.len()
        );
        assert_extent(&year.to_string(), points, REVIT_EXTENT, 0.005);
        read += 1;
    }
    eprintln!("{read} saves read");
}

#[test]
fn snowdon_faucet_is_drawn_and_roof_and_bleachers_keep_the_planes_corners() {
    const NAME: &str = "Snowdon Towers Sample Architectural.rvt";
    let Some(dir) = std::env::var_os("RVT_REVIT2024_SAMPLES_DIR").map(PathBuf::from) else {
        eprintln!("skipping: RVT_REVIT2024_SAMPLES_DIR is not set");
        return;
    };
    let path = dir.join(NAME);
    if !path.exists() {
        eprintln!("skipping: {NAME} absent");
        return;
    }
    let mut rf = RevitFile::open(&path).expect("open");
    let options = ConvertOptions {
        saved_meshes: true,
        ..ConvertOptions::default()
    };
    let result = export(&mut rf, &options).expect("export");
    let step = parse(&write_step(&result.model));
    let faucet = body_volumes(&step, &["IFCFLOWTERMINAL"], &["1135956"], 1.0);
    let (points, triangles) = faucet["1135956"]
        .mesh
        .as_ref()
        .expect("the faucet as a mesh");
    assert!(
        triangles.len() > 1_000,
        "faucet: {} triangles",
        triangles.len()
    );
    assert_extent("faucet", points, REVIT_FAUCET_EXTENT, 0.005);
    // The open edges each kept before the plane kept its corners: 209 and 72.
    for (class, tag, most_open) in [
        ("IFCROOF", "964559", 51),
        ("IFCBUILDINGELEMENTPROXY", "2059997", 8),
    ] {
        let bodies = body_volumes(&step, &[class], &[tag], 1.0);
        let (points, triangles) = bodies[tag]
            .mesh
            .as_ref()
            .unwrap_or_else(|| panic!("{tag}: a mesh"));
        let (open, over) = edge_use(points, triangles);
        eprintln!("{tag}: {open} open edges");
        assert!(open <= most_open, "{tag}: {open} open edges");
        assert_eq!(over, 0, "{tag}: edges shared by more than two triangles");
    }
}
