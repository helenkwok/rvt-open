//! A plane and a surface of revolution that share a trim edge meet along it: where the
//! revolution leaves the plane at one saved end of the edge, by less than the anchor
//! limit, both faces draw the plane's saved point there and the same points between, so
//! the two meshes have one boundary. Checked on a generated face graph (a section of a
//! unit cylinder written as a revolution over a line) through the ordinary face entry
//! point; and on Autodesk's public 2023 and 2024 basic sample projects
//! (`RVT_REVIT_2023_DIR`, `RVT_REVIT_2024_DIR`, from the download host, see
//! `research/autodesk-sample-projects.tsv`), whose revolutions' chord edges all go
//! through the anchor check and which must still export whole with their Saved bodies.
//! Skips the real files when they are absent. A plane cutting a cylinder obliquely shares
//! the points where the cylinder's strips cross the cut (generated graph).

use rvt::research::native_parameters::ObjectGraph;
use rvt::research::native_saved_mesh::{FaceMesh, face};
use serde_json::{Value, json};
use std::collections::BTreeMap;

const TOLERANCE: f64 = 1e-7;

fn reference(index: Option<usize>) -> Value {
    json!({"pointer_token": index.map_or(0, |value| value + 1), "offset": 0})
}

fn face_fields(surface: usize, ring: usize) -> Value {
    json!({
        "m_pFirstLoop": reference(Some(ring)),
        "m_pSurf": reference(Some(surface)),
        "m_faceRegions": [],
        "m_faceFlags_v9": 0,
        "m_renderStyleId": 0,
    })
}

fn ring_fields(owner: usize, start: usize) -> Value {
    json!({
        "m_pFace": reference(Some(owner)),
        "m_next": reference(Some(start)),
        "m_nextLoop": reference(None),
        "m_open": false,
    })
}

fn edge_fields(
    owners: [Option<usize>; 2],
    successors: [Option<usize>; 2],
    samples: &[[[f64; 2]; 2]],
) -> Value {
    let point = |uv| json!({"uv": uv});
    json!({
        "m_pFace": owners.map(reference),
        "m_next": successors.map(reference),
        "m_firstAndLastEdgePnts": [point(samples[0]), point(*samples.last().unwrap())],
        "m_interiorEdgePnts": samples[1..samples.len() - 1].iter().copied().map(point).collect::<Vec<_>>(),
    })
}

fn single_sided(owner: usize, successor: usize, from: [f64; 2], to: [f64; 2]) -> Value {
    edge_fields(
        [Some(owner), None],
        [Some(successor), None],
        &[[from, [0., 0.]], [to, [0., 0.]]],
    )
}

fn object_graph<const N: usize>(records: [(&str, Value); N]) -> ObjectGraph {
    let objects: Vec<_> = records
        .into_iter()
        .enumerate()
        .map(|(index, (class, fields))| {
            json!({
                "class_tag": 0, "class_name": class, "token": index + 1,
                "start": 0, "fields_end": 0, "fields": fields,
            })
        })
        .collect();
    serde_json::from_value(json!({"consumed_bytes": 0, "objects": objects, "edges": []}))
        .expect("generated face graph")
}

fn distance(a: [f64; 3], b: [f64; 3]) -> f64 {
    let [dx, dy, dz] = std::array::from_fn(|axis| a[axis] - b[axis]);
    dx.hypot(dy).hypot(dz)
}

const PLANE_FACE: usize = 0;
const REV_FACE: usize = 1;
const PLANE: usize = 2;
const REV: usize = 3;
const PROFILE: usize = 4;
const PLANE_LOOP: usize = 5;
const REV_LOOP: usize = 6;
const SHARED: usize = 7;
const PLANE_IN: usize = 8;
const PLANE_OUT: usize = 9;
const REV_RIGHT: usize = 10;
const REV_TOP: usize = 11;
const REV_LEFT: usize = 12;

/// A section of a unit cylinder written as a surface of revolution over a line.
/// The three planar samples are the projection of the revolution samples. With
/// `stitched`, the revolution's loop starts at the edge before the shared one, whose end
/// lies 5e-8 from the shared edge's start: the loop keeps that end, not the shared one.
fn model(heights: [f64; 3], reverse_record: bool, stitched: bool) -> (ObjectGraph, [[f64; 3]; 3]) {
    let angles = [0.0_f64, 0.4, 1.0];
    let plane = angles.map(|u| [u.cos(), u.sin()]);
    let curved = std::array::from_fn::<_, 3, _>(|index| [angles[index], heights[index]]);
    let mut shared = std::array::from_fn::<_, 3, _>(|index| [plane[index], curved[index]]);
    let mut faces = [Some(PLANE_FACE), Some(REV_FACE)];
    let mut successors = [Some(PLANE_IN), Some(REV_RIGHT)];
    if reverse_record {
        shared.reverse();
        for sample in &mut shared {
            sample.swap(0, 1);
        }
        faces.swap(0, 1);
        successors.swap(0, 1);
    }
    let objects = [
        ("Face", face_fields(PLANE, PLANE_LOOP)),
        ("Face", face_fields(REV, REV_LOOP)),
        (
            "Plane",
            json!({
                "m_origin": [0., 0., 0.], "m_xVec": [1., 0., 0.],
                "m_yVec": [0., 1., 0.], "m_orientFlag": false,
            }),
        ),
        (
            "SurfRev",
            json!({
                "m_center": [0., 0., 0.], "m_xVec": [1., 0., 0.],
                "m_yVec": [0., 1., 0.], "m_zVec": [0., 0., 1.],
                "m_orientFlag": true, "m_Envelope": {"m_corners": [[0., 0.], [1., 1.]]},
                "m_pProfileCurve": reference(Some(PROFILE)),
            }),
        ),
        (
            "GLine",
            json!({"m_origin": [1., 0., 0.], "m_dirVec": [0., 0., 1.], "m_endParams": [0., 1.]}),
        ),
        ("EdgeLoop", ring_fields(PLANE_FACE, SHARED)),
        (
            "EdgeLoop",
            ring_fields(REV_FACE, if stitched { REV_LEFT } else { SHARED }),
        ),
        ("Edge", edge_fields(faces, successors, &shared)),
        (
            "Edge",
            single_sided(PLANE_FACE, PLANE_OUT, plane[2], [0., 0.]),
        ),
        (
            "Edge",
            single_sided(PLANE_FACE, PLANE_LOOP, [0., 0.], plane[0]),
        ),
        ("Edge", single_sided(REV_FACE, REV_TOP, curved[2], [1., 1.])),
        (
            "Edge",
            single_sided(
                REV_FACE,
                if stitched { REV_LOOP } else { REV_LEFT },
                [1., 1.],
                [0., 1.],
            ),
        ),
        (
            "Edge",
            single_sided(
                REV_FACE,
                if stitched { SHARED } else { REV_LOOP },
                [0., 1.],
                [
                    curved[0][0] + if stitched { 5e-8 } else { 0. },
                    curved[0][1],
                ],
            ),
        ),
    ];
    (object_graph(objects), plane.map(|[x, y]| [x, y, 0.]))
}
struct ChordSegment {
    ends: [[f64; 3]; 2],
    forward: bool,
}

/// Inspect emitted triangle edges independently of the subdivision helper.
fn chain_on_span(mesh: &FaceMesh, first: [f64; 3], last: [f64; 3]) -> Vec<ChordSegment> {
    let axis: [_; 3] = std::array::from_fn(|k| last[k] - first[k]);
    let length_squared = axis.iter().map(|d| d * d).sum::<f64>();
    let slack = TOLERANCE / length_squared.sqrt();
    let parameter = |point: [f64; 3]| -> Option<f64> {
        let t = (0..3).map(|k| (point[k] - first[k]) * axis[k]).sum::<f64>() / length_squared;
        let projected = std::array::from_fn(|k| first[k] + t * axis[k]);
        ((-slack..=1. + slack).contains(&t) && distance(point, projected) <= TOLERANCE).then_some(t)
    };
    let mut uses = BTreeMap::new();
    for &[a, b, c] in &mesh.triangles {
        for (i, j) in [(a, b), (b, c), (c, a)] {
            let (count, _) = uses.entry((i.min(j), i.max(j))).or_insert((0, [i, j]));
            *count += 1;
        }
    }
    let mut segments = Vec::new();
    for (count, [i, j]) in uses.into_values() {
        if count != 1 {
            continue;
        }
        let a = mesh.vertices[i as usize];
        let b = mesh.vertices[j as usize];
        if let (Some(s), Some(t)) = (parameter(a), parameter(b)) {
            assert!((s - t).abs() > slack, "collapsed chord segment");
            let forward = s < t;
            let ends = if forward { [a, b] } else { [b, a] };
            segments.push((s.min(t), ChordSegment { ends, forward }));
        }
    }
    segments.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
    let mut previous = first;
    for (_, ChordSegment { ends: [a, b], .. }) in &segments {
        assert!(
            distance(previous, *a) <= TOLERANCE,
            "crack along saved chord"
        );
        previous = *b;
    }
    assert!(
        distance(previous, last) <= TOLERANCE,
        "incomplete saved chord"
    );
    segments.into_iter().map(|(_, segment)| segment).collect()
}

#[test]
fn synthetic_plane_and_revolution_share_trim_subdivision() {
    // The revolution leaves the plane at the edge's first saved point only.
    for (reverse_record, stitched) in [(false, false), (true, false), (false, true)] {
        let (graph, saved) = model([0.0002, 0., 0.], reverse_record, stitched);
        let revolution = face(&graph, REV_FACE).unwrap().unwrap();
        let plane = face(&graph, PLANE_FACE).unwrap().unwrap();
        let mut counts = [0, 0];
        for span in saved.windows(2) {
            let planar = chain_on_span(&plane, span[0], span[1]);
            let curved = chain_on_span(&revolution, span[0], span[1]);
            counts[0] += planar.len();
            counts[1] += curved.len();
            assert_eq!(planar.len(), curved.len());
            for (pair, other) in planar.iter().zip(&curved) {
                assert!(distance(pair.ends[0], other.ends[0]) <= TOLERANCE);
                assert!(distance(pair.ends[1], other.ends[1]) <= TOLERANCE);
                assert_ne!(
                    pair.forward, other.forward,
                    "shared chord has the same traversal"
                );
            }
            // The boundary does not depend on the revolution's winding.
            let mut reversed = revolution.clone();
            for triangle in &mut reversed.triangles {
                triangle.swap(1, 2);
            }
            let flipped = chain_on_span(&reversed, span[0], span[1]);
            assert_eq!(flipped.len(), planar.len());
            for ((stock, flipped), planar) in curved.iter().zip(flipped).zip(&planar) {
                assert_eq!(stock.ends, flipped.ends);
                assert_eq!(planar.forward, flipped.forward);
            }
        }
        assert!(
            counts[1] > 2,
            "fixture must contain inserted curved vertices"
        );
        println!(
            "reverse_record {reverse_record}, stitched {stitched}: planar segments {}, revolution segments {}",
            counts[0], counts[1]
        );
    }
    // A gap at the limit or beyond, at an interior sample, or at both ends is not
    // anchored: the plane keeps its saved points and the revolution its own end.
    for (case, heights) in [
        ("too_wide", [0.0005, 0., 0.]),
        ("interior", [0., 0.0002, 0.]),
        ("two_ends", [0.0002, 0., 0.0002]),
    ] {
        let (graph, saved) = model(heights, false, false);
        let revolution = face(&graph, REV_FACE).unwrap().unwrap();
        let plane = face(&graph, PLANE_FACE).unwrap().unwrap();
        for span in saved.windows(2) {
            assert_eq!(
                chain_on_span(&plane, span[0], span[1]).len(),
                1,
                "{case}: plane left its saved points"
            );
        }
        let at_end = revolution
            .vertices
            .iter()
            .any(|&point| distance(point, saved[0]) <= TOLERANCE);
        assert_eq!(at_end, heights[0] == 0., "{case}: revolution end moved");
    }
}

/// A plane `z = SLOPE x` cutting a unit cylinder about `z` obliquely, the two faces sharing
/// the cut between `u` 0 and 1, saved at three samples. With `disagree`, the plane's
/// middle sample lies 1e-5 ft off the cylinder's. Returns the graph and the saved points.
const SLOPE: f64 = 0.5;
const CYL_FACE: usize = 1;
fn oblique_model(disagree: bool) -> (ObjectGraph, [[f64; 3]; 3]) {
    const CYL: usize = 3;
    const PLANE_LOOP: usize = 4;
    const CYL_LOOP: usize = 5;
    const SHARED: usize = 6;
    const PLANE_IN: usize = 7;
    const PLANE_OUT: usize = 8;
    const CYL_RIGHT: usize = 9;
    const CYL_BOTTOM: usize = 10;
    const CYL_LEFT: usize = 11;
    let scale = SLOPE.hypot(1.);
    let angles = [0.0_f64, 0.4, 1.0];
    let mut plane = angles.map(|u| [scale * u.cos(), u.sin()]);
    if disagree {
        plane[1][1] += 1e-5;
    }
    let curved = angles.map(|u| [u, SLOPE * u.cos()]);
    let shared: [_; 3] = std::array::from_fn(|i| [plane[i], curved[i]]);
    let objects = [
        ("Face", face_fields(PLANE, PLANE_LOOP)),
        ("Face", face_fields(CYL, CYL_LOOP)),
        (
            "Plane",
            json!({
                "m_origin": [0., 0., 0.], "m_xVec": [1. / scale, 0., SLOPE / scale],
                "m_yVec": [0., 1., 0.], "m_orientFlag": true,
            }),
        ),
        (
            "CylSurf",
            json!({
                "m_center": [0., 0., 0.], "m_radius": 1., "m_xVec": [1., 0., 0.],
                "m_yVec": [0., 1., 0.], "m_zVec": [0., 0., 1.], "m_orientFlag": true,
                "m_Envelope": {"m_corners": [[0., -1.], [1., 1.]]},
            }),
        ),
        ("EdgeLoop", ring_fields(PLANE_FACE, SHARED)),
        ("EdgeLoop", ring_fields(CYL_FACE, SHARED)),
        (
            "Edge",
            edge_fields(
                [Some(PLANE_FACE), Some(CYL_FACE)],
                [Some(PLANE_IN), Some(CYL_RIGHT)],
                &shared,
            ),
        ),
        (
            "Edge",
            single_sided(PLANE_FACE, PLANE_OUT, plane[2], [0., 0.]),
        ),
        (
            "Edge",
            single_sided(PLANE_FACE, PLANE_LOOP, [0., 0.], plane[0]),
        ),
        (
            "Edge",
            single_sided(CYL_FACE, CYL_BOTTOM, curved[2], [1., -1.]),
        ),
        (
            "Edge",
            single_sided(CYL_FACE, CYL_LEFT, [1., -1.], [0., -1.]),
        ),
        (
            "Edge",
            single_sided(CYL_FACE, CYL_LOOP, [0., -1.], curved[0]),
        ),
    ];
    let saved = angles.map(|u| [u.cos(), u.sin(), SLOPE * u.cos()]);
    (object_graph(objects), saved)
}

fn on_cut(p: [f64; 3]) -> bool {
    (p[2] - SLOPE * p[0]).abs() <= TOLERANCE && (p[0].hypot(p[1]) - 1.).abs() <= TOLERANCE
}

/// The mesh's boundary segments on the cut, in order of angle, as directed point pairs.
fn cut_chain(mesh: &FaceMesh) -> Vec<[[f64; 3]; 2]> {
    let key = |p: [f64; 3]| p.map(|c| (c * 1e8).round() as i64);
    let mut uses = BTreeMap::new();
    for t in &mesh.triangles {
        for (i, j) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
            let (a, b) = (mesh.vertices[i as usize], mesh.vertices[j as usize]);
            if on_cut(a) && on_cut(b) {
                let (ka, kb) = (key(a), key(b));
                let entry = uses.entry((ka.min(kb), ka.max(kb))).or_insert((0, [a, b]));
                entry.0 += 1;
            }
        }
    }
    let angle = |p: [f64; 3]| p[1].atan2(p[0]);
    let mut chain: Vec<_> = uses
        .into_values()
        .filter(|(count, _)| *count == 1)
        .map(|(_, ends)| ends)
        .collect();
    chain.sort_by(|a, b| (angle(a[0]) + angle(a[1])).total_cmp(&(angle(b[0]) + angle(b[1]))));
    chain
}

#[test]
fn synthetic_plane_and_oblique_cylinder_share_strip_crossings() {
    let (graph, saved) = oblique_model(false);
    let cylinder = face(&graph, CYL_FACE).unwrap().unwrap();
    let plane = face(&graph, PLANE_FACE).unwrap().unwrap();
    let curved = cut_chain(&cylinder);
    let planar = cut_chain(&plane);
    println!(
        "plane segments {}, cylinder segments {}",
        planar.len(),
        curved.len()
    );
    assert!(planar.len() > 2, "the plane must take the strip crossings");
    assert_eq!(planar.len(), curved.len());
    let low = |s: &[[f64; 3]; 2]| {
        if s[0][1].atan2(s[0][0]) < s[1][1].atan2(s[1][0]) {
            (s[0], s[1], true)
        } else {
            (s[1], s[0], false)
        }
    };
    let mut previous = saved[0];
    for (p, c) in planar.iter().zip(&curved) {
        let (pa, pb, pf) = low(p);
        let (ca, cb, cf) = low(c);
        assert!(distance(pa, ca) <= TOLERANCE && distance(pb, cb) <= TOLERANCE);
        assert_ne!(pf, cf, "shared segment has the same traversal");
        assert!(distance(previous, pa) <= TOLERANCE, "crack along the cut");
        previous = pb;
    }
    assert!(distance(previous, saved[2]) <= TOLERANCE, "incomplete cut");

    // Samples that disagree keep both faces on the saved samples: the plane draws its two
    // chords and the cylinder adds no point on the cut.
    let (graph, saved) = oblique_model(true);
    let cylinder = face(&graph, CYL_FACE).unwrap().unwrap();
    let plane = face(&graph, PLANE_FACE).unwrap().unwrap();
    assert!(
        plane.vertices.iter().filter(|p| on_cut(**p)).count() <= 3,
        "a refused edge must keep the plane on its saved samples"
    );
    assert!(
        cylinder
            .vertices
            .iter()
            .filter(|p| on_cut(**p))
            .all(|p| saved.iter().any(|s| distance(*p, *s) <= TOLERANCE)),
        "a refused edge must keep the cylinder on its saved samples"
    );
}

#[test]
fn public_basic_samples_keep_their_saved_bodies() {
    use rvt::ifc::{ExportOptions, run_export};
    for (year, variable) in [(2023, "RVT_REVIT_2023_DIR"), (2024, "RVT_REVIT_2024_DIR")] {
        let Some(directory) = std::env::var_os(variable) else {
            eprintln!("skipping: {variable} is not set");
            continue;
        };
        let path = std::path::PathBuf::from(directory).join("rac_basic_sample_project.rvt");
        if !path.is_file() {
            eprintln!("skipping: public sample rac_basic_sample_project.rvt {year} is unavailable");
            continue;
        }
        let mut file = rvt::RevitFile::open(&path).expect("open the public sample");
        let run =
            run_export(&mut file, &ExportOptions::default()).expect("export the public sample");
        assert!(
            run.unread.is_empty(),
            "{year}: public sample export is incomplete"
        );
        let diagnostics = serde_json::to_value(&run.diagnostics).expect("diagnostics as JSON");
        let saved = diagnostics
            .pointer("/exported/body_sources/saved_graphics_mesh")
            .and_then(Value::as_u64)
            .unwrap_or(0);
        assert!(saved > 0, "{year}: no Saved body drawn");
        println!("{year}: {saved} Saved bodies");
    }
}
