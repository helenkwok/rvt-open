//! A solid of flat faces whose edges miss one corner by up to 0.03 mm (1e-4 ft) is closed
//! there, where three planes meet and one edge records the point on both its sides.
//! Checked on generated face graphs through the public graphics decode.

use rvt::research::native_parameters::ObjectGraph;
use rvt::research::native_saved_mesh::{GraphicsMeshes, graphics, planar_corner_wanted};
use serde_json::{Value, json};
use std::collections::BTreeMap;

type Xyz = [f64; 3];

fn sub(a: Xyz, b: Xyz) -> Xyz {
    std::array::from_fn(|k| a[k] - b[k])
}
fn dot(a: Xyz, b: Xyz) -> f64 {
    (0..3).map(|k| a[k] * b[k]).sum()
}
fn cross(a: Xyz, b: Xyz) -> Xyz {
    std::array::from_fn(|k| a[(k + 1) % 3] * b[(k + 2) % 3] - a[(k + 2) % 3] * b[(k + 1) % 3])
}
fn unit(a: Xyz) -> Xyz {
    let length = dot(a, a).sqrt();
    a.map(|v| v / length)
}

struct Solid {
    points: Vec<Xyz>,
    /// Vertex indices of each face, counterclockwise seen from outside.
    faces: Vec<Vec<usize>>,
}

/// A prism over a regular `sides`-gon: `sides + 2` faces.
fn prism(sides: usize) -> Solid {
    let ring = |z: f64| {
        (0..sides).map(move |i| {
            let a = i as f64 / sides as f64 * std::f64::consts::TAU;
            [10. * a.cos(), 10. * a.sin(), z]
        })
    };
    let mut faces: Vec<Vec<usize>> = (0..sides)
        .map(|i| {
            let j = (i + 1) % sides;
            vec![i, j, j + sides, i + sides]
        })
        .collect();
    faces.push((0..sides).rev().collect());
    faces.push((sides..2 * sides).collect());
    Solid {
        points: ring(0.).chain(ring(3.)).collect(),
        faces,
    }
}

/// The face graph of `solid`. `moved` shifts, in the face's plane parameters, one face's
/// stored copy of the edge end at vertex `corner`: `(face, other vertex of the edge, how
/// many times gap)`.
/// `stations` interior points are stored on every edge.
fn graph(
    solid: &Solid,
    corner: usize,
    moved: &[(usize, usize, f64)],
    gap: f64,
    stations: usize,
) -> ObjectGraph {
    let reference = |i: usize| json!({"pointer_token": i + 1, "offset": 0});
    let faces = solid.faces.len();
    // Object 0 is the carrier, then face, plane and loop of each face, then the edges.
    let face_id = |f: usize| 1 + 3 * f;
    let mut edges = BTreeMap::<(usize, usize), [Option<usize>; 2]>::new();
    for (f, ring) in solid.faces.iter().enumerate() {
        for (&a, &b) in ring.iter().zip(ring.iter().cycle().skip(1)) {
            edges.entry((a.min(b), a.max(b))).or_default()[usize::from(a > b)] = Some(f);
        }
    }
    let ids: BTreeMap<_, _> = edges
        .keys()
        .enumerate()
        .map(|(i, &key)| (key, 1 + 3 * faces + i))
        .collect();
    let frames: Vec<(Xyz, Xyz, Xyz)> = solid
        .faces
        .iter()
        .map(|ring| {
            let [a, b, c] = [ring[0], ring[1], ring[2]].map(|i| solid.points[i]);
            let normal = unit(cross(sub(b, a), sub(c, b)));
            let x = unit(sub(b, a));
            (a, x, cross(normal, x))
        })
        .collect();
    let mut objects = vec![(
        "Geometry",
        json!({"m_pFaces": (0..faces).map(|f| reference(face_id(f))).collect::<Vec<_>>()}),
    )];
    for (f, ring) in solid.faces.iter().enumerate() {
        let (origin, x, y) = frames[f];
        objects.push((
            "Face",
            json!({
                "m_pFirstLoop": reference(face_id(f) + 2), "m_pSurf": reference(face_id(f) + 1),
                "m_faceRegions": [], "m_faceFlags_v9": 0, "m_renderStyleId": 0,
            }),
        ));
        objects.push((
            "Plane",
            json!({"m_origin": origin, "m_xVec": x, "m_yVec": y, "m_orientFlag": true}),
        ));
        let (a, b) = (ring[0], ring[1]);
        objects.push((
            "EdgeLoop",
            json!({
                "m_pFace": reference(face_id(f)), "m_next": reference(ids[&(a.min(b), a.max(b))]),
                "m_nextLoop": {"pointer_token": 0, "offset": 0}, "m_open": false,
            }),
        ));
    }
    for (&(low, high), sides) in &edges {
        let sides = sides.map(|f| f.expect("every edge has two faces"));
        let sample = |t: f64| {
            let p: Xyz = std::array::from_fn(|k| {
                solid.points[low][k] * (1. - t) + solid.points[high][k] * t
            });
            let uv = sides.map(|f| {
                let (origin, x, y) = frames[f];
                let mut uv = [dot(sub(p, origin), x), dot(sub(p, origin), y)];
                let other = if low == corner { high } else { low };
                let at_corner = (t == 0. && low == corner) || (t == 1. && high == corner);
                if at_corner && let Some(m) = moved.iter().find(|m| (m.0, m.1) == (f, other)) {
                    uv[0] += m.2 * gap;
                }
                uv
            });
            json!({ "uv": uv })
        };
        let next = sides.map(|f| {
            let ring = &solid.faces[f];
            let n = ring.len();
            let i = (0..n)
                .find(|&i| {
                    let (a, b) = (ring[i], ring[(i + 1) % n]);
                    (a.min(b), a.max(b)) == (low, high)
                })
                .expect("edge on its face");
            let (a, b) = (ring[(i + 1) % n], ring[(i + 2) % n]);
            if i + 1 == n {
                reference(face_id(f) + 2)
            } else {
                reference(ids[&(a.min(b), a.max(b))])
            }
        });
        objects.push((
            "Edge",
            json!({
                "m_pFace": sides.map(|f| reference(face_id(f))),
                "m_next": next,
                "m_firstAndLastEdgePnts": [sample(0.), sample(1.)],
                "m_interiorEdgePnts": (1..=stations)
                    .map(|i| sample(i as f64 / (stations + 1) as f64))
                    .collect::<Vec<_>>(),
            }),
        ));
    }
    let objects: Vec<Value> = objects
        .into_iter()
        .enumerate()
        .map(|(i, (class, fields))| {
            json!({
                "class_tag": 0, "class_name": class, "token": i + 1,
                "start": 0, "fields_end": 0, "fields": fields,
            })
        })
        .collect();
    serde_json::from_value(json!({"consumed_bytes": 0, "objects": objects, "edges": []}))
        .expect("generated face graph")
}

/// The face at vertex 0 that the gap is put in, and the ends of its two edges there.
fn one_face_off(solid: &Solid) -> Vec<(usize, usize, f64)> {
    let (f, ring) = solid
        .faces
        .iter()
        .enumerate()
        .find(|(_, ring)| ring.contains(&0))
        .expect("a face at vertex 0");
    let i = ring.iter().position(|&v| v == 0).expect("vertex 0");
    let n = ring.len();
    vec![(f, ring[(i + 1) % n], 1.), (f, ring[(i + n - 1) % n], 1.)]
}

/// Triangle edges not met by one running the other way, vertices equal within 1e-9 ft.
fn open_edges(meshes: &GraphicsMeshes) -> usize {
    let at = |p: Xyz| p.map(|v| (v * 1e9).round() as i64);
    let mut edges = BTreeMap::<_, i64>::new();
    for mesh in &meshes.primitives {
        for t in &mesh.triangles {
            let [a, b, c] = t.map(|i| at(mesh.vertices[i as usize]));
            for (from, to) in [(a, b), (b, c), (c, a)] {
                *edges.entry((from.min(to), from.max(to))).or_default() +=
                    if from < to { 1 } else { -1 };
            }
        }
    }
    edges.values().filter(|balance| **balance != 0).count()
}

fn decode(
    solid: &Solid,
    moved: &[(usize, usize, f64)],
    gap: f64,
    stations: usize,
) -> GraphicsMeshes {
    let meshes = graphics(&graph(solid, 0, moved, gap, stations));
    assert!(meshes.diagnostics.is_empty(), "{:?}", meshes.diagnostics);
    assert_eq!(meshes.primitives.len(), solid.faces.len());
    meshes
}

/// How far the decoded vertex furthest from any of the solid's corners is from it.
fn furthest_from_corners(solid: &Solid, meshes: &GraphicsMeshes) -> f64 {
    meshes
        .primitives
        .iter()
        .flat_map(|m| &m.vertices)
        .map(|&v| {
            solid
                .points
                .iter()
                .map(|&p| dot(sub(v, p), sub(v, p)).sqrt())
                .fold(f64::INFINITY, f64::min)
        })
        .fold(0., f64::max)
}

/// The mesh is left as the faces decode it: open, with the moved end still in it.
fn assert_kept(solid: &Solid, meshes: &GraphicsMeshes, gap: f64) {
    assert!(open_edges(meshes) > 0, "shell was closed");
    let off = furthest_from_corners(solid, meshes);
    assert!(
        (off - gap).abs() < 1e-9,
        "moved end {off} not kept at {gap}"
    );
}

#[test]
fn a_corner_gap_of_at_most_0_03_mm_is_closed() {
    for sides in [3, 4] {
        let solid = prism(sides);
        let meshes = decode(&solid, &one_face_off(&solid), 5e-5, 0);
        assert_eq!(open_edges(&meshes), 0);
        assert!(furthest_from_corners(&solid, &meshes) < 1e-9);
    }
}

#[test]
fn two_ends_off_the_corner_in_opposite_directions_are_closed() {
    // Each end is within 1e-4 ft of the corner, but they are 1.6e-4 ft apart.
    for sides in [3, 4] {
        let solid = prism(sides);
        let mut moved = one_face_off(&solid);
        for (first, second) in [(1., -1.), (-1., 1.)] {
            (moved[0].2, moved[1].2) = (first, second);
            let meshes = decode(&solid, &moved, 8e-5, 0);
            assert_eq!(open_edges(&meshes), 0);
            assert!(furthest_from_corners(&solid, &meshes) < 1e-9);
        }
    }
}

#[test]
fn ends_near_each_other_but_one_too_far_from_the_corner_are_not_closed() {
    // 1.82e-4 ft apart, with one end 1.4e-4 ft from the corner.
    let solid = prism(4);
    let mut moved = one_face_off(&solid);
    for (first, second) in [(1., -0.3), (-0.3, 1.)] {
        (moved[0].2, moved[1].2) = (first, second);
        let meshes = decode(&solid, &moved, 1.4e-4, 0);
        assert!(open_edges(&meshes) > 0, "shell was closed");
    }
}

#[test]
fn edges_are_looked_at_only_for_a_face_count_the_repair_takes() {
    let solid = prism(4);
    let mut open = decode(&solid, &one_face_off(&solid), 2e-4, 0).primitives;
    let closed = decode(&solid, &[], 0., 0).primitives;
    for faces in [4, 128] {
        assert!(planar_corner_wanted(faces, &open), "{faces} faces");
        assert!(!planar_corner_wanted(faces, &closed), "{faces} faces");
    }
    // A triangle on a vertex that is not there: looking at its edges would panic.
    open[0].triangles.push([u32::MAX; 3]);
    let looked = |faces| std::panic::catch_unwind(|| planar_corner_wanted(faces, &open));
    for faces in [4, 128] {
        assert!(looked(faces).is_err(), "{faces} faces: edges not looked at");
    }
    for faces in [0, 3, 129, 1_000_000] {
        assert!(matches!(looked(faces), Ok(false)), "{faces} faces");
    }
}

#[test]
fn a_wider_gap_keeps_the_mesh_as_decoded() {
    let solid = prism(4);
    let meshes = decode(&solid, &one_face_off(&solid), 2e-4, 0);
    assert_kept(&solid, &meshes, 2e-4);
}

#[test]
fn a_corner_no_edge_records_on_both_sides_is_not_closed() {
    let solid = prism(4);
    let mut moved = one_face_off(&solid);
    // The third edge at the corner is between the other two faces: move one of its sides.
    let face = moved[0].0;
    let near = [moved[0].1, moved[1].1];
    let (other_face, third) = solid
        .faces
        .iter()
        .enumerate()
        .filter(|(f, ring)| *f != face && ring.contains(&0))
        .find_map(|(f, ring)| {
            let n = ring.len();
            let i = ring.iter().position(|&v| v == 0)?;
            [ring[(i + 1) % n], ring[(i + n - 1) % n]]
                .into_iter()
                .find(|v| !near.contains(v))
                .map(|v| (f, v))
        })
        .expect("a third edge at the corner");
    moved.push((other_face, third, 1.));
    let meshes = decode(&solid, &moved, 5e-5, 0);
    assert_kept(&solid, &meshes, 5e-5);
}

#[test]
fn a_solid_that_does_not_close_is_left_as_decoded() {
    // The graph needs two faces on every edge, so the missing face is left out of the
    // carrier's list alone: the shell it lists cannot close.
    let solid = prism(4);
    let mut graph = serde_json::to_value(graph(&solid, 0, &one_face_off(&solid), 5e-5, 0))
        .expect("graph value");
    graph["objects"][0]["fields"]["m_pFaces"]
        .as_array_mut()
        .expect("face list")
        .pop();
    let graph: ObjectGraph = serde_json::from_value(graph).expect("open carrier");
    let meshes = graphics(&graph);
    assert_eq!(meshes.primitives.len(), solid.faces.len() - 1);
    let off = furthest_from_corners(&solid, &meshes);
    assert!((off - 5e-5).abs() < 1e-9, "moved end {off}");
}

#[test]
fn a_carrier_past_128_faces_is_left_as_decoded() {
    let at_bound = prism(126);
    let meshes = decode(&at_bound, &one_face_off(&at_bound), 5e-5, 0);
    assert_eq!(open_edges(&meshes), 0);
    let past = prism(127);
    let meshes = decode(&past, &one_face_off(&past), 5e-5, 0);
    assert_kept(&past, &meshes, 5e-5);
}

#[test]
fn a_carrier_past_2048_edge_points_is_left_as_decoded() {
    // A box's 12 edges are stored twice each: 24 * (stations + 2) points.
    let solid = prism(4);
    let meshes = decode(&solid, &one_face_off(&solid), 5e-5, 83);
    assert_eq!(open_edges(&meshes), 0);
    let meshes = decode(&solid, &one_face_off(&solid), 5e-5, 84);
    assert!(open_edges(&meshes) > 0, "shell was closed");
}

/// Dev builds turn `unstable-research` on, so the measurement switch is read. It is set
/// for a child process of this test binary, never for this one.
#[test]
fn research_builds_can_switch_the_repair_off() {
    const CHILD: &str = "RVT_PLANAR_CORNER_TEST_CHILD";
    if std::env::var_os(CHILD).is_some() {
        let solid = prism(4);
        let meshes = decode(&solid, &one_face_off(&solid), 5e-5, 0);
        assert_kept(&solid, &meshes, 5e-5);
        println!("repair was off");
        return;
    }
    let name = format!(
        "{}::research_builds_can_switch_the_repair_off",
        module_path!().split_once("::").map_or("", |(_, m)| m)
    );
    let name = name.trim_start_matches("::");
    let output = std::process::Command::new(std::env::current_exe().expect("test binary"))
        .args(["--exact", name, "--nocapture"])
        .env(CHILD, "1")
        .env("RVT_RESEARCH_PLANAR_CORNER", "0")
        .output()
        .expect("run the test again");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(output.status.success(), "{stdout}");
    assert!(stdout.contains("repair was off"), "{stdout}");
}
