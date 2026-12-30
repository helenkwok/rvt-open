//! A wall a curtain-wall mullion names is a curtain wall, exported
//! as a bodiless `IfcCurtainWall` that aggregates its panels and mullions.
//!
//! On `RE1-Architecture.rvt` (Revit 2025, MIT) Revit's export writes wall
//! 445961 as `IFCCURTAINWALL` with no representation and aggregates its 2
//! panels, 10 mullions and its panel door. Corpus-gated through
//! `RVT_PROJECT_CORPUS_DIR`.
//!
//! The `NetSurfaceArea` of the mullions along the gables of Autodesk's
//! `rac_advanced` sample counts both end faces, as saved by each release from
//! 2024 to 2027 (`RVT_AUTODESK_SAMPLES_DIR`, `<release>/<name>.rvt`).

use rvt::RevitFile;
use rvt::convert::{ConvertOptions, export};
use rvt::ifc::{RvtDocExporter, write_step};
use std::collections::BTreeMap;
use std::path::PathBuf;

/// Top-level STEP arguments, keeping quoted strings and aggregates whole.
fn split_args(args: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = String::new();
    let mut depth = 0i32;
    let mut quoted = false;
    for ch in args.chars() {
        match ch {
            '\'' => quoted = !quoted,
            '(' if !quoted => depth += 1,
            ')' if !quoted => depth -= 1,
            ',' if !quoted && depth == 0 => {
                out.push(std::mem::take(&mut current));
                continue;
            }
            _ => {}
        }
        current.push(ch);
    }
    out.push(current);
    out
}

#[test]
fn re1_curtain_wall_aggregates_its_panels_and_mullions() {
    let Some(dir) = std::env::var_os("RVT_PROJECT_CORPUS_DIR").map(PathBuf::from) else {
        eprintln!("skipping: RVT_PROJECT_CORPUS_DIR is not set");
        return;
    };
    let path = dir.join("RE1-Architecture.rvt");
    if !path.exists() {
        eprintln!("skipping: no RE1-Architecture.rvt");
        return;
    }
    let mut rf = RevitFile::open(&path).expect("open");
    let result = RvtDocExporter
        .export_with_diagnostics(&mut rf)
        .expect("export");
    let step = write_step(&result.model);

    // #id -> (entity, arguments)
    let mut entities: BTreeMap<u64, (String, Vec<String>)> = BTreeMap::new();
    for line in step.lines() {
        let Some((id, body)) = line.split_once('=') else {
            continue;
        };
        let Some(id) = id.trim().strip_prefix('#').and_then(|id| id.parse().ok()) else {
            continue;
        };
        let Some((entity, args)) = body.split_once('(') else {
            continue;
        };
        let args = args.trim_end().trim_end_matches(';');
        let args = args.strip_suffix(')').unwrap_or(args);
        entities.insert(id, (entity.trim().to_string(), split_args(args)));
    }
    let tag = |args: &[String]| args.get(7).map(|t| t.trim_matches('\'').to_string());

    let curtain_walls: Vec<(u64, &Vec<String>)> = entities
        .iter()
        .filter(|(_, (entity, _))| entity == "IFCCURTAINWALL")
        .map(|(id, (_, args))| (*id, args))
        .collect();
    assert_eq!(curtain_walls.len(), 1);
    let (whole, args) = curtain_walls[0];
    assert_eq!(tag(args).as_deref(), Some("445961"));
    // Representation is `$`: the parts carry the geometry, as in Revit's export.
    assert_eq!(args[6], "$");
    assert_eq!(args[8], ".NOTDEFINED.");
    assert!(
        entities
            .values()
            .filter(|(entity, _)| entity == "IFCWALL")
            .all(|(_, args)| tag(args).as_deref() != Some("445961"))
    );

    let mut parts: BTreeMap<String, usize> = BTreeMap::new();
    for (entity, args) in entities.values() {
        if entity != "IFCRELAGGREGATES" || args[4] != format!("#{whole}") {
            continue;
        }
        for part in args[5].trim_matches(|c| c == '(' || c == ')').split(',') {
            let id: u64 = part.trim_start_matches('#').parse().expect("part id");
            *parts.entry(entities[&id].0.clone()).or_default() += 1;
        }
    }
    assert_eq!(
        parts,
        BTreeMap::from([
            ("IFCDOOR".to_string(), 1),
            ("IFCMEMBER".to_string(), 10),
            ("IFCPLATE".to_string(), 2)
        ])
    );
}

/// The ten mullions of `rac_advanced` that slope along a gable and go on in a
/// straight line at one end or both, each with the area in m² of the whole
/// surface of its solid in Revit's own export of the 2024 save.
const SLOPED_MULLIONS: [(&str, f64); 10] = [
    ("183395", 0.181211),
    ("183396", 0.579104),
    ("183397", 0.181211),
    ("184091", 0.837501),
    ("184092", 0.474442),
    ("184093", 0.378949),
    ("184094", 0.742008),
    ("197389", 0.579104),
    ("197756", 0.464269),
    ("197784", 0.464269),
];

/// Level and upright mullions of the same project that go on in a straight
/// line, each with its area without the end faces that meet there: the whole
/// surface of its solid in Revit's export is one end face (0.0075 m²) more, or
/// two (147853, 147861).
const STRAIGHT_MULLIONS: [(&str, f64); 6] = [
    ("147852", 0.8711),
    ("147853", 0.0964),
    ("147854", 0.4615),
    ("147855", 0.8711),
    ("147859", 0.8711),
    ("147861", 0.0964),
];

/// `Tag` -> `Qto_MemberBaseQuantities.NetSurfaceArea` of every member.
fn member_areas(step: &str) -> BTreeMap<String, f64> {
    use crate::is_external::{entities, list, split_args};
    let ents = entities(step);
    let mut out = BTreeMap::new();
    for (entity, args) in ents.values() {
        if entity != "IFCRELDEFINESBYPROPERTIES" {
            continue;
        }
        let f = split_args(args);
        let Some((_, set)) = list(&f[5]).first().and_then(|id| ents.get(id)) else {
            continue;
        };
        let set = split_args(set);
        if set.get(2).map(|name| name.trim()) != Some("'Qto_MemberBaseQuantities'") {
            continue;
        }
        let area = list(&set[5]).iter().find_map(|id| {
            let (entity, args) = ents.get(id)?;
            let q = split_args(args);
            (entity == "IFCQUANTITYAREA" && q[0].trim() == "'NetSurfaceArea'")
                .then(|| q[3].trim().parse::<f64>().expect("area"))
        });
        for object in list(&f[4]) {
            if let Some(area) = area {
                let tag = split_args(&ents[&object].1)[7]
                    .trim()
                    .trim_matches('\'')
                    .to_string();
                out.insert(tag, area);
            }
        }
    }
    out
}

/// Where a curtain mullion goes on in a straight line, Revit leaves the two end
/// faces that meet there out of its `NetSurfaceArea`, but not where it slopes.
fn sloped_mullions_count_their_end_faces(k: usize, n: usize) {
    let Some(dir) = std::env::var_os("RVT_AUTODESK_SAMPLES_DIR").map(PathBuf::from) else {
        eprintln!("skipping: RVT_AUTODESK_SAMPLES_DIR is not set");
        return;
    };
    for year in crate::shard(2024..=2027, k, n) {
        let path = dir.join(format!("{year}/rac_advanced_sample_project.rvt"));
        if !path.exists() {
            eprintln!("skipping: {} absent", path.display());
            continue;
        }
        let mut rf = RevitFile::open(&path).expect("open");
        // The mullions' saved meshes: the box of one with a mitred end is longer.
        let exported = export(&mut rf, &ConvertOptions::rvt_ifc_defaults()).expect("export");
        let areas = member_areas(&write_step(&exported.model));
        let wrong: Vec<_> = SLOPED_MULLIONS
            .iter()
            .chain(&STRAIGHT_MULLIONS)
            .map(|(tag, revit)| (*tag, *revit, areas.get(*tag).copied()))
            .filter(|(_, revit, ours)| ours.is_none_or(|ours| (ours - revit).abs() > 2e-6))
            .collect();
        assert!(
            wrong.is_empty(),
            "{year}: (mullion, Revit's m², ours): {wrong:?}"
        );
    }
}

split!(sloped_mullions_count_their_end_faces, sloped_mullions_count_their_end_faces, s0 0, s1 1, s2 2, s3 3);
