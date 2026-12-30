//! An element that stores its own GlobalId is written with it, as in Revit's
//! export, in IFC4 and in IFCX.
//!
//! Revit's exporter can write an element's GlobalId back into the element
//! (`IFC_GUID`) and reads it first on its next export (its `GUIDUtil`,
//! CLEANROOM.md source 5). Copies of an element keep the value, so the first
//! element that holds it, by ElementId, has it, and the others their own.
//!
//! One test runs against `RVT_NORDIC_LCA_DIR`'s models (BIM4LCA, Revit
//! 2024). The GlobalIds below are those of Revit's own IFC4 export of each
//! model. The others hold what is written to one GlobalId per element where an
//! element stores one that something else in the model has, which none of those
//! models does.

use rvt::RevitFile;
use rvt::ifc::entities::{Extrusion, IfcEntity, Property, PropertySet, PropertyValue};
use rvt::ifc::graph::{GraphOptions, IfcxGraph};
use rvt::ifc::{
    IfcModel, RevitGlobalIds, RvtDocExporter, give_element_global_ids, step_writer, write_ifcx,
    write_ifcx_graph,
};
use rvt::research::revit_global_ids as ids;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

/// The nodes of an IFCX file.
fn nodes(ifcx: &str) -> Vec<serde_json::Value> {
    let file: serde_json::Value = serde_json::from_str(ifcx).expect("IFCX is JSON");
    file["data"].as_array().expect("nodes").clone()
}

/// The path of the IFCX node of `global_id`: the GlobalId as a UUID.
fn node_path(global_id: &str) -> String {
    let hex: String = ids::expand_ifc_guid(global_id)
        .expect("a GlobalId")
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    let parts = [
        &hex[..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..],
    ];
    parts.join("-")
}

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

    // Each has one node in IFCX, by the same GlobalId, both in the model's own
    // file and with the file's other elements added. A roof's slabs carry its
    // Tag too, each on a node of its own.
    let elements = rvt::ifc::ifcx_revit_elements::read_for_model(&mut file, &model)
        .expect("the file's elements");
    let mut graph = IfcxGraph::from_model(&model, GraphOptions::default());
    graph.add_revit_elements(&elements, true);
    for ifcx in [write_ifcx(&model), write_ifcx_graph(&graph)] {
        let nodes = nodes(&ifcx.expect("IFCX"));
        for (id, global_id) in revits {
            let id = id.to_string();
            let tagged = |entity: &IfcEntity| {
                matches!(entity, IfcEntity::BuildingElement { type_guid: Some(tag), .. }
                    if *tag == id)
            };
            let mut expected: Vec<String> = std::iter::zip(&model.entities, &written)
                .filter(|(entity, _)| tagged(entity))
                .filter_map(|(_, own)| own.as_deref().map(node_path))
                .collect();
            let mut paths: Vec<&str> = nodes
                .iter()
                .filter(|node| node["attributes"]["ifc-src::attr::Tag"] == id.as_str())
                .filter_map(|node| node["path"].as_str())
                .collect();
            expected.sort_unstable();
            paths.sort_unstable();
            assert_eq!(paths, expected, "{name}: {id}");
            assert!(expected.contains(&node_path(global_id)), "{name}: {id}");
        }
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

const HISTORY: &str = "11111111-2222-4333-8444-555555555555";

/// A GlobalId of the tests' own.
fn made(name: &str) -> String {
    ids::hashed_global_id(name)
}

fn element(ifc_type: &str, id: u32) -> IfcEntity {
    IfcEntity::BuildingElement {
        ifc_type: ifc_type.into(),
        name: format!("{ifc_type} {id}"),
        type_guid: Some(id.to_string()),
        predefined_type: None,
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

/// The model of `entities`, whose elements have the GlobalId `derived <id>` and
/// store those of `stored`.
fn model_of(
    entities: Vec<IfcEntity>,
    mut global_ids: RevitGlobalIds,
    stored: &[(u32, &str)],
) -> IfcModel {
    let derived: BTreeMap<u32, String> = entities
        .iter()
        .filter_map(|entity| match entity {
            IfcEntity::BuildingElement { type_guid, .. } => type_guid.as_ref()?.parse().ok(),
            _ => None,
        })
        .map(|id: u32| (id, made(&format!("derived {id}"))))
        .collect();
    let stored = stored.iter().map(|&(id, g)| (id, g.to_string())).collect();
    give_element_global_ids(
        &mut global_ids,
        &entities,
        &derived,
        &stored,
        BTreeSet::new(),
    );
    IfcModel {
        entities,
        global_ids,
        ..IfcModel::default()
    }
}

/// No GlobalId stands twice in the IFC4 file, and the IFCX file, which is
/// refused where two elements share a node, holds a node of each element.
fn assert_one_global_id_each(model: &IfcModel) {
    let step = step_writer::write_step(model);
    let mut seen = BTreeSet::new();
    for line in step.lines() {
        let id = line
            .split_once("('")
            .and_then(|(_, rest)| rest.get(..22).filter(|_| rest.get(22..24) == Some("',")))
            .filter(|id| ids::expand_ifc_guid(id).is_some());
        if let Some(id) = id {
            assert!(seen.insert(id), "written twice: {line}");
        }
    }
    let nodes = nodes(&write_ifcx(model).expect("IFCX"));
    for (entity, global_id) in model
        .entities
        .iter()
        .zip(step_writer::element_global_ids(model))
    {
        let (IfcEntity::BuildingElement { name, .. }, Some(global_id)) = (entity, global_id) else {
            continue;
        };
        assert!(seen.contains(global_id.as_str()), "{name} is not in IFC4");
        let path = node_path(&global_id);
        let named = nodes
            .iter()
            .filter(|node| node["path"] == path.as_str())
            .filter(|node| node["attributes"]["bsi::ifc::prop::Name"] == name.as_str())
            .count();
        assert_eq!(named, 1, "{name}");
    }
}

#[test]
fn a_stored_global_id_the_project_site_or_building_is_written_with_is_not_used() {
    for kind in ["project", "site", "building"] {
        // What the writers derive from the history, which goes before the one
        // the file stores.
        let written = ids::project_level_global_id(HISTORY, kind).unwrap();
        let mut global_ids = RevitGlobalIds {
            history: Some(HISTORY.into()),
            project: Some(made("stored project")),
            site: Some(made("stored site")),
            building: Some(made("stored building")),
            ..RevitGlobalIds::default()
        };
        let walls = || vec![element("IFCWALL", 10), element("IFCWALL", 11)];
        let model = model_of(
            walls(),
            global_ids.clone(),
            &[(10, &written), (11, &made("its own"))],
        );
        assert_eq!(model.global_ids.elements[&0], made("derived 10"), "{kind}");
        assert_eq!(model.global_ids.elements[&1], made("its own"), "{kind}");
        assert_one_global_id_each(&model);

        // Without a history the one the file stores is written.
        global_ids.history = None;
        let stored = made(&format!("stored {kind}"));
        let model = model_of(walls(), global_ids, &[(10, &stored)]);
        assert_eq!(model.global_ids.elements[&0], made("derived 10"), "{kind}");
        assert_one_global_id_each(&model);
    }
}

#[test]
fn a_stored_global_id_a_roofs_slab_or_a_ramps_flight_has_is_not_used() {
    let own = made("the roof's own");
    let slab = |roof: &str, k| ids::sub_element_global_id(roof, k).unwrap();
    // The roof stores a GlobalId or has the derived one, and the wall holding a
    // slab's comes before it or after it.
    for (stores, roof) in [(true, own.clone()), (false, made("derived 20"))] {
        for wall in [10, 30] {
            for k in [2, 3] {
                let entities = vec![
                    element("IFCROOF", 20),
                    element("IFCSLAB", 20),
                    element("IFCSLAB", 20),
                    IfcEntity::Aggregate {
                        whole: 0,
                        parts: vec![1, 2],
                    },
                    element("IFCWALL", wall),
                ];
                let taken = slab(&roof, k);
                let mut stored = vec![(wall, taken.as_str())];
                if stores {
                    stored.push((20, &own));
                }
                let model = model_of(entities, RevitGlobalIds::default(), &stored);
                let given = &model.global_ids.elements;
                assert_eq!(given[&0], roof);
                assert_eq!([&given[&1], &given[&2]], [&slab(&roof, 2), &slab(&roof, 3)]);
                assert_eq!(given[&4], made(&format!("derived {wall}")));
                assert_one_global_id_each(&model);
            }
        }
    }
    // A roof whose one slab, and a ramp whose flight, is made after this.
    let flight = ids::hashed_global_id(&format!("{}Sub-element:Flight:0Run:0", made("derived 21")));
    let first_slab = slab(&made("derived 20"), 2);
    let model = model_of(
        vec![
            element("IFCROOF", 20),
            element("IFCRAMP", 21),
            element("IFCWALL", 10),
            element("IFCWALL", 11),
        ],
        RevitGlobalIds::default(),
        &[(10, &first_slab), (11, &flight)],
    );
    let given = &model.global_ids.elements;
    assert_eq!(given[&2], made("derived 10"));
    assert_eq!(given[&3], made("derived 11"));
}

/// A room's type goes by a GlobalId derived from the room's: where a wall
/// stores that one, the type gets another.
#[test]
fn a_type_does_not_share_the_global_id_an_element_stores() {
    let mut room = element("IFCSPACE", 20);
    if let IfcEntity::BuildingElement {
        name, property_set, ..
    } = &mut room
    {
        *name = "101".into();
        let text = |name: &str, value: &str| Property {
            name: name.into(),
            value: PropertyValue::Text(value.into()),
        };
        *property_set = Some(PropertySet {
            name: "Room".into(),
            properties: vec![text("RoomNumber", "101"), text("RoomName", "Office")],
        });
    }
    let type_id = ids::sub_element_global_id(&made("derived 20"), 2048).unwrap();
    let typed = |stored: &[(u32, &str)]| {
        let entities = vec![room.clone(), element("IFCWALL", 10)];
        let model = model_of(entities, RevitGlobalIds::default(), stored);
        assert_one_global_id_each(&model);
        let step = step_writer::write_step(&model);
        let line = step.lines().find(|l| l.contains("=IFCSPACETYPE("));
        line.and_then(|l| l.split('\'').nth(1)).unwrap().to_string()
    };
    assert_eq!(typed(&[]), type_id);
    assert_ne!(typed(&[(10, &type_id)]), type_id);
}

#[test]
fn a_wall_cut_opening_goes_by_the_global_id_its_cutter_is_written_with() {
    let opening = |cutter: Option<String>| IfcEntity::WallCutOpening {
        host: 0,
        number: 1,
        tag: "20".into(),
        name: "wall".into(),
        cutter_global_id: cutter,
        reference_from: 0,
        outline_feet: vec![(0.0, 0.0), (3.0, 0.0), (3.0, 7.0), (0.0, 7.0)],
        axis_turn_radians: 0.0,
        plane_offset_feet: 0.0,
        thickness_feet: 1.0,
        recess: false,
        quantities: false,
        source: None,
    };
    let hashed = |cutter: &str| {
        let wall = made("derived 10");
        ids::hashed_global_id(&format!("Opening:1Solid:1{wall}{cutter}"))
    };
    let written = |entities, stored: &[(u32, &str)]| {
        let mut model = model_of(entities, RevitGlobalIds::default(), stored);
        // A wall's rectangular opening is listed by itself in the element table.
        model.opening_categories = BTreeMap::from([(20, "Rectangular openings".to_string())]);
        assert_one_global_id_each(&model);
        let step = step_writer::write_step(&model);
        let line = step.lines().find(|l| l.contains("=IFCOPENINGELEMENT("));
        let id = line.and_then(|l| l.split('\'').nth(1)).unwrap().to_string();
        let row = rvt::ifc::element_table::element_rows(&model, &[])
            .into_iter()
            .find(|row| row.ifc_class == "IfcOpeningElement");
        // An exported cutter is listed as itself.
        let exported = model.entities.iter().any(
            |entity| matches!(entity, IfcEntity::BuildingElement { type_guid: Some(tag), .. } if tag == "20"),
        );
        assert_eq!(row.is_none(), exported);
        if let Some(row) = row {
            assert_eq!(row.global_id.as_deref(), Some(id.as_str()));
        }
        id
    };
    let (wall, door) = (element("IFCWALL", 10), element("IFCDOOR", 20));
    let derived = made("derived 20");
    let cached = || opening(Some(derived.clone()));
    // An exported cutter, with the GlobalId it stores and with the derived one.
    let own = made("the door's own");
    let both = vec![wall.clone(), door, cached()];
    assert_eq!(written(both.clone(), &[(20, &own)]), hashed(&own));
    assert_eq!(written(both.clone(), &[]), hashed(&derived));
    // One whose derived GlobalId an element of a lower id stores goes by the one
    // the writer derives for it.
    let entities = [both, vec![element("IFCWALL", 9)]].concat();
    let stored = [(9, derived.as_str())];
    let model = model_of(entities.clone(), RevitGlobalIds::default(), &stored);
    let door = step_writer::element_global_ids(&model)[1].clone().unwrap();
    assert_ne!(door, derived);
    assert_eq!(written(entities, &stored), hashed(&door));
    // A cutter that is not exported, and one with no GlobalId at all.
    assert_eq!(written(vec![wall.clone(), cached()], &[]), hashed(&derived));
    let generated = written(vec![wall, opening(None)], &[]);
    assert_ne!(generated, hashed(&derived));
}

/// The model gives an element that has no derived GlobalId the one another
/// element would have: that other's parameters stay off its node. Reads
/// Autodesk's Revit 2024 basic sample from `RVT_REVIT2024_SAMPLES_DIR`.
#[test]
fn an_element_whose_global_id_another_has_keeps_its_parameters() {
    let Some(dir) = std::env::var_os("RVT_REVIT2024_SAMPLES_DIR").map(PathBuf::from) else {
        eprintln!("skipping: RVT_REVIT2024_SAMPLES_DIR is not set");
        return;
    };
    let path = dir.join("rac_basic_sample_project.rvt");
    if !path.exists() {
        eprintln!("skipping: {} is absent", path.display());
        return;
    }
    let mut file = RevitFile::open(&path).expect("open");
    let derived = ids::revit_global_ids(&mut file).expect("derived GlobalIds");
    let winner = (1..).find(|id| !derived.contains_key(id)).unwrap();
    let displaced = rvt::ifc::ifcx_revit_elements::read_for_model(&mut file, &IfcModel::default())
        .expect("the file's elements")
        .into_iter()
        .find(|e| !e.sets.is_empty())
        .expect("an element with parameters");
    let id = u32::try_from(displaced.id).unwrap();

    // The displaced element in the model, and not in it; and the GlobalId on a
    // further piece of the other element, as a roof's slab is.
    for (entities, holder) in [
        (vec![element("IFCDOOR", winner), element("IFCDOOR", id)], 0),
        (vec![element("IFCDOOR", winner)], 0),
        (
            vec![element("IFCROOF", winner), element("IFCSLAB", winner)],
            1,
        ),
    ] {
        let mut model = IfcModel {
            entities,
            ..IfcModel::default()
        };
        let elements = &mut model.global_ids.elements;
        elements.insert(0, made("the other element's"));
        elements.insert(holder, displaced.global_id.clone());
        let read = rvt::ifc::ifcx_revit_elements::read_for_model(&mut file, &model).unwrap();
        let other = read.iter().find(|e| e.id == displaced.id).unwrap();
        assert_ne!(other.global_id, displaced.global_id);
        if model.entities.len() == 2 && holder == 0 {
            let written = step_writer::element_global_ids(&model);
            assert_eq!(Some(&other.global_id), written[1].as_ref());
        }

        let node = |graph: &IfcxGraph, global_id: &str| {
            let path = node_path(global_id);
            nodes(&write_ifcx_graph(graph).expect("IFCX"))
                .into_iter()
                .find(|node| node["path"] == path.as_str())
        };
        let mut graph = IfcxGraph::from_model(&model, GraphOptions::default());
        let before = node(&graph, &displaced.global_id).expect("the winner's node");
        graph.add_revit_elements(&read, true);
        assert_eq!(node(&graph, &displaced.global_id), Some(before));
        assert!(node(&graph, &other.global_id).is_some());
    }
}

/// The GlobalId on the first line of the IFC4 file that starts `entity`.
fn written_as(model: &IfcModel, entity: &str) -> String {
    let step = step_writer::write_step(model);
    let start = format!("={entity}(");
    let line = step.lines().find(|l| l.contains(&start)).expect(entity);
    line.split('\'').nth(1).unwrap().to_string()
}

/// A view takes another GlobalId where a wall has its own, and another still
/// where a wall has that one too. The keys are those `follow_model` hashes.
#[test]
fn a_replacement_global_id_is_one_nothing_else_has() {
    let (view, own) = (99, made("the view's"));
    let first = made(&format!("RevitElement:{view}:{own}"));
    let second = made(&format!("RevitElement:{view}:{own}:1"));
    let follow = |walls: &[&String]| {
        let mut model = IfcModel {
            entities: (10..)
                .zip(walls)
                .map(|(id, _)| element("IFCWALL", id))
                .collect(),
            ..IfcModel::default()
        };
        for (index, global_id) in walls.iter().enumerate() {
            model
                .global_ids
                .elements
                .insert(index, (*global_id).clone());
        }
        let mut global_ids = BTreeMap::from([(view, own.clone())]);
        rvt::ifc::ifcx_revit_elements::follow_model(&mut global_ids, &model);
        global_ids.remove(&view).unwrap()
    };
    assert_eq!(follow(&[]), own);
    assert_eq!(follow(&[&own]), first);
    assert_eq!(follow(&[&own, &first]), second);
}

/// A storey with no GlobalId of its Level's, and a project, site and building
/// with no document history, are written with generated ones, under whichever
/// namespace the export is given. An element that stores one has another.
#[test]
fn an_element_does_not_share_a_generated_spatial_global_id() {
    for namespace in [None, Some("a namespace of the user's".to_string())] {
        for entity in ["IFCPROJECT", "IFCSITE", "IFCBUILDING", "IFCBUILDINGSTOREY"] {
            let global_ids = RevitGlobalIds {
                guid_namespace: namespace.clone(),
                ..RevitGlobalIds::default()
            };
            let mut model = model_of(vec![element("IFCWALL", 10)], global_ids, &[]);
            model.building_storeys = vec![rvt::ifc::Storey {
                name: "Level 1".into(),
                elevation_feet: 0.0,
            }];
            let spatial = written_as(&model, entity);
            model.global_ids.elements.insert(0, spatial.clone());
            assert_eq!(written_as(&model, entity), spatial);
            assert_ne!(written_as(&model, "IFCWALL"), spatial, "{entity}");
            assert_one_global_id_each(&model);
        }
    }
}

/// A roof's stored GlobalId is not used where the slab's from it is one that
/// something else has.
#[test]
fn a_roofs_global_id_whose_slab_would_have_anothers_is_not_used() {
    let own = made("the roof's own");
    let slab = ids::sub_element_global_id(&own, 2).unwrap();
    // Split before this, and given its one slab later.
    for split in [true, false] {
        let mut entities = vec![element("IFCROOF", 20)];
        if split {
            entities.push(element("IFCSLAB", 20));
            entities.push(IfcEntity::Aggregate {
                whole: 0,
                parts: vec![1],
            });
        }
        let global_ids = RevitGlobalIds {
            project: Some(slab.clone()),
            ..RevitGlobalIds::default()
        };
        let model = model_of(entities, global_ids, &[(20, &own)]);
        assert_eq!(model.global_ids.elements[&0], made("derived 20"));
        assert_one_global_id_each(&model);
    }
}

/// A door type, of ElementId 30.
fn door_type() -> rvt::file_types::FileType {
    rvt::file_types::FileType {
        id: 30,
        class_name: "FamilySymbol".into(),
        family_symbol: true,
        builtin_category: -2_000_023,
        name: Some("T".into()),
        family_id: None,
        family_name: Some("F".into()),
        parameters: BTreeMap::new(),
    }
}

/// Walls store the GlobalId a type would be given and the one it would be given
/// in its place: it has a third, for a room's type, a type of placed elements
/// and a type none is placed of.
#[test]
fn a_type_has_a_global_id_no_element_stores() {
    let property = |name: &str, value: &str| Property {
        name: name.into(),
        value: PropertyValue::Text(value.into()),
    };
    let with = |ifc_type: &str, properties: Vec<Property>| {
        let mut entity = element(ifc_type, 20);
        if let IfcEntity::BuildingElement { property_set, .. } = &mut entity {
            *property_set = Some(PropertySet {
                name: "Set".into(),
                properties,
            });
        }
        entity
    };
    let mut room = with(
        "IFCSPACE",
        vec![
            property("RoomNumber", "101"),
            property("RoomName", "Office"),
        ],
    );
    // A room is written by its number.
    if let IfcEntity::BuildingElement { name, .. } = &mut room {
        *name = "101".into();
    }
    let door = with(
        "IFCDOOR",
        vec![property("FamilyName", "F"), property("TypeName", "T")],
    );
    for (entity, placed, file_types) in [
        ("IFCSPACETYPE", Some(room), vec![]),
        ("IFCDOORTYPE", Some(door), vec![]),
        ("IFCDOORTYPE", None, vec![door_type()]),
    ] {
        // Each wall stores the GlobalId the type was written with before it.
        let mut stored: Vec<(u32, String)> = Vec::new();
        for wall in [10, 11, 12] {
            let mut entities: Vec<IfcEntity> = placed.clone().into_iter().collect();
            entities.extend([10, 11, 12].map(|id| element("IFCWALL", id)));
            let pairs: Vec<(u32, &str)> = stored.iter().map(|(id, g)| (*id, g.as_str())).collect();
            let mut model = model_of(entities, RevitGlobalIds::default(), &pairs);
            model.element_type_ids.insert(20, 30);
            model.file_types = file_types.clone();
            assert_one_global_id_each(&model);
            let type_gid = written_as(&model, entity);
            assert!(stored.iter().all(|(_, g)| *g != type_gid), "{entity}");
            stored.push((wall, type_gid));
        }
    }
}

/// A model with each kind of opening, a grid, a room, a door and a storey, and
/// the walls 50 and 51, which store the GlobalIds of `stored`.
fn furnished(stored: &[&str]) -> IfcModel {
    let outline = || vec![(0.0, 0.0), (3.0, 0.0), (3.0, 7.0), (0.0, 7.0)];
    let mut door = element("IFCDOOR", 20);
    if let IfcEntity::BuildingElement {
        extrusion,
        host_element_index,
        property_set,
        ..
    } = &mut door
    {
        *extrusion = Some(Extrusion {
            width_feet: 3.0,
            depth_feet: 1.0,
            height_feet: 7.0,
            profile_override: None,
        });
        *host_element_index = Some(0);
        *property_set = Some(PropertySet {
            name: "Set".into(),
            properties: vec![Property {
                name: "Mark".into(),
                value: PropertyValue::Text("1".into()),
            }],
        });
    }
    let entities = vec![
        element("IFCWALL", 10),
        door,
        element("IFCSPACE", 30),
        element("IFCWALL", 50),
        element("IFCWALL", 51),
        IfcEntity::VoidOpening {
            host: 0,
            tag: "40".into(),
            name: "shaft".into(),
            outline_feet: outline(),
            depth_feet: 1.0,
        },
        IfcEntity::HostedCutOpening {
            host: 0,
            number: 1,
            tag: "41".into(),
            name: "hosted".into(),
            outline_feet: outline(),
            depth_feet: 1.0,
        },
        IfcEntity::WallProfileOpening {
            host: 0,
            tag: "42".into(),
            name: "profile".into(),
            outline_feet: outline(),
            axis_turn_radians: 0.0,
            plane_offset_feet: 0.0,
            thickness_feet: 1.0,
        },
        IfcEntity::WallCutOpening {
            host: 0,
            number: 1,
            tag: "43".into(),
            name: "cut".into(),
            cutter_global_id: Some(made("derived 43")),
            reference_from: 0,
            outline_feet: outline(),
            axis_turn_radians: 0.0,
            plane_offset_feet: 0.0,
            thickness_feet: 1.0,
            recess: false,
            quantities: false,
            source: None,
        },
    ];
    let stored: Vec<(u32, &str)> = std::iter::zip(50.., stored.iter().copied()).collect();
    let mut model = model_of(entities, RevitGlobalIds::default(), &stored);
    model.building_storeys = vec![rvt::ifc::Storey {
        name: "Level 1".into(),
        elevation_feet: 0.0,
    }];
    model.opening_categories = (40..44).map(|id| (id, "Openings".to_string())).collect();
    model.grids = [([0.0, 0.0], [9.0, 0.0]), ([0.0, 0.0], [0.0, 9.0])]
        .into_iter()
        .zip(60..)
        .map(|((start, end), id)| rvt::ifc::grids::GridLine {
            id,
            name: id.to_string(),
            start,
            end,
        })
        .collect();
    model
}

/// The entity and GlobalId of each line of the IFC4 file that has one.
fn rooted(model: &IfcModel) -> Vec<(String, String)> {
    let step = step_writer::write_step(model);
    let of = |line: &str| {
        let (entity, rest) = line.split_once('=')?.1.split_once("('")?;
        let id = rest.get(..22).filter(|_| rest.get(22..24) == Some("',"))?;
        ids::expand_ifc_guid(id)?;
        Some((entity.to_string(), id.to_string()))
    };
    step.lines().filter_map(of).collect()
}

/// A wall stores the GlobalId an opening would have, and another the one it has
/// in its place: the opening has a third, in the file and in the element table.
#[test]
fn an_opening_has_a_global_id_no_element_stores() {
    let openings = |model: &IfcModel| -> Vec<String> {
        assert_one_global_id_each(model);
        let written = rooted(model).into_iter();
        let written: Vec<String> = written
            .filter(|(entity, _)| entity == "IFCOPENINGELEMENT")
            .map(|(_, id)| id)
            .collect();
        // The door's opening comes first, and is not in the table.
        let table: Vec<String> = rvt::ifc::element_table::element_rows(model, &[])
            .into_iter()
            .filter(|row| row.ifc_class == "IfcOpeningElement")
            .filter_map(|row| row.global_id)
            .collect();
        assert_eq!(
            written[1..].iter().collect::<BTreeSet<_>>(),
            table.iter().collect::<BTreeSet<_>>()
        );
        written
    };
    let before = openings(&furnished(&[]));
    assert_eq!(before.len(), 5);
    for (index, first) in before.iter().enumerate() {
        let second = &openings(&furnished(&[first]))[index];
        assert_ne!(second, first);
        let third = &openings(&furnished(&[first, second]))[index];
        assert!(third != first && third != second);
    }
}

/// So has everything else the writers give a GlobalId: a grid, a relationship,
/// a property set.
#[test]
fn nothing_in_the_file_has_the_global_id_an_element_stores() {
    let before = rooted(&furnished(&[]));
    for kind in ["IFCGRID", "IFCRELVOIDSELEMENT", "IFCPROPERTYSET"] {
        assert!(before.iter().any(|(entity, _)| entity == kind), "{kind}");
    }
    for (_, global_id) in &before {
        let model = furnished(&[global_id]);
        assert_one_global_id_each(&model);
        let grid = rvt::ifc::element_table::element_rows(&model, &[])
            .into_iter()
            .find(|row| row.ifc_class == "IfcGrid")
            .and_then(|row| row.global_id);
        assert_eq!(grid, Some(written_as(&model, "IFCGRID")));
    }
}

/// A wall whose own GlobalId a wall of a lower id stores has one the writer
/// derives for it, and another where further walls store that one too.
#[test]
fn a_derived_element_global_id_is_one_no_element_stores() {
    let own = made("derived 20");
    let mut stored = vec![(10, own.clone())];
    for wall in [30, 31, 32] {
        let walls = [10, 20, 30, 31, 32].map(|id| element("IFCWALL", id));
        let pairs: Vec<(u32, &str)> = stored.iter().map(|(id, g)| (*id, g.as_str())).collect();
        let model = model_of(walls.into(), RevitGlobalIds::default(), &pairs);
        assert_one_global_id_each(&model);
        let written = step_writer::element_global_ids(&model)[1].clone().unwrap();
        assert!(stored.iter().all(|(_, g)| *g != written));
        stored.push((wall, written));
    }
}

/// The GlobalId an opening gets in place of its own is not one a storey or a
/// type has.
#[test]
fn an_openings_other_global_id_is_not_a_storeys_or_a_types() {
    let written = |stored: &[&str], storey: Option<&str>, own_type: Option<&str>| {
        let mut model = furnished(stored);
        model.file_types = vec![door_type()];
        let ids = &mut model.global_ids;
        ids.storeys.extend(storey.map(|id| (0, id.to_string())));
        ids.types.extend(own_type.map(|id| (30, id.to_string())));
        assert_one_global_id_each(&model);
        for (entity, id) in [("IFCBUILDINGSTOREY", storey), ("IFCDOORTYPE", own_type)] {
            assert!(id.is_none_or(|id| written_as(&model, entity) == id));
        }
        written_as(&model, "IFCOPENINGELEMENT")
    };
    let first = written(&[], None, None);
    let second = written(&[&first], None, None);
    assert_ne!(written(&[&first], Some(&second), None), second);
    assert_ne!(written(&[&first], None, Some(&second)), second);
}

/// A roof does not keep a stored GlobalId whose slab would have the one derived
/// for another element, and of two pieces given one GlobalId one has another.
#[test]
fn a_roofs_slab_does_not_share_another_elements_global_id() {
    let roof = |id| [element("IFCROOF", id), element("IFCSLAB", id)];
    let slabs = |whole: usize| IfcEntity::Aggregate {
        whole,
        parts: vec![whole + 1],
    };
    let own = ids::sub_element_global_id(&made("derived 10"), 2).unwrap();
    for wall_first in [true, false] {
        let mut entities = Vec::from(roof(20));
        entities.push(slabs(0));
        entities.insert(if wall_first { 0 } else { 3 }, element("IFCWALL", 10));
        if wall_first {
            entities[3] = slabs(1);
        }
        let model = model_of(entities, RevitGlobalIds::default(), &[(20, &own)]);
        let given = &model.global_ids.elements;
        let (wall, roof) = if wall_first { (0, 1) } else { (3, 0) };
        assert_eq!(given[&wall], made("derived 10"));
        assert_eq!(given[&roof], made("derived 20"));
        assert_one_global_id_each(&model);
    }
    // Two pieces of the model given one GlobalId.
    let mut model = model_of(Vec::from(roof(20)), RevitGlobalIds::default(), &[]);
    let shared = model.global_ids.elements[&0].clone();
    model.global_ids.elements.insert(1, shared);
    assert_one_global_id_each(&model);
}
