//! What an element is exported as before Revit 2023, where a user's own parameters set it.
//!
//! The first test reads two files that Revit 2020 saved, with Revit's own IFC export beside each,
//! from `RVT_FURNITURE_2020_DIR` (`furniture-2020-instance` and `furniture-2020-type`, `.rvt` and
//! `.ifc`), and skips when it is not set. `IfcExportAs` and `IfcExportType` are on the elements in
//! one and on their types in the other. The other tests need no file.

use rvt::RevitFile;
use rvt::ifc::entities::IfcEntity;
use rvt::ifc::export_content::{ExportContentPolicy, append_typed_production_elements};
use rvt::ifc::{ExportQualityMode, Exporter, RvtDocExporter, write_step};
use rvt::research::graph_value::Fv;
use rvt::research::native_element_parameters::{ElementParameter, ParameterKind, ParameterLevel};
use rvt::research::partition_schema_mvp::{
    FURNITURE_RELEASE_FIELD, IFC_EXPORT_AS_FIELD, IFC_PREDEFINED_TYPE_FIELD, named_export_values,
};
use rvt::walker::{DecodedElement, InstanceField};
use std::collections::BTreeMap;
use std::path::PathBuf;

/// The class and the `PredefinedType` of each piece of furniture, each proxy and each of their
/// types in a STEP file, by `Tag`.
fn classes(step: &str) -> BTreeMap<String, String> {
    const CLASSES: [&str; 4] = [
        "IFCFURNITURE",
        "IFCFURNITURETYPE",
        "IFCBUILDINGELEMENTPROXY",
        "IFCBUILDINGELEMENTPROXYTYPE",
    ];
    let of_line = |line: &str| {
        let entity = line.split_once('=')?.1.trim().strip_suffix(");")?;
        let (class, values) = entity.split_once('(')?;
        let mut quoted = values.split('\'');
        let tag = quoted.find(|text| {
            !text.is_empty() && text.bytes().all(|character| character.is_ascii_digit())
        })?;
        let predefined = values.rsplit(',').next()?;
        let wanted = CLASSES.contains(&class);
        wanted.then(|| (tag.to_string(), format!("{class} {predefined}")))
    };
    step.lines().filter_map(of_line).collect()
}

#[test]
fn furniture_is_what_its_own_or_its_types_parameters_say() {
    let Some(folder) = std::env::var_os("RVT_FURNITURE_2020_DIR").map(PathBuf::from) else {
        eprintln!("skipping: RVT_FURNITURE_2020_DIR is not set");
        return;
    };
    let mut different = Vec::new();
    for name in ["furniture-2020-instance", "furniture-2020-type"] {
        let revit = std::fs::read_to_string(folder.join(name).with_extension("ifc")).unwrap();
        let mut file = RevitFile::open(folder.join(name).with_extension("rvt")).unwrap();
        let ours = classes(&write_step(&RvtDocExporter.export(&mut file).unwrap()));
        let expected = classes(&revit);
        assert_eq!(expected.len(), 12, "{name}: six elements and their types");
        assert_eq!(ours.len(), 12, "{name}: {ours:?}");
        for (tag, class) in &expected {
            if ours.get(tag) != Some(class) {
                different.push(format!(
                    "{name} {tag}: Revit {class}, ours {:?}",
                    ours.get(tag)
                ));
            }
        }
    }
    assert!(
        different.is_empty(),
        "{} differ:\n{}",
        different.len(),
        different.join("\n")
    );
}

fn parameter(name: &str, value: &str, level: ParameterLevel) -> ElementParameter {
    ElementParameter {
        name: Some(name.to_string()),
        parameter_id: 1,
        builtin: None,
        kind: ParameterKind::Shared,
        storage_type: "String".to_string(),
        spec_type_id: None,
        group_type_id: None,
        group: None,
        value: Fv::Str(value.into()),
        si_value: None,
        si_unit: None,
        target_name: None,
        target_family: None,
        display_value: None,
        level,
        source_element_id: 1,
        source_class: String::new(),
    }
}

/// What parameters of these names, values and levels set.
fn set(parameters: &[(&str, &str, ParameterLevel)]) -> (Option<String>, Option<String>) {
    let parameters: Vec<_> = parameters
        .iter()
        .map(|&(name, value, level)| parameter(name, value, level))
        .collect();
    named_export_values(&parameters)
}

fn values(class: Option<&str>, predefined: Option<&str>) -> (Option<String>, Option<String>) {
    (class.map(str::to_string), predefined.map(str::to_string))
}

#[test]
fn the_elements_parameter_counts_before_its_types() {
    use ParameterLevel::{Instance, Type};
    assert_eq!(
        set(&[
            ("IfcExportAs", "IfcFurniture", Type),
            ("IfcExportAs", "IfcBuildingElementProxy", Instance),
            ("IfcExportType", "BED", Type),
            ("IfcExportType", "CHAIR", Instance),
        ]),
        values(Some("IfcBuildingElementProxy"), Some("CHAIR"))
    );
    assert_eq!(
        set(&[
            ("IfcExportAs", "", Instance),
            ("IfcExportAs", "IfcFurnitureType", Type),
            ("IfcExportType", "BED", Type),
        ]),
        values(Some("IfcFurniture"), Some("BED"))
    );
}

#[test]
fn the_class_and_the_type_parameters_combine() {
    use ParameterLevel::{Instance, Type};
    // A type alone sets no class.
    assert_eq!(
        set(&[("IfcExportType", "CHAIR", Instance)]),
        values(None, Some("CHAIR"))
    );
    // After a dot in the class, and below an explicit type, even the type object's.
    assert_eq!(
        set(&[("IfcExportAs", "IfcFurniture.SHELF", Instance)]),
        values(Some("IfcFurniture"), Some("SHELF"))
    );
    assert_eq!(
        set(&[
            ("IfcExportAs", "IfcFurniture.SHELF", Instance),
            ("IfcExportType", "DESK", Type),
        ]),
        values(Some("IfcFurniture"), Some("DESK"))
    );
    // Case, spaces, the `[Type]` ending and the parameter's old name.
    assert_eq!(
        set(&[
            ("IFC Export As [Type]", "IfcFurniture", Type),
            ("ifc type", "SOFA", Type),
        ]),
        values(Some("IfcFurniture"), Some("SOFA"))
    );
    assert_eq!(set(&[("Comments", "CHAIR", Instance)]), values(None, None));
    // A blank value is none, and a class that is not ASCII is kept as it is.
    assert_eq!(
        set(&[
            ("IfcExportAs", "  ", Instance),
            ("IfcExportType", " ", Instance),
            ("IfcExportAs", "IfcFurniture", Type),
            ("IfcExportType", "BED", Type),
        ]),
        values(Some("IfcFurniture"), Some("BED"))
    );
    assert_eq!(
        set(&[("IfcExportAs", "Ifc\u{c9}abc", Instance)]),
        values(Some("Ifc\u{c9}abc"), None)
    );
}

/// The entity and predefined type written for an element of `class` that a file of `release`
/// holds, with the export parameters' `export_as` and `predefined`.
fn written(
    class: &str,
    release: i64,
    export_as: Option<&str>,
    predefined: Option<&str>,
) -> (String, Option<String>) {
    let mut fields = vec![(
        FURNITURE_RELEASE_FIELD.to_string(),
        InstanceField::Integer {
            value: release,
            signed: false,
            size: 4,
        },
    )];
    for (field, value) in [
        (IFC_EXPORT_AS_FIELD, export_as),
        (IFC_PREDEFINED_TYPE_FIELD, predefined),
    ] {
        if let Some(value) = value {
            let value = InstanceField::String(value.to_string());
            fields.push((field.to_string(), value));
        }
    }
    let element = DecodedElement {
        id: Some(1),
        class: class.to_string(),
        fields,
        byte_range: 0..0,
        provenance: Default::default(),
    };
    let mut entities = Vec::new();
    let mut storeys = Vec::new();
    append_typed_production_elements(
        std::iter::once(element),
        &mut entities,
        &mut storeys,
        ExportContentPolicy::for_quality_mode(ExportQualityMode::Scaffold),
    );
    entities
        .into_iter()
        .find_map(|entity| match entity {
            IfcEntity::BuildingElement {
                ifc_type,
                predefined_type,
                ..
            } => Some((ifc_type, predefined_type)),
            _ => None,
        })
        .expect("the element is written")
}

#[test]
fn furniture_railings_and_roofs_of_2015_to_2022_default_to_notdefined() {
    for (class, entity) in [
        ("Furniture", "IFCFURNITURE"),
        ("Railing", "IFCRAILING"),
        ("Roof", "IFCROOF"),
    ] {
        let notdefined = (entity.to_string(), Some("NOTDEFINED".to_string()));
        for release in 2015..=2022 {
            assert_eq!(written(class, release, None, None), notdefined, "{release}");
        }
        for release in [2023, 2027] {
            assert_eq!(
                written(class, release, None, None),
                (entity.to_string(), None),
                "{release}"
            );
        }
    }
    assert_eq!(
        written("Furniture", 2020, None, Some("CHAIR")),
        ("IFCFURNITURE".to_string(), Some("CHAIR".to_string()))
    );
}

#[test]
fn furniture_set_to_a_proxy_is_one_with_no_predefined_type() {
    assert_eq!(
        written("Furniture", 2020, Some("IfcBuildingElementProxy"), None),
        ("IFCBUILDINGELEMENTPROXY".to_string(), None)
    );
}
