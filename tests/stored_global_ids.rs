//! An element that stores its own GlobalId is written with it, as in Revit's
//! export, in IFC4 and in IFCX.
//!
//! Revit's exporter can write an element's GlobalId back into the element
//! (`IFC_GUID`) and reads it first on its next export (its `GUIDUtil`,
//! CLEANROOM.md source 5). Copies of an element keep the value, so the first
//! element that holds it, by ElementId, has it, and the others their own.
//!
//! Runs against `RVT_NORDIC_LCA_DIR`'s housing models (BIM4LCA, Revit 2024).
//! The GlobalIds below are those of Revit's own IFC4 export of each model.

use rvt::RevitFile;
use rvt::ifc::entities::IfcEntity;
use rvt::ifc::{RvtDocExporter, step_writer};
use std::collections::BTreeSet;
use std::path::PathBuf;

fn check(name: &str, revits: &[(u64, &str)]) {
    let Some(dir) = std::env::var_os("RVT_NORDIC_LCA_DIR").map(PathBuf::from) else {
        eprintln!("skipping: RVT_NORDIC_LCA_DIR is not set");
        return;
    };
    let path = dir.join(name);
    if !path.exists() {
        eprintln!("skipping: {} is absent", path.display());
        return;
    }
    let mut file = RevitFile::open(&path).expect("open");
    let derived =
        rvt::research::revit_global_ids::revit_global_ids(&mut file).expect("derived GlobalIds");
    let model = RvtDocExporter
        .export_with_diagnostics(&mut file)
        .expect("export")
        .model;

    // No GlobalId is given to two elements.
    let given: Vec<&String> = model.global_ids.elements.values().collect();
    assert_eq!(given.iter().collect::<BTreeSet<_>>().len(), given.len());

    // The elements whose GlobalId is not the one derived from their ElementId
    // are exactly those that store another, and each has Revit's. A Tag's first
    // entity is the element: its further pieces have GlobalIds of their own.
    let written = step_writer::element_global_ids(&model);
    let mut seen = BTreeSet::new();
    let mut stored: Vec<(u64, &str)> = model
        .entities
        .iter()
        .zip(&written)
        .filter_map(|(entity, global_id)| {
            let IfcEntity::BuildingElement {
                type_guid: Some(tag),
                ..
            } = entity
            else {
                return None;
            };
            let id: u32 = tag.parse().ok()?;
            let global_id = global_id.as_deref()?;
            (seen.insert(id) && derived.get(&id)? != global_id)
                .then_some((u64::from(id), global_id))
        })
        .collect();
    stored.sort_unstable();
    assert_eq!(stored, revits, "{name}");

    // The IFCX nodes of the file's elements go by the same GlobalIds.
    let elements = rvt::ifc::ifcx_revit_elements::read_for_model(&mut file, &model)
        .expect("the file's elements");
    for (id, global_id) in revits {
        let element = elements.iter().find(|e| e.id == *id).expect("the element");
        assert_eq!(element.global_id, *global_id, "{name}: {id}");
    }
}

#[test]
fn concrete_housing_elements_keep_the_global_ids_they_store() {
    check(
        "ARK_NordicLCA_Housing_Concrete_BuildingPermit.rvt",
        &[
            (1551460, "2OGkskIB9FPv3IA_6ArxIS"),
            (1567749, "0wlE5nwn14EwaHbElzoHjC"),
            (1567756, "3xP5PG9rHE7A$yQVZHBzKM"),
        ],
    );
}
