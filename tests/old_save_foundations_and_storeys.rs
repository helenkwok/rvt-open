//! Structural Foundations classes and storey `Reference`s on Revit 2015 to
//! 2023 saves, held to the same Autodesk samples' 2024 saves.
//!
//! A 2015 to 2023 element record names no class, so a wall foundation's
//! (`ContFooting`) comes from its native record and it is written as an
//! `IfcFooting` `STRIP_FOOTING`, as on 2024. A family instance of the category
//! stays an `IfcFooting` with no predefined type on those saves, as Revit
//! 2015's own export writes one, while on 2024 it is an `IfcSlab` `BASESLAB`.
//! A wall foundation is named `Wall Foundation:<type>:<id>` and typed from its
//! native record, as on 2024.
//! A 2023 save's storeys take their Level type's name as
//! `Pset_BuildingStoreyCommon` `Reference`, as the 2024 save's do.
//!
//! Runs against `RVT_AUTODESK_SAMPLES_DIR` (one folder per year). Skips what is
//! absent.

use rvt::RevitFile;
use rvt::ifc::{RvtDocExporter, write_step};
use std::collections::BTreeMap;
use std::path::PathBuf;

fn sample(release: u32, name: &str) -> Option<PathBuf> {
    let root = PathBuf::from(std::env::var_os("RVT_AUTODESK_SAMPLES_DIR")?);
    let path = root.join(release.to_string()).join(format!("{name}.rvt"));
    if path.exists() {
        Some(path)
    } else {
        eprintln!("skipping: {} absent", path.display());
        None
    }
}

fn step(path: &PathBuf) -> String {
    let mut rf = RevitFile::open(path).expect("open");
    let result = RvtDocExporter
        .export_with_diagnostics(&mut rf)
        .expect("export");
    write_step(&result.model)
}

/// `#id -> (entity, args)` for every line of a STEP file.
fn entities(step: &str) -> BTreeMap<u64, (String, String)> {
    let mut out = BTreeMap::new();
    for line in step.lines() {
        let Some((id, body)) = line.strip_prefix('#').and_then(|rest| rest.split_once('=')) else {
            continue;
        };
        let Some((entity, args)) = body.split_once('(') else {
            continue;
        };
        let args = args.trim_end().trim_end_matches(';');
        let args = args.strip_suffix(')').unwrap_or(args);
        if let Ok(id) = id.trim().parse() {
            out.insert(id, (entity.trim().to_string(), args.to_string()));
        }
    }
    out
}

/// Split a STEP argument list on top-level commas.
fn split_args(args: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = String::new();
    let (mut quoted, mut depth) = (false, 0usize);
    for c in args.chars() {
        match c {
            '\'' => quoted = !quoted,
            '(' if !quoted => depth += 1,
            ')' if !quoted => depth = depth.saturating_sub(1),
            ',' if !quoted && depth == 0 => {
                out.push(std::mem::take(&mut current));
                continue;
            }
            _ => {}
        }
        current.push(c);
    }
    out.push(current);
    out
}

fn references(list: &str) -> Vec<u64> {
    split_args(list.trim().trim_start_matches('(').trim_end_matches(')'))
        .iter()
        .filter_map(|r| r.trim().strip_prefix('#')?.parse().ok())
        .collect()
}

/// (wall foundations, other footings, base slabs): `IfcFooting`s with
/// `STRIP_FOOTING`, other `IfcFooting`s, and `IfcSlab`s with `BASESLAB`.
fn foundations(step: &str) -> (usize, usize, usize) {
    let (mut strip, mut other, mut base) = (0, 0, 0);
    for (entity, args) in entities(step).values() {
        match entity.as_str() {
            "IFCFOOTING" if args.contains(".STRIP_FOOTING.") => strip += 1,
            "IFCFOOTING" => other += 1,
            "IFCSLAB" if args.contains(".BASESLAB.") => base += 1,
            _ => {}
        }
    }
    (strip, other, base)
}

/// Storey name -> its `Pset_BuildingStoreyCommon` `Reference`, as written.
fn storey_references(step: &str) -> BTreeMap<String, String> {
    let ents = entities(step);
    let mut out = BTreeMap::new();
    for (entity, args) in ents.values() {
        if entity != "IFCRELDEFINESBYPROPERTIES" {
            continue;
        }
        let a = split_args(args);
        let (Some(objects), Some(set)) = (a.get(4), a.get(5).and_then(|s| references(s).pop()))
        else {
            continue;
        };
        let Some((_, set_args)) = ents.get(&set).filter(|(e, _)| e == "IFCPROPERTYSET") else {
            continue;
        };
        let s = split_args(set_args);
        if s.get(2).map(String::as_str) != Some("'Pset_BuildingStoreyCommon'") {
            continue;
        }
        let value = s
            .get(4)
            .into_iter()
            .flat_map(|p| references(p))
            .find_map(|p| {
                let (e, pa) = ents.get(&p)?;
                let pa = split_args(pa);
                (e == "IFCPROPERTYSINGLEVALUE" && pa.first()? == "'Reference'")
                    .then(|| pa.get(2).cloned())?
            });
        let Some(value) = value else { continue };
        for object in references(objects) {
            if let Some((_, oa)) = ents.get(&object).filter(|(e, _)| e == "IFCBUILDINGSTOREY") {
                if let Some(name) = split_args(oa).get(2) {
                    out.insert(name.clone(), value.clone());
                }
            }
        }
    }
    out
}

/// `rst_basic`'s 2016 to 2023 saves: 4 wall foundations (`ContFooting`) and 32
/// family instances of the category, as their native records split them.
const RST_BASIC_OLD: (usize, usize) = (4, 32);

#[test]
fn rst_basic_wall_foundations_are_strip_footings_on_2016_to_2023_and_its_instances_stay_footings() {
    if let Some(later) = sample(2024, "rst_basic_sample_project") {
        let (strip, other, base) = foundations(&step(&later));
        assert!(
            strip > 0 && base > 0,
            "rst_basic 2024: ({strip}, {other}, {base})"
        );
        assert_eq!(
            other, 0,
            "rst_basic 2024: a footing that is no wall foundation"
        );
    }
    for release in 2016..=2023 {
        let Some(path) = sample(release, "rst_basic_sample_project") else {
            continue;
        };
        let (strip, other, _) = foundations(&step(&path));
        assert_eq!(
            (strip, other),
            RST_BASIC_OLD,
            "rst_basic {release}: (STRIP_FOOTING footings, other footings)"
        );
    }
}

/// `Wall Foundation:<type>` (the name less its element id) and `ObjectType` of
/// every `IfcFooting` `STRIP_FOOTING`, sorted.
fn wall_foundation_names(step: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = entities(step)
        .values()
        .filter(|(entity, args)| entity == "IFCFOOTING" && args.contains(".STRIP_FOOTING."))
        .map(|(_, args)| {
            let a = split_args(args);
            let name = a.get(2).cloned().unwrap_or_default();
            let name = name
                .trim_matches('\'')
                .rsplit_once(':')
                .map_or(name.clone(), |(head, _)| head.to_string());
            (name, a.get(4).cloned().unwrap_or_default())
        })
        .collect();
    out.sort();
    out
}

#[test]
fn rst_basic_wall_foundations_on_2016_to_2023_take_their_2024_saves_names() {
    let Some(later) = sample(2024, "rst_basic_sample_project") else {
        return;
    };
    let want = wall_foundation_names(&step(&later));
    assert!(
        want.iter()
            .all(|(name, kind)| name.starts_with("Wall Foundation:") && kind != "$"),
        "rst_basic 2024: {want:?}"
    );
    for release in 2016..=2023 {
        let Some(path) = sample(release, "rst_basic_sample_project") else {
            continue;
        };
        let got = wall_foundation_names(&step(&path));
        assert_eq!(got.len(), RST_BASIC_OLD.0, "rst_basic {release}: {got:?}");
        assert!(
            got.iter()
                .all(|(name, kind)| name.starts_with("Wall Foundation:") && kind != "$"),
            "rst_basic {release}: {got:?}"
        );
    }
}

#[test]
fn a_2023_saves_storeys_take_their_2024_saves_reference() {
    let mut checked = 0;
    for name in ["rac_basic_sample_project", "rst_advanced_sample_project"] {
        let (Some(old), Some(later)) = (sample(2023, name), sample(2024, name)) else {
            continue;
        };
        let (got, want) = (
            storey_references(&step(&old)),
            storey_references(&step(&later)),
        );
        assert!(!want.is_empty(), "{name} 2024: no storey Reference");
        assert_eq!(got, want, "{name}: 2023 storey References against 2024's");
        checked += 1;
    }
    if checked == 0 {
        eprintln!("skipping: no 2023 and 2024 pair");
    }
}
