//! A window, and a building element proxy placed on an external element, are
//! external where their host is.
//!
//! Revit's IFC exporter asks a family instance's host where no `IsExternal`
//! parameter of the instance or its type says, and the host's host after it
//! (`CategoryUtil.IsElementExternal`, CLEANROOM.md source 5). A window type has
//! no Function, so its wall or roof decides. A building element proxy placed on
//! the face of an external element is external too.
//!
//! Runs against `RVT_AUTODESK_SAMPLES_DIR` (one folder per year), on the 2024
//! saves of three of Autodesk's samples. The ElementIds listed are those that
//! Revit 2024's own export of the same files (exporter 24.3.50) has as external.
//! Skips what is absent.

use crate::is_external::{entities, list, split_args};
use rvt::RevitFile;
use rvt::ifc::{RvtDocExporter, write_step};
use std::collections::BTreeMap;
use std::path::PathBuf;

/// The ElementId (`Tag`) of every object of the entity `wanted` -> the
/// `IsExternal` a property set gives it; `$` where it has none.
fn is_external(step: &str, wanted: &str) -> BTreeMap<u64, String> {
    let ents = entities(step);
    let reference = |f: &str| f.trim().strip_prefix('#')?.parse::<u64>().ok();
    let mut values: BTreeMap<u64, String> = BTreeMap::new();
    for (entity, args) in ents.values() {
        if entity != "IFCRELDEFINESBYPROPERTIES" {
            continue;
        }
        let f = split_args(args);
        let Some((set, set_args)) = f.get(5).and_then(|s| ents.get(&reference(s)?)) else {
            continue;
        };
        if set != "IFCPROPERTYSET" {
            continue;
        }
        let sf = split_args(set_args);
        let value = list(sf.get(4).map(String::as_str).unwrap_or(""))
            .iter()
            .filter_map(|p| ents.get(p))
            .find_map(|(_, a)| {
                let pf = split_args(a);
                (pf.first()?.trim() == "'IsExternal'").then(|| pf.get(2).cloned())?
            });
        if let Some(value) = value {
            for object in list(f.get(4).map(String::as_str).unwrap_or("")) {
                values.insert(object, value.trim().to_string());
            }
        }
    }
    let mut out = BTreeMap::new();
    for (id, (entity, args)) in &ents {
        if entity == wanted {
            let tag = split_args(args)[7].trim().trim_matches('\'').parse();
            let value = values.get(id).cloned().unwrap_or_else(|| "$".into());
            let twice = out.insert(tag.expect("an ElementId as Tag"), value);
            assert_eq!(twice, None, "one {wanted} per ElementId");
        }
    }
    out
}

/// The IFC export of the 2024 save of `name`, or `None` where it is absent.
fn export(name: &str) -> Option<String> {
    let Some(root) = std::env::var_os("RVT_AUTODESK_SAMPLES_DIR").map(PathBuf::from) else {
        eprintln!("skipping: RVT_AUTODESK_SAMPLES_DIR is not set");
        return None;
    };
    let path = root.join("2024").join(format!("{name}.rvt"));
    if !path.exists() {
        eprintln!("skipping: {} absent", path.display());
        return None;
    }
    let mut rf = RevitFile::open(&path).expect("open");
    let result = RvtDocExporter
        .export_with_diagnostics(&mut rf)
        .expect("export");
    Some(write_step(&result.model))
}

/// Asserts that of the `total` objects of `entity`, those in `external` and no
/// others are external, and that every other one says it is not.
fn assert_external(step: &str, entity: &str, external: &[u64], total: usize) {
    let found = is_external(step, entity);
    let expected: BTreeMap<u64, String> = found
        .keys()
        .chain(external)
        .map(|&id| {
            let value = if external.contains(&id) { YES } else { NO };
            (id, value.to_string())
        })
        .collect();
    assert_eq!(found, expected, "{entity}");
    assert_eq!(found.len(), total, "{entity}");
}

const YES: &str = "IFCBOOLEAN(.T.)";
const NO: &str = "IFCBOOLEAN(.F.)";

const RAC_BASIC_WINDOWS: [u64; 17] = [
    457479, 457534, 457542, 485432, 488881, 489062, 498006, 554383, 706288, 735853, 736152, 736223,
    736330, 744522, 744523, 744524, 744525,
];
const RAC_ADVANCED_WINDOWS: [u64; 24] = [
    145607, 145683, 145733, 145801, 145843, 145891, 198996, 199047, 199097, 199141, 199187, 199217,
    199255, 199291, 199317, 199360, 199402, 199436, 199468, 199510, 199558, 199584, 199614, 199640,
];
const RAC_ADVANCED_PROXIES: [u64; 40] = [
    200513, 200610, 200652, 200654, 200656, 200658, 200660, 200662, 200664, 200666, 200668, 200670,
    200672, 200674, 200676, 200678, 200680, 200682, 200684, 200686, 200721, 200743, 200755, 200757,
    200781, 200830, 200840, 200842, 200844, 200846, 200848, 200850, 200852, 200854, 200856, 200858,
    200882, 200906, 200922, 200924,
];
const RME_BASIC_PROXIES: [u64; 107] = [
    456777, 456778, 457007, 457008, 460229, 460231, 460372, 460374, 575085, 575428, 576034, 577533,
    577535, 577536, 577537, 577538, 577539, 577540, 577541, 577542, 577543, 577544, 577545, 577546,
    577547, 577548, 577549, 577574, 577576, 577577, 577578, 577579, 577580, 577581, 577582, 577583,
    577584, 577585, 577586, 577587, 577588, 577589, 577590, 577591, 577592, 577593, 577594, 577599,
    577604, 577605, 577606, 577607, 577634, 577635, 577636, 577637, 577638, 577639, 577640, 577641,
    577642, 577643, 577644, 577645, 577646, 577647, 577648, 577649, 577650, 577651, 577652, 577653,
    577654, 577655, 577672, 577674, 577675, 577676, 577677, 577678, 577679, 577680, 577681, 577682,
    577683, 577684, 577689, 577691, 577692, 577693, 577694, 577695, 591320, 622023, 622026, 622028,
    625731, 625733, 625734, 625735, 626004, 626006, 626007, 626008, 742670, 745912, 746575,
];

#[test]
fn rac_basic_windows_are_external_where_their_host_is() {
    let Some(step) = export("rac_basic_sample_project") else {
        return;
    };
    assert_external(&step, "IFCWINDOW", &RAC_BASIC_WINDOWS, 17);
}

#[test]
fn rac_advanced_windows_and_hosted_proxies_are_external() {
    let Some(step) = export("rac_advanced_sample_project") else {
        return;
    };
    assert_external(&step, "IFCWINDOW", &RAC_ADVANCED_WINDOWS, 24);
    let proxy = "IFCBUILDINGELEMENTPROXY";
    assert_external(&step, proxy, &RAC_ADVANCED_PROXIES, 80);
}

#[test]
fn rme_basic_proxies_on_external_hosts_are_external() {
    let Some(step) = export("rme_basic_sample_project") else {
        return;
    };
    let proxy = "IFCBUILDINGELEMENTPROXY";
    assert_external(&step, proxy, &RME_BASIC_PROXIES, 648);
}
