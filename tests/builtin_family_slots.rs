//! A family type's built-in slot is read from the field Revit's export shows,
//! and the built-ins Revit writes in a group of their own have that group.

use rvt::builtin_parameters::parameter;
use rvt::ifc::revit_property_sets::property;
use rvt::research::graph_value::Fv;
use rvt::research::native_element_parameters::{ElementParameter, ParameterKind, ParameterLevel};
use rvt::research::native_metadata::FamilyParameterSlots;
use rvt::research::native_parameter_definitions::Registry;
use serde_json::{Value, json};

/// A slot with every field filled, as a built-in's are.
fn slot(parameter_id: i64, stored_instance_flag: bool) -> FamilyParameterSlots {
    let value = |v: Value| Fv::from_value(&v);
    FamilyParameterSlots {
        source_object: 1,
        parameter_id,
        stored_instance_flag,
        reporting: false,
        double_slot: value(json!(2.5)),
        integer_slot: value(json!(7)),
        string_slot: value(json!("text")),
        element_id_slot: 9,
        expression_pointer: value(json!(null)),
    }
}

#[test]
fn built_in_type_slots_are_read_from_their_field() {
    let registry = Registry::default();
    let reals = [
        -1_001_300, -1_001_301, -1_001_302, -1_001_304, -1_001_305, -1_001_306, -1_001_320,
        -1_005_193, -1_005_432, -1_005_433, -1_010_003, -1_010_505, -1_140_252, -1_150_107,
        -1_150_126, -1_150_130, -1_154_647,
    ];
    let texts = [
        -1_001_206, -1_002_500, -1_005_195, -1_005_198, -1_010_103, -1_010_105, -1_010_500,
        -1_010_501, -1_140_034,
    ];
    let expected = (reals.iter().map(|&id| (id, "Double", json!(2.5))))
        .chain(texts.iter().map(|&id| (id, "String", json!("text"))));
    for (id, storage_type, value) in expected {
        let read = registry.resolve_slot(&slot(id, false));
        let read = read.unwrap_or_else(|| panic!("{id}: not read"));
        assert_eq!(read.storage_type, storage_type, "{id}");
        assert_eq!(read.raw_value, Fv::from_value(&value), "{id}");
        // A slot flagged as an instance parameter holds the family default.
        assert!(registry.resolve_slot(&slot(id, true)).is_none(), "{id}");
    }
    // A built-in whose slot field is not known stays unread, and so do Offset
    // Width and Offset Height, whose slots are not what Revit writes.
    for id in [-1_001_203, -1_114_211, -1_114_212] {
        assert!(registry.resolve_slot(&slot(id, false)).is_none(), "{id}");
    }
    for (id, name) in [(-1_114_211, "OffsetWidth"), (-1_114_212, "OffsetHeight")] {
        assert_eq!(parameter(id).expect("catalog id").name, name);
    }
}

/// A family's Default Elevation of 2.5 ft is exported as Revit writes it.
#[test]
fn default_elevation_is_exported_as_a_length() {
    let id = -1_154_647;
    let read = Registry::default().resolve_slot(&slot(id, false));
    let read = read.expect("read from its slot");
    let entry = parameter(id).expect("catalog id");
    let written = property(&ElementParameter {
        name: Some(entry.name.into()),
        parameter_id: id,
        builtin: Some(entry.enum_name),
        kind: ParameterKind::BuiltIn,
        storage_type: read.storage_type,
        spec_type_id: (!entry.spec_type_id.is_empty()).then(|| entry.spec_type_id.into()),
        group_type_id: None,
        group: Some(entry.group.into()),
        value: read.raw_value,
        si_value: None,
        si_unit: None,
        target_name: None,
        target_family: None,
        display_value: None,
        level: ParameterLevel::Type,
        source_element_id: 1,
        source_class: "FamilySymbol".into(),
    });
    let written = written.expect("a property");
    assert_eq!(written.name, "Default Elevation");
    assert_eq!(written.value.to_step(), "IFCLENGTHMEASURE(0.762000)");
}

#[test]
fn five_built_ins_have_the_group_revit_writes_them_in() {
    let length = "autodesk.spec.aec:length-2.0.0";
    for (id, group, spec) in [
        (-1_001_306, "Constraints", length),
        (-1_001_320, "Constraints", length),
        (-1_002_001, "Identity Data", ""),
        (-1_005_193, "Dimensions", length),
        // The API reports a number; Revit's export writes a length.
        (-1_154_647, "Constraints", length),
    ] {
        let p = parameter(id).expect("catalog id");
        assert_eq!((p.group, p.spec_type_id), (group, spec), "{id}");
    }
}
