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
//! saves of Autodesk's basic samples. Skips what is absent.

use crate::is_external::{entities, list, split_args};
use rvt::RevitFile;
use rvt::ifc::{RvtDocExporter, write_step};
use std::collections::BTreeMap;
use std::path::PathBuf;

/// `(entity, IsExternal)` -> how many objects of the entity a property set
/// gives that `IsExternal`; `$` where an object has none.
fn is_external(step: &str, wanted: &str) -> BTreeMap<String, usize> {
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
    for (id, (entity, _)) in &ents {
        if entity == wanted {
            let value = values.get(id).cloned().unwrap_or_else(|| "$".into());
            *out.entry(value).or_insert(0) += 1;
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

fn counts(pairs: &[(&str, usize)]) -> BTreeMap<String, usize> {
    pairs.iter().map(|(v, n)| (v.to_string(), *n)).collect()
}

const YES: &str = "IFCBOOLEAN(.T.)";
const NO: &str = "IFCBOOLEAN(.F.)";

#[test]
fn rac_basic_windows_are_external_where_their_host_is() {
    let Some(step) = export("rac_basic_sample_project") else {
        return;
    };
    assert_eq!(is_external(&step, "IFCWINDOW"), counts(&[(YES, 17)]));
}

#[test]
fn rac_advanced_windows_and_hosted_proxies_are_external() {
    let Some(step) = export("rac_advanced_sample_project") else {
        return;
    };
    assert_eq!(is_external(&step, "IFCWINDOW"), counts(&[(YES, 24)]));
    assert_eq!(
        is_external(&step, "IFCBUILDINGELEMENTPROXY"),
        counts(&[(YES, 40), (NO, 40)])
    );
}

#[test]
fn rme_basic_proxies_on_external_hosts_are_external() {
    let Some(step) = export("rme_basic_sample_project") else {
        return;
    };
    assert_eq!(
        is_external(&step, "IFCBUILDINGELEMENTPROXY"),
        counts(&[(YES, 107), (NO, 541)])
    );
}
