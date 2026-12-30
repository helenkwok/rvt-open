//! The GLB cuts each opening out of the element it voids, as an IFC viewer
//! subtracts `IfcRelVoidsElement`: a door's or window's hole is open in the
//! wall drawn in the browser viewer.
//!
//! A host whose saved graphics decode is drawn from them, its openings already
//! cut by Revit, and is not cut again. The others are cut here. The real file
//! is `2024_Core_Interior.rvt` (MIT), read through `RVT_PROJECT_CORPUS_DIR`:
//! Revit's export voids 93 walls, 42 floors and 20 shading devices, and
//! rvt-open writes the same. Each element's volume is read back from the GLB's
//! own buffers. The small models hold what no real file shows on its own: which
//! edges are drawn, and that materials, texture coordinates, shared meshes and
//! the scene with rooms are kept.

use rvt::RevitFile;
use rvt::ifc::entities::{
    BrepTriangle, Extrusion, IfcEntity, ProfileDef, RepresentationMap, SolidShape,
};
use rvt::ifc::gltf::{GltfDocument, build_gltf};
use rvt::ifc::{ExportOptions, IfcModel, MaterialInfo, MaterialTexture, run_export};
use std::collections::BTreeMap;
use std::path::PathBuf;

/// Each element's volume as the GLB draws it, cubic feet, by entity index.
fn drawn_volumes(model: &IfcModel) -> BTreeMap<usize, f64> {
    let (doc, bin) = build_gltf(model);
    let f32_at = |o: usize| f64::from(f32::from_le_bytes(bin[o..o + 4].try_into().unwrap()));
    let mut volumes = BTreeMap::new();
    for node in &doc.nodes {
        let (Some(mesh), Some(extras), Some(m)) = (node.mesh, &node.extras, node.matrix) else {
            continue;
        };
        let m = m.map(f64::from);
        let mut volume = 0.0;
        let triangles = doc.meshes[mesh].primitives.iter().filter(|p| p.mode == 4);
        for primitive in triangles {
            let positions = &doc.accessors[primitive.attributes["POSITION"]];
            let p_base =
                doc.buffer_views[positions.buffer_view].byte_offset + positions.byte_offset;
            let vertex = |i: usize| {
                let o = p_base + i * 12;
                let p = [f32_at(o), f32_at(o + 4), f32_at(o + 8)];
                [0, 1, 2].map(|k| m[k] * p[0] + m[4 + k] * p[1] + m[8 + k] * p[2] + m[12 + k])
            };
            let indices = &doc.accessors[primitive.indices.expect("indexed")];
            let i_base = doc.buffer_views[indices.buffer_view].byte_offset + indices.byte_offset;
            let index = |i: usize| match indices.component_type {
                5123 => u16::from_le_bytes(bin[i_base + 2 * i..][..2].try_into().unwrap()) as usize,
                _ => u32::from_le_bytes(bin[i_base + 4 * i..][..4].try_into().unwrap()) as usize,
            };
            for t in 0..indices.count / 3 {
                let [a, b, c] = [0, 1, 2].map(|k| vertex(index(3 * t + k)));
                volume += (a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0])
                    + a[2] * (b[0] * c[1] - b[1] * c[0]))
                    / 6.0;
            }
        }
        *volumes.entry(extras.entity_index).or_insert(0.0) += volume;
    }
    volumes
}

/// `model` with no opening linked to a host: every body drawn whole.
fn without_openings(model: &IfcModel) -> IfcModel {
    let mut whole = model.clone();
    for entity in &mut whole.entities {
        match entity {
            IfcEntity::BuildingElement {
                host_element_index, ..
            } => *host_element_index = None,
            IfcEntity::VoidOpening { outline_feet, .. }
            | IfcEntity::HostedCutOpening { outline_feet, .. }
            | IfcEntity::WallProfileOpening { outline_feet, .. }
            | IfcEntity::WallCutOpening { outline_feet, .. } => outline_feet.clear(),
            _ => {}
        }
    }
    whole
}

#[test]
fn core_interior_walls_lose_their_openings_in_the_glb() {
    let Some(dir) = std::env::var_os("RVT_PROJECT_CORPUS_DIR").map(PathBuf::from) else {
        eprintln!("skipping: RVT_PROJECT_CORPUS_DIR is not set");
        return;
    };
    let path = dir.join("2024_Core_Interior.rvt");
    if !path.exists() {
        eprintln!("skipping: no 2024_Core_Interior.rvt");
        return;
    }
    let mut rf = RevitFile::open(&path).expect("open");
    // The export the viewer and `rvt-gltf` draw: saved meshes by default.
    let mut model = run_export(&mut rf, &ExportOptions::default())
        .expect("export")
        .model;

    // As exported: a host drawn from its saved graphics is as Revit cut it.
    let exported = drawn_volumes(&model);
    let saved = drawn_volumes(&without_openings(&model));
    assert!(!model.display_bodies.is_empty(), "hosts drawn as saved");
    for host in model.display_bodies.keys() {
        assert_eq!(exported.get(host), saved.get(host), "host {host} cut twice");
    }

    // Without the saved graphics, each host's own body is cut.
    model.display_bodies.clear();
    let whole = without_openings(&model);

    let cut = drawn_volumes(&model);
    let drawn_whole = drawn_volumes(&whole);
    assert_eq!(
        cut.keys().collect::<Vec<_>>(),
        drawn_whole.keys().collect::<Vec<_>>(),
        "the same elements are drawn"
    );

    // Every element an opening voids, and its openings' volume: a door's or
    // window's cut, and an outline swept through its host.
    let area = |outline: &[(f64, f64)]| {
        let n = outline.len();
        (0..n)
            .map(|i| {
                let (a, b) = (outline[i], outline[(i + 1) % n]);
                a.0 * b.1 - b.0 * a.1
            })
            .sum::<f64>()
            .abs()
            / 2.0
    };
    let mut hosts: BTreeMap<usize, f64> = BTreeMap::new();
    for (index, entity) in model.entities.iter().enumerate() {
        let (host, volume) = match entity {
            IfcEntity::BuildingElement {
                host_element_index: Some(host),
                extrusion: Some(extrusion),
                ..
            } => {
                let opening = model.opening_cuts.get(&index);
                let x = opening.map_or(extrusion.width_feet, |c| c.x_dim_feet);
                let y = opening.map_or(extrusion.depth_feet, |c| c.y_dim_feet);
                let z = opening
                    .and_then(|c| c.z_range_feet)
                    .map_or(extrusion.height_feet, |[_, h]| h);
                (*host, x * y * z)
            }
            IfcEntity::VoidOpening {
                host,
                outline_feet,
                depth_feet,
                ..
            }
            | IfcEntity::HostedCutOpening {
                host,
                outline_feet,
                depth_feet,
                ..
            } => (*host, area(outline_feet) * depth_feet),
            IfcEntity::WallProfileOpening {
                host,
                outline_feet,
                thickness_feet,
                ..
            }
            | IfcEntity::WallCutOpening {
                host,
                outline_feet,
                thickness_feet,
                ..
            } => (*host, area(outline_feet) * thickness_feet),
            _ => continue,
        };
        *hosts.entry(host).or_insert(0.0) += volume;
    }
    // The floors and shading devices draw their sketch's holes already: only
    // the walls lose anything.
    let is_wall = |index: &usize| matches!(&model.entities[*index], IfcEntity::BuildingElement { ifc_type, .. } if ifc_type == "IFCWALL");
    let walls: BTreeMap<usize, f64> = hosts
        .iter()
        .filter(|(index, _)| is_wall(index))
        .map(|(&index, &volume)| (index, volume))
        .collect();
    assert_eq!(
        walls.len(),
        93,
        "walls an opening voids, as in Revit's export"
    );
    assert_eq!(
        hosts.len(),
        93 + 42 + 20,
        "with the floors and shading devices"
    );

    let mut changed = Vec::new();
    for (index, &volume) in &cut {
        let before = drawn_whole[index];
        if (volume - before).abs() > 1e-6 * before.abs().max(1.0) {
            assert!(
                volume < before,
                "entity {index} grew from {before} to {volume} cubic feet"
            );
            changed.push(*index);
        }
    }
    assert_eq!(
        changed,
        walls.keys().copied().collect::<Vec<_>>(),
        "exactly the voided walls change"
    );
    for (host, opened) in &walls {
        let lost = drawn_whole[host] - cut[host];
        assert!(
            (lost - opened).abs() <= 1e-3 * opened.max(1.0),
            "wall {host} lost {lost} cubic feet where its openings hold {opened}"
        );
    }
}

fn element(ifc_type: &str, at: [f64; 3], size: [f64; 3], host: Option<usize>) -> IfcEntity {
    IfcEntity::BuildingElement {
        ifc_type: ifc_type.into(),
        name: ifc_type.into(),
        type_guid: None,
        predefined_type: None,
        storey_index: None,
        material_index: None,
        property_set: None,
        location_feet: Some(at),
        rotation_radians: Some(0.0),
        extrusion: Some(Extrusion::rectangle(size[0], size[1], size[2])),
        host_element_index: host,
        material_layer_set_index: None,
        material_profile_set_index: None,
        solid_shape: None,
        representation_map_index: None,
    }
}

/// A 10 by 1 by 8 foot wall with a 3 by 4 foot window through it, 2 feet up.
fn wall_with_window() -> IfcModel {
    IfcModel {
        entities: vec![
            element("IFCWALL", [0.0; 3], [10.0, 1.0, 8.0], None),
            element("IFCWINDOW", [0.0, 0.0, 2.0], [3.0, 1.0, 4.0], Some(0)),
        ],
        ..Default::default()
    }
}

/// A closed 10 by 1 by 8 foot box, the wall's body as triangles.
fn wall_box() -> (Vec<[f64; 3]>, Vec<BrepTriangle>) {
    let vertices = [0.0, 8.0]
        .into_iter()
        .flat_map(|z| {
            [
                [-5.0, -0.5, z],
                [5.0, -0.5, z],
                [5.0, 0.5, z],
                [-5.0, 0.5, z],
            ]
        })
        .collect();
    let quads = [
        [0, 1, 5, 4],
        [2, 3, 7, 6],
        [0, 3, 2, 1],
        [4, 5, 6, 7],
        [1, 2, 6, 5],
        [3, 0, 4, 7],
    ];
    let triangles = quads
        .into_iter()
        .flat_map(|[a, b, c, d]| [BrepTriangle(a, b, c), BrepTriangle(a, c, d)])
        .collect();
    (vertices, triangles)
}

/// The floats of an accessor, `width` to an entry.
fn floats(doc: &GltfDocument, bin: &[u8], accessor: usize, width: usize) -> Vec<Vec<f64>> {
    let accessor = &doc.accessors[accessor];
    let base = doc.buffer_views[accessor.buffer_view].byte_offset + accessor.byte_offset;
    let at = |i: usize| f32::from_le_bytes(bin[base + 4 * i..][..4].try_into().unwrap());
    (0..accessor.count)
        .map(|i| (0..width).map(|k| f64::from(at(width * i + k))).collect())
        .collect()
}

/// An accessor's 16-bit indices.
fn indices(doc: &GltfDocument, bin: &[u8], accessor: usize) -> Vec<usize> {
    let accessor = &doc.accessors[accessor];
    assert_eq!(accessor.component_type, 5123);
    let base = doc.buffer_views[accessor.buffer_view].byte_offset + accessor.byte_offset;
    (0..accessor.count)
        .map(|i| u16::from_le_bytes(bin[base + 2 * i..][..2].try_into().unwrap()) as usize)
        .collect()
}

#[test]
fn a_cut_wall_shows_its_own_edges_and_the_openings_and_no_seam() {
    let model = wall_with_window();
    let (doc, bin) = build_gltf(&model);
    let volume = drawn_volumes(&model)[&0];
    assert!((volume - (80.0 - 12.0)).abs() < 1e-4, "drawn {volume}");
    let mesh = doc.nodes[0].mesh.expect("the wall is drawn");
    let lines = doc.meshes[mesh]
        .primitives
        .iter()
        .find(|p| p.mode == 1)
        .expect("feature edges");
    let points = floats(&doc, &bin, lines.attributes["POSITION"], 3);
    let length: f64 = indices(&doc, &bin, lines.indices.expect("indexed"))
        .chunks_exact(2)
        .map(|e| {
            let (a, b) = (&points[e[0]], &points[e[1]]);
            (0..3).map(|k| (a[k] - b[k]).powi(2)).sum::<f64>().sqrt()
        })
        .sum();
    // The box's twelve edges, the hole's outline on each face, and its four
    // corners through the wall.
    let expected = 4.0 * (10.0 + 1.0 + 8.0) + 2.0 * 2.0 * (3.0 + 4.0) + 4.0;
    assert!((length - expected).abs() < 1e-3, "{length} feet of edges");
}

#[test]
fn a_host_drawn_from_its_saved_graphics_is_not_cut_again() {
    let mut model = wall_with_window();
    let (vertices_feet, triangles) = wall_box();
    model.display_bodies.insert(
        0,
        SolidShape::TriangulatedFaceSet {
            vertices_feet,
            triangles,
            face_materials: Vec::new(),
            uvs: Vec::new(),
        },
    );
    assert!((drawn_volumes(&model)[&0] - 80.0).abs() < 1e-4);
}

#[test]
fn a_cut_body_keeps_its_face_materials_and_texture_coordinates() {
    let mut model = wall_with_window();
    // The start of a JPEG: the writer only carries the image.
    let image = || MaterialTexture::new(vec![0xFF, 0xD8, 0xFF, 0xE0, 0, 0], None, None);
    model.materials = ["Front", "Back"]
        .map(|name| MaterialInfo {
            name: name.into(),
            color_packed: Some(255),
            transparency: None,
            texture: image(),
        })
        .to_vec();
    let (vertices_feet, triangles) = wall_box();
    // Texture coordinates that run along the wall and up it, on every face.
    let uvs = vertices_feet.iter().map(|p| [p[0] / 7.0, p[2] / 3.0]);
    let uvs = uvs.collect::<Vec<_>>();
    if let IfcEntity::BuildingElement { solid_shape, .. } = &mut model.entities[0] {
        *solid_shape = Some(SolidShape::TriangulatedFaceSet {
            vertices_feet,
            triangles,
            face_materials: [[0; 2], [1; 2], [0; 2], [0; 2], [0; 2], [0; 2]].concat(),
            uvs,
        });
    }
    assert!((drawn_volumes(&model)[&0] - 68.0).abs() < 1e-4);
    let (doc, bin) = build_gltf(&model);
    let mesh = &doc.meshes[doc.nodes[0].mesh.expect("drawn")];
    let mut drawn = BTreeMap::new();
    for primitive in mesh.primitives.iter().filter(|p| p.mode == 4) {
        let material = &doc.materials[primitive.material.expect("a material")];
        let points = floats(&doc, &bin, primitive.attributes["POSITION"], 3);
        drawn.insert(material.name.clone().expect("named"), points.clone());
        let Some(&uv) = primitive.attributes.get("TEXCOORD_0") else {
            continue;
        };
        for (p, uv) in points.iter().zip(floats(&doc, &bin, uv, 2)) {
            // glTF counts `v` down from the image's top edge.
            let expected = [p[0] / 7.0, 1.0 - p[2] / 3.0];
            assert!(
                (0..2).all(|k| (uv[k] - expected[k]).abs() < 1e-5),
                "{uv:?} at {p:?}"
            );
        }
    }
    // Each face in its own material, and the reveals, on a body of several, in
    // the element's own colour.
    assert_eq!(
        drawn.keys().map(String::as_str).collect::<Vec<_>>(),
        ["Back", "Category IFCWALL", "Front"]
    );
    assert!(drawn["Back"].iter().all(|p| (p[1] - 0.5).abs() < 1e-6));
    assert_eq!(
        mesh.primitives
            .iter()
            .filter(|p| p.attributes.contains_key("TEXCOORD_0"))
            .count(),
        4,
        "the front and the back, triangles and edges"
    );
}

#[test]
fn a_mapped_wall_with_an_opening_leaves_its_map_and_the_others_share_it() {
    // Three walls draw one map, turned a quarter turn into each wall's frame;
    // the first has a window, which is in the wall's frame.
    let mut model = wall_with_window();
    model.representation_maps = vec![RepresentationMap {
        name: None,
        shape: SolidShape::ExtrudedArea(Extrusion::rectangle(1.0, 10.0, 8.0)),
        origin_feet: [0.0; 3],
        plan: Vec::new(),
    }];
    model
        .entities
        .push(element("IFCWALL", [0.0, 20.0, 0.0], [10.0, 1.0, 8.0], None));
    model
        .entities
        .push(element("IFCWALL", [0.0, 40.0, 0.0], [10.0, 1.0, 8.0], None));
    let quarter_turn = [
        [0.0, -1.0, 0.0, 0.0],
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
    ];
    for index in [0, 2, 3] {
        if let IfcEntity::BuildingElement {
            representation_map_index,
            ..
        } = &mut model.entities[index]
        {
            *representation_map_index = Some(0);
        }
        model.instancing.targets.insert(index, quarter_turn);
    }
    assert!((drawn_volumes(&model)[&0] - 68.0).abs() < 1e-4);
    let (doc, _) = build_gltf(&model);
    let instanced: Vec<_> = doc
        .nodes
        .iter()
        .filter(|n| n.extensions.is_some())
        .collect();
    assert_eq!(instanced.len(), 1);
    let members = &instanced[0].extras.as_ref().expect("extras").instances;
    assert_eq!(
        members.iter().map(|m| m.entity_index).collect::<Vec<_>>(),
        [2, 3]
    );
}

#[test]
fn equal_cut_walls_share_one_mesh_and_rooms_keep_their_scene() {
    let mut model = wall_with_window();
    model
        .entities
        .push(element("IFCWALL", [0.0, 20.0, 0.0], [10.0, 1.0, 8.0], None));
    model.entities.push(element(
        "IFCWINDOW",
        [0.0, 20.0, 2.0],
        [3.0, 1.0, 4.0],
        Some(2),
    ));
    model.entities.push(element(
        "IFCSPACE",
        [0.0, 10.0, 0.0],
        [10.0, 9.0, 8.0],
        None,
    ));
    let (doc, _) = build_gltf(&model);
    let positions = |entity: usize| {
        let node = doc.nodes.iter().find(|n| {
            n.mesh.is_some() && n.extras.as_ref().is_some_and(|e| e.entity_index == entity)
        });
        let mesh = node.and_then(|n| n.mesh).expect("drawn");
        doc.meshes[mesh].primitives[0].attributes["POSITION"]
    };
    assert_eq!(positions(0), positions(2), "one mesh, two walls");
    let scenes: Vec<_> = doc.scenes.iter().map(|s| s.name.as_deref()).collect();
    assert_eq!(scenes, [None, Some("with rooms")]);
    assert_eq!(doc.scene, Some(0));
    let rooms = &doc.nodes[doc.scenes[1].nodes[1]];
    assert_eq!(rooms.name.as_deref(), Some("rooms"));
    assert_eq!(rooms.children.len(), 1);
}

/// The area vector of the drawn triangles, zero for a closed body, and the
/// volume, of the first element.
fn closed_volume(model: &IfcModel) -> ([f64; 3], f64) {
    let (doc, bin) = build_gltf(model);
    let mesh = &doc.meshes[doc.nodes[0].mesh.expect("drawn")];
    let mut sum = [0.0; 3];
    for primitive in mesh.primitives.iter().filter(|p| p.mode == 4) {
        let points = floats(&doc, &bin, primitive.attributes["POSITION"], 3);
        for t in indices(&doc, &bin, primitive.indices.expect("indexed")).chunks_exact(3) {
            let [a, b, c] = [0, 1, 2].map(|k| &points[t[k]]);
            for (k, sum) in sum.iter_mut().enumerate() {
                let (i, j) = ((k + 1) % 3, (k + 2) % 3);
                *sum += (b[i] - a[i]) * (c[j] - a[j]) - (b[j] - a[j]) * (c[i] - a[i]);
            }
        }
    }
    (sum, drawn_volumes(model)[&0])
}

#[test]
fn openings_that_overlap_and_share_a_side_leave_the_body_closed() {
    // A 20 by 20 by 1 foot slab with a 4 by 4 shaft, a second 6 by 2 one that
    // shares its left and lower sides, and a third against its right side.
    let shaft = |x: f64, y: f64, w: f64, d: f64| IfcEntity::VoidOpening {
        host: 0,
        tag: String::new(),
        name: String::new(),
        outline_feet: vec![(x, y), (x + w, y), (x + w, y + d), (x, y + d)],
        depth_feet: 1.0,
    };
    let shafts = [
        shaft(0.0, 0.0, 4.0, 4.0),
        shaft(0.0, 0.0, 6.0, 2.0),
        shaft(4.0, 2.0, 1.0, 2.0),
    ];
    for order in [[0, 1, 2], [2, 1, 0], [1, 2, 0]] {
        let mut entities = vec![element("IFCSLAB", [0.0; 3], [20.0, 20.0, 1.0], None)];
        entities.extend(order.map(|i| shafts[i].clone()));
        let model = IfcModel {
            entities,
            ..Default::default()
        };
        let (area, volume) = closed_volume(&model);
        assert!(area.iter().all(|a| a.abs() < 1e-4), "open: {area:?}");
        // 16 and 12 square feet less the 8 they share, and 2 more.
        assert!((volume - (400.0 - 22.0)).abs() < 1e-3, "{volume}");
    }
}

#[test]
fn an_opening_that_ends_where_two_solids_of_its_host_meet_leaves_it_closed() {
    // The wall as two solids that meet at the window's left side.
    let mut model = wall_with_window();
    let solid = |from: f64, to: f64| SolidShape::PlacedExtrusion {
        profile: ProfileDef::ArbitraryClosed {
            points: vec![(from, -0.5), (to, -0.5), (to, 0.5), (from, 0.5)],
        },
        origin_feet: [0.0; 3],
        axis: [0.0, 0.0, 1.0],
        ref_direction: [1.0, 0.0, 0.0],
        depth_feet: 8.0,
    };
    if let IfcEntity::BuildingElement { solid_shape, .. } = &mut model.entities[0] {
        *solid_shape = Some(SolidShape::Compound(vec![
            solid(-5.0, -1.5),
            solid(-1.5, 5.0),
        ]));
    }
    let (area, volume) = closed_volume(&model);
    assert!(area.iter().all(|a| a.abs() < 1e-4), "open: {area:?}");
    assert!((volume - 68.0).abs() < 1e-3, "{volume}");
}

/// A 10 by 10 by 1 slab voided by an opening element of `profile`, set `up`
/// from the slab's bottom and `height` tall.
fn voided_slab(size: [f64; 3], up: f64, height: f64, profile: ProfileDef) -> IfcModel {
    let mut opening = element(
        "IFCOPENINGELEMENT",
        [0.0, 0.0, up],
        [1.0, 1.0, height],
        Some(0),
    );
    if let IfcEntity::BuildingElement {
        extrusion: Some(extrusion),
        ..
    } = &mut opening
    {
        extrusion.profile_override = Some(profile);
    }
    IfcModel {
        entities: vec![element("IFCSLAB", [0.0; 3], size, None), opening],
        ..Default::default()
    }
}

fn square(side: f64) -> Vec<(f64, f64)> {
    let h = side / 2.0;
    vec![(-h, -h), (h, -h), (h, h), (-h, h)]
}

#[test]
fn an_opening_buried_in_its_host_leaves_a_cavity() {
    let profile = ProfileDef::ArbitraryClosed {
        points: square(2.0),
    };
    let model = voided_slab([10.0, 10.0, 1.0], 0.25, 0.5, profile);
    let volume = drawn_volumes(&model)[&0];
    assert!((volume - 98.0).abs() < 1e-3, "{volume}");
}

#[test]
fn a_small_opening_through_a_wide_thin_plate_is_cut() {
    let profile = ProfileDef::ArbitraryClosed {
        points: square(0.1),
    };
    let model = voided_slab([22.0, 22.0, 0.05], 0.0, 0.05, profile);
    let removed = 22.0 * 22.0 * 0.05 - drawn_volumes(&model)[&0];
    assert!((removed - 5e-4).abs() < 5e-5, "{removed}");
}

#[test]
fn a_hollow_openings_middle_stays() {
    let profile = ProfileDef::ArbitraryWithVoids {
        points: square(4.0),
        voids: vec![square(2.0)],
    };
    let model = voided_slab([10.0, 10.0, 1.0], 0.0, 1.0, profile);
    let volume = drawn_volumes(&model)[&0];
    assert!((volume - 88.0).abs() < 1e-3, "{volume}");
}
