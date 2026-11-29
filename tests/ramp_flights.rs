//! A Revit 2024 ramp that Revit's export writes as a container is an `IfcRamp`
//! with no body whose first part is an `IfcRampFlight` carrying the body, with
//! the GlobalId Revit's exporter derives from the ramp's, the ramp's name with
//! `:1` and `NOTDEFINED`; its railings stay its other parts. A ramp whose
//! record has a run missing a side boundary stays a plain `IfcRamp` with its
//! body. The flight is written by the shared conversion, so it reaches IFC
//! (STEP), IFCX and glTF alike, and the element table lists it once, as its
//! ramp.
//!
//! BIM4LCA / Nordic LCA models (Revit 2024; VTT, Granlund, Gravicon,
//! Insinööritoimisto Kallinen; CC BY-SA 4.0,
//! <https://cris.vtt.fi/en/publications/bim-files-to-download/>): the
//! concrete housing's one ramp is a container with two railings, and of the
//! timber office's five ramps one is a container and four are plain, as in
//! Revit's own IFC4 exports of both files.
//!
//! Runs against `RVT_NORDIC_LCA_DIR`, a folder holding the `.rvt` files.
//! Skips when absent.

use rvt::RevitFile;
use rvt::ifc::entities::IfcEntity;
use rvt::ifc::{ExportNote, ExportOptions, IfcModel, run_export};
use std::collections::BTreeSet;
use std::path::PathBuf;

/// The hash key of a ramp's first flight, as Revit's exporter makes it.
const FLIGHT_KEY: &str = "Sub-element:Flight:0Run:0";

fn model(name: &str) -> Option<(IfcModel, Vec<ExportNote>)> {
    let Some(dir) = std::env::var_os("RVT_NORDIC_LCA_DIR").map(PathBuf::from) else {
        eprintln!("skipping: RVT_NORDIC_LCA_DIR is not set");
        return None;
    };
    let rvt = dir.join(name);
    if !rvt.exists() {
        eprintln!("skipping: {name} absent");
        return None;
    }
    let mut rf = RevitFile::open(&rvt).expect("open");
    let run = run_export(&mut rf, &ExportOptions::default()).expect("export");
    Some((run.model, run.notes))
}

fn class(model: &IfcModel, index: usize) -> Option<&str> {
    match model.entities.get(index) {
        Some(IfcEntity::BuildingElement { ifc_type, .. }) => Some(ifc_type),
        _ => None,
    }
}

fn has_body(model: &IfcModel, index: usize) -> bool {
    matches!(
        model.entities.get(index),
        Some(IfcEntity::BuildingElement { extrusion, solid_shape, representation_map_index, .. })
            if extrusion.is_some() || solid_shape.is_some() || representation_map_index.is_some()
    )
}

fn parts_of(model: &IfcModel, whole: usize) -> Vec<usize> {
    model
        .entities
        .iter()
        .find_map(|entity| match entity {
            IfcEntity::Aggregate { whole: w, parts } if *w == whole => Some(parts.clone()),
            _ => None,
        })
        .unwrap_or_default()
}

/// Checks every flight against its ramp and returns (ramps, flights, railings
/// under a container).
fn check(name: &str, model: &IfcModel, notes: &[ExportNote]) -> (usize, usize, usize) {
    let ramps: Vec<usize> = (0..model.entities.len())
        .filter(|&i| class(model, i) == Some("IFCRAMP"))
        .collect();
    let mut flights = 0;
    let mut railings = 0;
    let mut containers = BTreeSet::new();
    for &ramp in &ramps {
        let parts = parts_of(model, ramp);
        let Some(&first) = parts
            .first()
            .filter(|&&p| class(model, p) == Some("IFCRAMPFLIGHT"))
        else {
            assert!(
                has_body(model, ramp),
                "{name}: plain ramp {ramp} lost its body"
            );
            continue;
        };
        flights += 1;
        containers.insert(ramp);
        assert!(
            !has_body(model, ramp),
            "{name}: container ramp {ramp} kept a body"
        );
        assert!(
            has_body(model, first),
            "{name}: flight of ramp {ramp} has no body"
        );
        let ramp_gid = &model.global_ids.elements[&ramp];
        assert_eq!(
            model.global_ids.elements.get(&first),
            Some(&rvt::research::revit_global_ids::hashed_global_id(
                &format!("{ramp_gid}{FLIGHT_KEY}")
            )),
            "{name}: flight GlobalId of ramp {ramp}"
        );
        let (
            Some(IfcEntity::BuildingElement {
                name: ramp_name,
                type_guid: ramp_id,
                ..
            }),
            Some(IfcEntity::BuildingElement {
                name: flight_name,
                type_guid: flight_id,
                predefined_type,
                storey_index,
                ..
            }),
        ) = (model.entities.get(ramp), model.entities.get(first))
        else {
            unreachable!()
        };
        assert_eq!(
            flight_name,
            &format!("{ramp_name}:1"),
            "{name}: flight name"
        );
        assert_eq!(flight_id, ramp_id, "{name}: flight Tag");
        assert_eq!(
            predefined_type.as_deref(),
            Some("NOTDEFINED"),
            "{name}: flight type"
        );
        assert_eq!(
            *storey_index, None,
            "{name}: a flight reaches its storey through its ramp"
        );
        railings += parts[1..]
            .iter()
            .filter(|&&p| class(model, p) == Some("IFCRAILING"))
            .count();
    }
    assert!(
        notes.iter().any(|note| matches!(
            note,
            ExportNote::RampFlights { written, left_out: 0, .. } if *written == flights
        )) || flights == 0,
        "{name}: no RampFlights note for {flights} flights: {notes:?}"
    );
    // The flight reaches the IFC4 file and the IFCX file.
    let step = rvt::ifc::write_step(model);
    assert_eq!(
        step.matches("=IFCRAMPFLIGHT(").count(),
        flights,
        "{name}: STEP flights"
    );
    let ifcx = rvt::ifc::ifcx_writer::write_ifcx(model).expect("ifcx");
    assert!(
        flights == 0 || ifcx.contains("IfcRampFlight"),
        "{name}: IFCX has no IfcRampFlight"
    );
    // ... and glTF: each flight is drawn; a container ramp keeps its node, as
    // every element does for the tree, with nothing to draw.
    let (gltf, _) = rvt::ifc::gltf::build_gltf(model);
    let drawn = |class: &str| {
        gltf.nodes
            .iter()
            .filter(|node| node.mesh.is_some() || !node.children.is_empty())
            .filter_map(|node| node.extras.as_ref())
            .filter(|extras| extras.ifc_type == class)
            .map(|extras| extras.entity_index)
            .collect::<BTreeSet<_>>()
    };
    assert_eq!(
        drawn("IFCRAMPFLIGHT").len(),
        flights,
        "{name}: glTF flights"
    );
    assert!(
        drawn("IFCRAMP").is_disjoint(&containers),
        "{name}: a container ramp drawn in glTF"
    );
    // The element table lists each ramp once.
    let rows = rvt::ifc::element_table::element_rows(model, &[]);
    let ramp_ids: Vec<u32> = rows
        .iter()
        .filter(|row| row.ifc_class.eq_ignore_ascii_case("IfcRamp"))
        .filter_map(|row| row.element_id)
        .collect();
    assert_eq!(ramp_ids.len(), ramps.len(), "{name}: ramp rows");
    assert_eq!(
        ramp_ids.iter().collect::<BTreeSet<_>>().len(),
        ramp_ids.len(),
        "{name}: a ramp listed twice"
    );
    assert!(
        rows.iter()
            .all(|row| !row.ifc_class.eq_ignore_ascii_case("IfcRampFlight")),
        "{name}: a flight listed beside its ramp"
    );
    (ramps.len(), flights, railings)
}

#[test]
fn nordic_housing_concrete_ramp_is_a_container_with_its_flight_and_railings() {
    const NAME: &str = "ARK_NordicLCA_Housing_Concrete_BuildingPermit.rvt";
    let Some((model, notes)) = model(NAME) else {
        return;
    };
    assert_eq!(check(NAME, &model, &notes), (1, 1, 2));
}

#[test]
fn nordic_office_timber_has_one_container_ramp_and_four_plain() {
    const NAME: &str = "ARK_NordicLCA_Office_Timber_As-Built.rvt";
    let Some((model, notes)) = model(NAME) else {
        return;
    };
    assert_eq!(check(NAME, &model, &notes), (5, 1, 0));
}
