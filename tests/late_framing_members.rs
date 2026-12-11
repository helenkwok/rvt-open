//! A framing element written as `IfcBeam` by the walk and turned into
//! `IfcMember` `BRACE` afterwards by its type's layout takes what the walk gives
//! a framing member: the member's common and base quantity sets in place of the
//! beam's, no `Pset_ReinforcementBarPitchOfBeam` (emptied, so not written), a
//! place among the framing members the saved-mesh pass reads, and its type's
//! common set on its `IfcMemberType`. An element it did not move keeps its
//! beam sets.
use rvt::ifc::entities::{IfcEntity, Property, PropertySet, PropertyValue};
use rvt::ifc::export_content::{REVIT_OTHER_SET, reconcile_late_framing_members};
use std::collections::{BTreeMap, BTreeSet};

fn set(name: &str, property: &str) -> PropertySet {
    PropertySet {
        name: name.into(),
        properties: vec![Property {
            name: property.into(),
            value: PropertyValue::Boolean(true),
        }],
    }
}

fn brace(tag: &str) -> IfcEntity {
    IfcEntity::BuildingElement {
        ifc_type: "IFCMEMBER".into(),
        name: "brace".into(),
        type_guid: Some(tag.into()),
        predefined_type: Some("BRACE".into()),
        storey_index: None,
        material_index: None,
        property_set: None,
        location_feet: None,
        rotation_radians: None,
        extrusion: None,
        host_element_index: None,
        material_layer_set_index: None,
        material_profile_set_index: None,
        solid_shape: None,
        representation_map_index: None,
    }
}

/// A brace the layout pass turns into a member after the walk takes a
/// member's sets, joins the framing members, and its type's common set moves
/// to its `IfcMemberType`; an element it did not move keeps its beam sets.
#[test]
fn a_late_member_takes_a_members_sets() {
    let mut entities = vec![
        brace("7"),
        IfcEntity::ElementPropertySet {
            element: 0,
            set: set("Pset_BeamCommon", "LoadBearing"),
        },
        IfcEntity::ElementPropertySet {
            element: 0,
            set: set("Qto_BeamBaseQuantities", "Length"),
        },
        IfcEntity::ElementPropertySet {
            element: 0,
            set: set("Pset_ReinforcementBarPitchOfBeam", "Reference"),
        },
        IfcEntity::ElementPropertySet {
            element: 0,
            set: set(REVIT_OTHER_SET, "Category"),
        },
        brace("8"),
        IfcEntity::ElementPropertySet {
            element: 5,
            set: set("Pset_BeamCommon", "LoadBearing"),
        },
    ];
    let moved = BTreeSet::from([0]);
    let element_type_ids = BTreeMap::from([(7, 70)]);
    let mut framing_members = BTreeSet::new();
    let mut type_entity_sets = BTreeMap::from([(
        70,
        BTreeMap::from([(
            "IFCBEAMTYPE".to_string(),
            vec![set("Pset_BeamCommon", "LoadBearing")],
        )]),
    )]);
    reconcile_late_framing_members(
        &mut entities,
        &moved,
        &element_type_ids,
        &mut framing_members,
        &mut type_entity_sets,
    );
    let sets: Vec<(usize, &str, usize)> = entities
        .iter()
        .filter_map(|entity| match entity {
            IfcEntity::ElementPropertySet { element, set } => {
                Some((*element, set.name.as_str(), set.properties.len()))
            }
            _ => None,
        })
        .collect();
    assert_eq!(
        sets,
        vec![
            (0, "Pset_MemberCommon", 1),
            (0, "Qto_MemberBaseQuantities", 1),
            (0, "Pset_ReinforcementBarPitchOfBeam", 0),
            (0, REVIT_OTHER_SET, 1),
            (5, "Pset_BeamCommon", 1),
        ]
    );
    assert_eq!(framing_members, BTreeSet::from([7]));
    let member_type = &type_entity_sets[&70]["IFCMEMBERTYPE"];
    assert_eq!(member_type.len(), 1);
    assert_eq!(member_type[0].name, "Pset_MemberCommon");
}
