//! The `IfcRampFlight` a container ramp's body moves to carries what Revit's
//! export gives it of its own: the `Reference` sets of its entity holding the
//! ramp type's name, `Qto_RampFlightBaseQuantities.Width` from the ramp's
//! width, and the material the ramp's type names, `<Unnamed>` where the type
//! sets none, as its own material. The bodiless ramp keeps none of them.
//!
//! BIM4LCA / Nordic LCA models (Revit 2024; VTT, Granlund, Gravicon,
//! Insinööritoimisto Kallinen; CC BY-SA 4.0,
//! <https://cris.vtt.fi/en/publications/bim-files-to-download/>), with the
//! values Revit's own IFC4 exports of them write: the concrete housing's one
//! flight, 1,500 mm wide in `M21.30 Paikallavalubetonit`, and the concrete
//! office terrain model's five, 1,000 mm wide, whose types set no material.
//!
//! The widths also survive the graph form. Runs against `RVT_NORDIC_LCA_DIR`,
//! a folder holding the `.rvt` files. Skips when absent.

use rvt::RevitFile;
use rvt::ifc::entities::{IfcEntity, PropertyValue};
use rvt::ifc::{ExportOptions, GraphOptions, IfcModel, IfcxGraph, run_export};
use std::path::PathBuf;

/// Feet per millimetre, for the widths Revit writes in millimetres.
const FEET_PER_MM: f64 = 1.0 / 304.8;

fn model(name: &str) -> Option<IfcModel> {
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
    Some(
        run_export(&mut rf, &ExportOptions::default())
            .expect("export")
            .model,
    )
}

fn is(model: &IfcModel, index: usize, class: &str) -> bool {
    matches!(
        model.entities.get(index),
        Some(IfcEntity::BuildingElement { ifc_type, .. }) if ifc_type == class
    )
}

/// (ramp, flight) of every container ramp.
fn flights(model: &IfcModel) -> Vec<(usize, usize)> {
    model
        .entities
        .iter()
        .filter_map(|entity| match entity {
            IfcEntity::Aggregate { whole, parts } if is(model, *whole, "IFCRAMP") => parts
                .first()
                .filter(|&&part| is(model, part, "IFCRAMPFLIGHT"))
                .map(|&part| (*whole, part)),
            _ => None,
        })
        .collect()
}

/// The value of `property` in the set `set` on `element`.
fn property<'a>(
    model: &'a IfcModel,
    element: usize,
    set: &str,
    property: &str,
) -> Option<&'a PropertyValue> {
    model.entities.iter().find_map(|entity| match entity {
        IfcEntity::ElementPropertySet { element: e, set: s } if *e == element && s.name == set => s
            .properties
            .iter()
            .find(|p| p.name == property)
            .map(|p| &p.value),
        _ => None,
    })
}

fn text(value: Option<&PropertyValue>) -> Option<&str> {
    match value? {
        PropertyValue::Identifier(t) | PropertyValue::Label(t) | PropertyValue::Text(t) => Some(t),
        _ => None,
    }
}

/// The name of the material `element` holds as its own, not through a set.
fn own_material(model: &IfcModel, element: usize) -> Option<&str> {
    match model.entities.get(element)? {
        IfcEntity::BuildingElement {
            material_index: Some(m),
            ..
        } => model.materials.get(*m).map(|m| m.name.as_str()),
        _ => None,
    }
}

fn in_a_set(model: &IfcModel, element: usize) -> bool {
    model
        .material_constituent_sets
        .iter()
        .any(|set| set.elements.contains(&element))
}

/// Checks every flight's sets and material and returns how many there are.
fn check(name: &str, model: &IfcModel, width_mm: f64, material: &str) -> usize {
    let found = flights(model);
    for &(ramp, flight) in &found {
        let type_name = text(property(model, ramp, "Pset_RampCommon", "Reference"))
            .unwrap_or_else(|| panic!("{name}: ramp {ramp} has no Reference"));
        for set in [
            "Pset_RampFlightCommon",
            "Pset_EnvironmentalImpactIndicators",
        ] {
            assert_eq!(
                text(property(model, flight, set, "Reference")),
                Some(type_name),
                "{name}: flight {flight} {set}.Reference"
            );
        }
        match property(model, flight, "Qto_RampFlightBaseQuantities", "Width") {
            Some(PropertyValue::PositiveLengthFeet(width)) => assert!(
                (width - width_mm * FEET_PER_MM).abs() < 1e-9,
                "{name}: flight {flight} width {width} ft"
            ),
            other => panic!("{name}: flight {flight} width {other:?}"),
        }
        assert!(
            property(model, ramp, "Qto_RampFlightBaseQuantities", "Width").is_none(),
            "{name}: ramp {ramp} carries the flight's width"
        );
        assert_eq!(
            own_material(model, flight),
            Some(material),
            "{name}: flight {flight} material"
        );
        assert!(
            !in_a_set(model, flight) && !in_a_set(model, ramp),
            "{name}: ramp {ramp} or its flight left in a constituent set"
        );
        assert_eq!(
            own_material(model, ramp),
            None,
            "{name}: container ramp {ramp} has a material"
        );
    }
    // The widths survive the graph form, and the sets reach the IFC4 file and
    // the IFCX file.
    let back = IfcxGraph::from_model(model, GraphOptions::default()).to_model();
    assert_eq!(
        back.ramp_flight_widths, model.ramp_flight_widths,
        "{name}: graph"
    );
    assert_eq!(
        model.ramp_flight_widths.len(),
        found.len(),
        "{name}: a width per container ramp"
    );
    if !found.is_empty() {
        let step = rvt::ifc::write_step(model);
        assert!(step.contains("'Pset_RampFlightCommon'"), "{name}: STEP");
        assert!(
            step.contains("'Qto_RampFlightBaseQuantities'"),
            "{name}: STEP"
        );
        let ifcx = rvt::ifc::ifcx_writer::write_ifcx(model).expect("ifcx");
        assert!(ifcx.contains("Pset_RampFlightCommon"), "{name}: IFCX");
    }
    found.len()
}

#[test]
fn nordic_housing_flight_carries_reference_width_and_type_material() {
    const NAME: &str = "ARK_NordicLCA_Housing_Concrete_BuildingPermit.rvt";
    let Some(model) = model(NAME) else {
        return;
    };
    assert_eq!(check(NAME, &model, 1500.0, "M21.30 Paikallavalubetonit"), 1);
}

#[test]
fn nordic_office_terrain_flights_take_unnamed_where_the_type_sets_no_material() {
    const NAME: &str = "ARK_NordicLCA_Office_Terrain_Concrete_BuildingPermit.rvt";
    let Some(model) = model(NAME) else {
        return;
    };
    assert_eq!(check(NAME, &model, 1000.0, "<Unnamed>"), 5);
}
