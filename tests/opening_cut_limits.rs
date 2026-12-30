//! Cutting openings out of a body for the GLB is bounded.
//!
//! The openings of a body, and their outlines, come from the file. The pieces
//! they cut a face into grow with the square of their number, so a hostile
//! file can ask for any amount of work. Past a limit far above what any real
//! model takes, a body is drawn whole and the GLB says so, and every other
//! body of the model is still cut.

use rvt::ifc::IfcModel;
use rvt::ifc::entities::{Extrusion, IfcEntity};
use rvt::ifc::gltf::{GltfDocument, GltfOptions, OPENINGS_NOT_CUT, build_gltf_reporting};

/// The triangles of a plain box.
const BOX: usize = 12;

fn slab(x: f64) -> IfcEntity {
    IfcEntity::BuildingElement {
        ifc_type: "IFCSLAB".into(),
        name: "Slab".into(),
        type_guid: None,
        predefined_type: None,
        storey_index: None,
        material_index: None,
        property_set: None,
        location_feet: Some([x, 0.0, 0.0]),
        rotation_radians: Some(0.0),
        extrusion: Some(Extrusion::rectangle(1000.0, 1000.0, 1.0)),
        host_element_index: None,
        material_layer_set_index: None,
        material_profile_set_index: None,
        solid_shape: None,
        representation_map_index: None,
    }
}

/// A rectangle cut through the slab at `host`.
fn opening(host: usize, [x, y]: [f64; 2], [width, depth]: [f64; 2]) -> IfcEntity {
    IfcEntity::VoidOpening {
        host,
        tag: String::new(),
        name: String::new(),
        outline_feet: vec![
            (x, y),
            (x + width, y),
            (x + width, y + depth),
            (x, y + depth),
        ],
        depth_feet: 1.0,
    }
}

/// The triangles the element at `index` is drawn with.
fn triangles(doc: &GltfDocument, index: usize) -> usize {
    doc.nodes
        .iter()
        .filter(|node| {
            node.extras
                .as_ref()
                .is_some_and(|extras| extras.entity_index == index)
        })
        .filter_map(|node| node.mesh)
        .flat_map(|mesh| &doc.meshes[mesh].primitives)
        .filter(|primitive| primitive.mode == 4)
        .map(|primitive| doc.accessors[primitive.indices.expect("indexed")].count / 3)
        .sum()
}

/// Two slabs, `cuts` in the first and one plain hole in the second.
fn model(cuts: Vec<IfcEntity>) -> IfcModel {
    let mut entities = vec![slab(0.0), slab(2000.0)];
    entities.extend(cuts);
    entities.push(opening(1, [0.0, 0.0], [10.0, 10.0]));
    IfcModel {
        entities,
        ..Default::default()
    }
}

#[test]
fn a_slab_crossed_by_a_thousand_slits_is_drawn_whole() {
    // Five hundred slits each way: a quarter of a million crossings.
    let slits = (0..500)
        .flat_map(|i| {
            let at = f64::from(i) * 2.0 - 499.5;
            [
                opening(0, [at, -500.0], [1.0, 1000.0]),
                opening(0, [-500.0, at], [1000.0, 1.0]),
            ]
        })
        .collect();
    let (doc, _, not_cut) = build_gltf_reporting(&model(slits), &GltfOptions::default());
    assert_eq!(triangles(&doc, 0), BOX, "the crossed slab is drawn whole");
    assert!(triangles(&doc, 1) > BOX, "the other slab is still cut");
    assert_eq!(not_cut, 1, "and the GLB says which");
}

#[test]
fn a_slab_with_more_openings_than_are_compared_is_drawn_whole() {
    let holes = (0..5000)
        .map(|i| {
            let (row, column) = (f64::from(i / 100), f64::from(i % 100));
            opening(0, [column * 5.0 - 250.0, row * 5.0 - 125.0], [1.0, 1.0])
        })
        .collect();
    let (doc, _, not_cut) = build_gltf_reporting(&model(holes), &GltfOptions::default());
    assert_eq!(triangles(&doc, 0), BOX, "the crowded slab is drawn whole");
    assert!(triangles(&doc, 1) > BOX, "the other slab is still cut");
    assert_eq!(not_cut, 1, "and the GLB says which");
}

/// The mark a mesh's name ends with is text an element's own name may hold.
#[test]
fn an_element_named_like_the_mark_is_not_counted() {
    let mut model = model(vec![opening(0, [0.0, 0.0], [10.0, 10.0])]);
    if let IfcEntity::BuildingElement { name, .. } = &mut model.entities[0] {
        *name = format!("Slab{OPENINGS_NOT_CUT}");
    }
    let (doc, _, not_cut) = build_gltf_reporting(&model, &GltfOptions::default());
    assert!(triangles(&doc, 0) > BOX, "it is cut");
    assert_eq!(not_cut, 0);
}

/// Forty outlines of 1,024 points are more work to triangulate than one body
/// may take, wherever they lie.
#[test]
fn a_slab_whose_openings_are_too_much_to_prepare_is_drawn_whole() {
    let outlines = (0..40)
        .map(|i| IfcEntity::VoidOpening {
            host: 0,
            tag: String::new(),
            name: String::new(),
            outline_feet: (0..1024)
                .map(|k| {
                    let turn = std::f64::consts::TAU * f64::from(k) / 1024.0;
                    let at = 5000.0 + 30.0 * f64::from(i);
                    (at + 10.0 * turn.cos(), 10.0 * turn.sin())
                })
                .collect(),
            depth_feet: 1.0,
        })
        .collect();
    let (doc, _, not_cut) = build_gltf_reporting(&model(outlines), &GltfOptions::default());
    assert_eq!(triangles(&doc, 0), BOX);
    assert!(triangles(&doc, 1) > BOX, "the other slab is still cut");
    assert_eq!(not_cut, 1, "preparing them counts");
}

/// An outline of 2,049 points is past what is triangulated.
#[test]
fn a_slab_with_an_outline_too_long_to_triangulate_is_drawn_whole() {
    let outline = (0..2049)
        .map(|k| {
            let turn = std::f64::consts::TAU * f64::from(k) / 2049.0;
            (100.0 * turn.cos(), 100.0 * turn.sin())
        })
        .collect();
    let hole = IfcEntity::VoidOpening {
        host: 0,
        tag: String::new(),
        name: String::new(),
        outline_feet: outline,
        depth_feet: 1.0,
    };
    let (doc, _, not_cut) = build_gltf_reporting(&model(vec![hole]), &GltfOptions::default());
    assert_eq!(triangles(&doc, 0), BOX);
    assert!(triangles(&doc, 1) > BOX, "the other slab is still cut");
    assert_eq!(not_cut, 1, "and the GLB says which");
}

/// However long its outline, an opening with no volume takes nothing: one
/// with no depth, and one whose points all lie on a line.
#[test]
fn a_long_outline_with_no_volume_is_skipped() {
    // 2,049 points are past what is triangulated; 20,000 are past the steps
    // one body may take.
    let long = |points: u32, depth_feet: f64, width: f64| IfcEntity::VoidOpening {
        host: 0,
        tag: String::new(),
        name: String::new(),
        outline_feet: (0..points)
            .map(|k| {
                let turn = std::f64::consts::TAU * f64::from(k) / f64::from(points);
                (100.0 * turn.cos(), width * turn.sin())
            })
            .collect(),
        depth_feet,
    };
    let cuts = vec![
        long(2049, 0.0, 100.0),
        long(2049, 1.0, 0.0),
        long(20_000, 0.0, 100.0),
        opening(0, [0.0, 0.0], [10.0, 10.0]),
    ];
    let (doc, _, not_cut) = build_gltf_reporting(&model(cuts), &GltfOptions::default());
    assert!(triangles(&doc, 0) > BOX, "its real opening is cut");
    assert_eq!(not_cut, 0);
}
