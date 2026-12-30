//! Hand-made beams and saved meshes: a mesh with less than the body's section
//! is another body, not the same beam between other ends, and a beam of several
//! saved parts is still drawn through a map, which carries its `Axis`, with its
//! own cut ends.

use rvt::ifc::entities::{
    BrepTriangle, Extrusion, IfcEntity, Property, PropertySet, PropertyValue, SolidShape,
};
use rvt::ifc::instancing::{SymbolMesh, register_parts};
use rvt::ifc::saved_meshes::{SAVED_MESH_BODY_SOURCE, unify_instances};
use rvt::ifc::{ExportConvention, IfcModel};
use serde_json::{Value, json};

/// A level beam 10 ft long along X, 1 ft wide, from z 0 to 1.
fn beam() -> IfcEntity {
    IfcEntity::BuildingElement {
        ifc_type: "IFCBEAM".into(),
        name: "Beam".into(),
        type_guid: Some("1".into()),
        predefined_type: None,
        storey_index: None,
        material_index: None,
        property_set: None,
        location_feet: Some([0.0, 0.0, 0.0]),
        rotation_radians: None,
        extrusion: Some(Extrusion::rectangle(10.0, 1.0, 1.0)),
        host_element_index: None,
        material_layer_set_index: None,
        material_profile_set_index: None,
        solid_shape: None,
        representation_map_index: None,
    }
}

/// The closed prism of the convex `section` (y, z), counter-clockwise, from
/// x = -4 to 4, its faces' normals outward.
fn prism(section: &[[f64; 2]]) -> Value {
    let (mut vertices, mut normals, mut triangles) = (vec![], vec![], vec![]);
    let mut face = |corners: Vec<[f64; 3]>, normal: [f64; 3]| {
        let base = vertices.len() as u32;
        for i in 1..corners.len() as u32 - 1 {
            triangles.push([base, base + i, base + i + 1]);
        }
        normals.extend(std::iter::repeat_n(normal, corners.len()));
        vertices.extend(corners);
    };
    let at = |x: f64, [y, z]: [f64; 2]| [x, y, z];
    face(
        section.iter().map(|&p| at(4.0, p)).collect(),
        [1.0, 0.0, 0.0],
    );
    face(
        section.iter().rev().map(|&p| at(-4.0, p)).collect(),
        [-1.0, 0.0, 0.0],
    );
    for (i, &a) in section.iter().enumerate() {
        let b = section[(i + 1) % section.len()];
        let (dy, dz) = (b[0] - a[0], b[1] - a[1]);
        let n = dy.hypot(dz);
        face(
            vec![at(-4.0, a), at(-4.0, b), at(4.0, b), at(4.0, a)],
            [0.0, dz / n, -dy / n],
        );
    }
    json!([{
        "source_owner_id": null, "object_index": 0, "face_tag": 0,
        "render_style_id": 0, "material_id": null,
        "vertices": vertices, "normals": normals, "triangles": triangles,
    }])
}

#[test]
fn a_cut_corner_is_another_section() {
    let whole = prism(&[[-0.5, 0.0], [0.5, 0.0], [0.5, 1.0], [-0.5, 1.0]]);
    assert_eq!(
        rvt::ifc::saved_meshes::beam_mesh_ends(&beam(), whole),
        Some(Some([1.0, -1.0]))
    );
    // The same bounds, 0.02 ft2 less section.
    let notched = prism(&[[-0.5, 0.0], [0.5, 0.0], [0.5, 0.8], [0.3, 1.0], [-0.5, 1.0]]);
    assert_eq!(
        rvt::ifc::saved_meshes::beam_mesh_ends(&beam(), notched),
        Some(None)
    );
}

#[test]
fn a_beam_of_two_parts_is_drawn_through_a_map() {
    let part = |z: f64| SymbolMesh {
        vertices_feet: vec![[0.0, 0.0, z], [1.0, 0.0, z], [0.0, 1.0, z]],
        triangles: vec![BrepTriangle(0, 1, 2)],
        face_materials: Vec::new(),
    };
    let mut model = IfcModel {
        entities: vec![beam()],
        convention: ExportConvention::Revit,
        ..Default::default()
    };
    assert!(register_parts(
        &mut model,
        0,
        vec![(part(0.0), None), (part(1.0), None)]
    ));
    rvt::ifc::body_geometry::share_shapes_by_convention(&mut model);
    assert!(matches!(
        model.entities[0],
        IfcEntity::BuildingElement {
            representation_map_index: Some(0),
            ..
        }
    ));
}

#[test]
fn beams_of_two_parts_keep_their_own_cut_ends() {
    // Two beams of the same triangles, 8 ft long; the second is cut 0.003 ft
    // (0.9 mm) further on, within what `unify_instances` takes as a rounding.
    let ends = [8.0, 8.003];
    let part = |end: f64, z: f64| SymbolMesh {
        vertices_feet: vec![[0.0, 0.0, z], [end, 0.0, z], [0.0, 1.0, z]],
        triangles: vec![BrepTriangle(0, 1, 2)],
        face_materials: Vec::new(),
    };
    let mut saved = beam();
    if let IfcEntity::BuildingElement { property_set, .. } = &mut saved {
        *property_set = Some(PropertySet {
            name: "Record".into(),
            properties: vec![Property {
                name: "BodySource".into(),
                value: PropertyValue::Text(SAVED_MESH_BODY_SOURCE.into()),
            }],
        });
    }
    let mut model = IfcModel {
        entities: vec![saved.clone(), saved],
        convention: ExportConvention::Revit,
        ..Default::default()
    };
    for (index, end) in ends.into_iter().enumerate() {
        let parts = vec![(part(end, 0.0), None), (part(end, 1.0), None)];
        assert!(register_parts(&mut model, index, parts));
    }
    unify_instances(&mut model);
    rvt::ifc::body_geometry::share_shapes_by_convention(&mut model);
    // Each is still drawn through a map, which its `Axis` needs, to its own end.
    let drawn: Vec<f64> = model
        .entities
        .iter()
        .map(|entity| {
            let IfcEntity::BuildingElement {
                representation_map_index: Some(map),
                ..
            } = entity
            else {
                panic!("drawn through a map");
            };
            let SolidShape::TriangulatedFaceSet { vertices_feet, .. } =
                &model.representation_maps[*map].shape
            else {
                panic!("a mesh");
            };
            vertices_feet.iter().map(|v| v[0]).fold(f64::MIN, f64::max)
        })
        .collect();
    assert_eq!(drawn, ends);
}
