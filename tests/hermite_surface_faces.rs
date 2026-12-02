//! A face on Revit's `HermiteSurf`, a grid of bicubic Hermite cells, is read, evaluated and
//! meshed by the ordinary face entry point. A bicubic Hermite cell whose nodes hold a
//! surface's exact point, tangents and mixed derivative reproduces any surface that is cubic
//! in each parameter, so a generated surface `(u, v, f(u, v))` with such an `f` checks the
//! evaluator to rounding, its normal, its end cells continued over an envelope wider than its
//! node lines, and that a face trimmed to the whole grid, or to a triangle inside it, is
//! meshed on the surface over exactly its trim. A periodic surface and a node array that is
//! not the grid's are refused. The steps hold a cell within the chord after a node line where
//! the curvature starts afresh, and across a cell's diagonal where both axes bend it; two
//! Hermite faces, or a Hermite face and a trimmed surface of revolution, draw a shared edge
//! through the same points.

use rvt::research::native_parameters::ObjectGraph;
use rvt::research::native_parametric_surface::ParametricSurface;
use rvt::research::native_saved_mesh::face;
use serde_json::{Value, json};

const U: [f64; 3] = [0., 0.4, 1.];
const V: [f64; 3] = [0., 0.7, 1.5];

/// The height of the generated surface and its derivatives along `u`, `v` and both.
fn f(u: f64, v: f64) -> [f64; 4] {
    [
        0.3 * u * u * v - 0.2 * v * v * v + 0.1 * u * v + 0.05 * u * u * u,
        0.6 * u * v + 0.1 * v + 0.15 * u * u,
        0.3 * u * u - 0.6 * v * v + 0.1 * u,
        0.6 * u + 0.1,
    ]
}

fn reference(index: Option<usize>) -> Value {
    json!({"pointer_token": index.map_or(0, |value| value + 1), "offset": 0})
}

fn surface_fields(periodic: [bool; 2], drop_node: bool) -> Value {
    surface_over([[U[0], V[0]], [U[2], V[2]]], periodic, drop_node)
}

fn surface_over(envelope: [[f64; 2]; 2], periodic: [bool; 2], drop_node: bool) -> Value {
    let mut nodes = Vec::new();
    for &v in &V {
        for &u in &U {
            let [z, zu, zv, zuv] = f(u, v);
            nodes.push(json!({
                "m_iPoint": [u, v, z],
                "m_iTangent": [[1., 0., zu], [0., 1., zv]],
                "m_iMixedDer": [0., 0., zuv],
            }));
        }
    }
    if drop_node {
        nodes.pop();
    }
    json!({
        "m_Envelope": {"m_corners": envelope},
        "m_orientFlag": true,
        "m_periodic": periodic,
        "m_constructedOK": true,
        "m_uParams": U,
        "m_vParams": V,
        "m_NodeArray": nodes,
    })
}

fn object_graph(records: Vec<(&str, Value)>) -> ObjectGraph {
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

/// A face on the generated surface trimmed to the closed polygon `trim` (in `u`, `v`), each
/// side one edge with no face on its other side. Objects: the face, the surface, the loop,
/// then the edges.
fn face_graph(trim: &[[f64; 2]], surface: Value) -> ObjectGraph {
    let n = trim.len();
    let mut records = vec![
        (
            "Face",
            json!({
                "m_pFirstLoop": reference(Some(2)),
                "m_pSurf": reference(Some(1)),
                "m_faceRegions": [],
                "m_faceFlags_v9": 0,
                "m_renderStyleId": 0,
            }),
        ),
        ("HermiteSurf", surface),
        (
            "EdgeLoop",
            json!({
                "m_pFace": reference(Some(0)),
                "m_next": reference(Some(3)),
                "m_nextLoop": reference(None),
                "m_open": false,
            }),
        ),
    ];
    for i in 0..n {
        let (a, b) = (trim[i], trim[(i + 1) % n]);
        let next = if i + 1 == n { 2 } else { 4 + i };
        records.push((
            "Edge",
            json!({
                "m_pFace": [reference(Some(0)), reference(None)],
                "m_next": [reference(Some(next)), reference(None)],
                "m_firstAndLastEdgePnts": [{"uv": [a, [0., 0.]]}, {"uv": [b, [0., 0.]]}],
                "m_interiorEdgePnts": [],
            }),
        ));
    }
    object_graph(records)
}

fn on_surface(p: [f64; 3]) -> f64 {
    (p[2] - f(p[0], p[1])[0]).abs()
}

/// The area of the surface over the part of the envelope `inside` accepts, by the midpoint
/// rule on a fine grid.
fn surface_area(inside: impl Fn(f64, f64) -> bool) -> f64 {
    let n = 1200;
    let (du, dv) = ((U[2] - U[0]) / n as f64, (V[2] - V[0]) / n as f64);
    let mut area = 0.;
    for i in 0..n {
        for j in 0..n {
            let (u, v) = (U[0] + (i as f64 + 0.5) * du, V[0] + (j as f64 + 0.5) * dv);
            if inside(u, v) {
                let [_, zu, zv, _] = f(u, v);
                area += (1. + zu * zu + zv * zv).sqrt() * du * dv;
            }
        }
    }
    area
}

/// The area of the mesh projected on the `u`, `v` plane, which is the generated surface's
/// own parameter plane: a mesh that covers its trim once has the trim's area there.
fn plan_area(vertices: &[[f64; 3]], triangles: &[[u32; 3]]) -> f64 {
    triangles
        .iter()
        .map(|t| {
            let [p, q, r] = t.map(|i| vertices[i as usize]);
            0.5 * ((q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0])).abs()
        })
        .sum()
}

fn mesh_area(vertices: &[[f64; 3]], triangles: &[[u32; 3]]) -> f64 {
    triangles
        .iter()
        .map(|t| {
            let [p, q, r] = t.map(|i| vertices[i as usize]);
            let a: [f64; 3] = std::array::from_fn(|k| q[k] - p[k]);
            let b: [f64; 3] = std::array::from_fn(|k| r[k] - p[k]);
            let c = [
                a[1] * b[2] - a[2] * b[1],
                a[2] * b[0] - a[0] * b[2],
                a[0] * b[1] - a[1] * b[0],
            ];
            0.5 * (c[0] * c[0] + c[1] * c[1] + c[2] * c[2]).sqrt()
        })
        .sum()
}

#[test]
fn hermite_surface_reproduces_a_bicubic_surface_and_its_normal() {
    let g = face_graph(
        &[[U[0], V[0]], [U[2], V[0]], [U[2], V[2]], [U[0], V[2]]],
        surface_fields([false, false], false),
    );
    let surface = ParametricSurface::read(&g, 1).expect("HermiteSurf reads");
    for i in 0..=20 {
        for j in 0..=20 {
            let (u, v) = (f64::from(i) / 20., 1.5 * f64::from(j) / 20.);
            let p = surface.evaluate(u, v).expect("inside the envelope");
            assert!((p[0] - u).abs() < 1e-12 && (p[1] - v).abs() < 1e-12);
            assert!(on_surface(p) < 1e-12, "({u}, {v}) leaves the surface");
            let [_, zu, zv, _] = f(u, v);
            let l = (1. + zu * zu + zv * zv).sqrt();
            let want = [-zu / l, -zv / l, 1. / l];
            let n = surface.normal(u, v).expect("regular surface");
            assert!((0..3).all(|k| (n[k] - want[k]).abs() < 1e-12));
        }
    }
    assert!(surface.evaluate(1.1, 0.5).is_err(), "outside the envelope");
}

#[test]
fn hermite_surface_continues_its_end_cells_over_a_wider_envelope() {
    // the envelope reaches past the node lines on every side: the end cells continue
    let envelope = [[-0.2, -0.1], [1.25, 1.6]];
    let g = face_graph(
        &[[-0.2, -0.1], [1.25, -0.1], [1.25, 1.6], [-0.2, 1.6]],
        surface_over(envelope, [false, false], false),
    );
    let surface = ParametricSurface::read(&g, 1).expect("HermiteSurf reads");
    for (u, v) in [
        (-0.2, -0.1),
        (1.25, 1.6),
        (-0.1, 0.8),
        (1.1, 1.55),
        (0.5, -0.05),
    ] {
        let p = surface.evaluate(u, v).expect("inside the envelope");
        assert!((p[0] - u).abs() < 1e-12 && (p[1] - v).abs() < 1e-12);
        assert!(on_surface(p) < 1e-12, "({u}, {v}) leaves the surface");
    }
    let mesh = face(&g, 0).expect("meshed").expect("bounded face");
    assert!(mesh.vertices.iter().all(|p| on_surface(*p) < 1e-12));
    let plan = plan_area(&mesh.vertices, &mesh.triangles);
    assert!((plan - 1.45 * 1.7).abs() < 1e-9, "plan area {plan}");
}

#[test]
fn hermite_face_trimmed_to_its_grid_is_meshed_on_the_surface() {
    let g = face_graph(
        &[[U[0], V[0]], [U[2], V[0]], [U[2], V[2]], [U[0], V[2]]],
        surface_fields([false, false], false),
    );
    let mesh = face(&g, 0).expect("meshed").expect("bounded face");
    assert!(!mesh.triangles.is_empty());
    assert!(mesh.vertices.iter().all(|p| on_surface(*p) < 1e-12));
    // the corners and the node lines are vertices
    for &u in &U {
        for &v in &V {
            assert!(
                mesh.vertices
                    .iter()
                    .any(|p| (p[0] - u).abs() < 1e-12 && (p[1] - v).abs() < 1e-12),
                "no vertex at node ({u}, {v})"
            );
        }
    }
    let plan = plan_area(&mesh.vertices, &mesh.triangles);
    assert!((plan - 1.5).abs() < 1e-9, "plan area {plan}");
    let want = surface_area(|_, _| true);
    let got = mesh_area(&mesh.vertices, &mesh.triangles);
    // flat triangles within the mesher's 0.001 ft chord of the surface fall short of its area
    assert!(
        got < want && (want - got) / want < 5e-4,
        "area {got} against {want}"
    );
    // the triangles face the surface's own side
    let [p, q, r] = mesh.triangles[0].map(|i| mesh.vertices[i as usize]);
    let a: [f64; 3] = std::array::from_fn(|k| q[k] - p[k]);
    let b: [f64; 3] = std::array::from_fn(|k| r[k] - p[k]);
    assert!(a[0] * b[1] - a[1] * b[0] > 0.);
}

#[test]
fn hermite_face_trimmed_to_a_triangle_is_meshed_inside_it() {
    let tri = [[0.1, 0.1], [0.9, 0.3], [0.3, 1.4]];
    let g = face_graph(&tri, surface_fields([false, false], false));
    let mesh = face(&g, 0).expect("meshed").expect("bounded face");
    assert!(mesh.vertices.iter().all(|p| on_surface(*p) < 1e-12));
    let side = |a: [f64; 2], b: [f64; 2], u: f64, v: f64| {
        (b[0] - a[0]) * (v - a[1]) - (b[1] - a[1]) * (u - a[0])
    };
    let inside = |u: f64, v: f64| (0..3).all(|i| side(tri[i], tri[(i + 1) % 3], u, v) >= -1e-12);
    assert!(mesh.vertices.iter().all(|p| inside(p[0], p[1])));
    // the strips cover the triangle once; their long thin triangles tilt across the curved
    // surface, so the area in space is not compared here
    let plan = plan_area(&mesh.vertices, &mesh.triangles);
    assert!((plan - 0.5).abs() < 1e-9, "plan area {plan}");
}

#[test]
fn periodic_or_short_hermite_surfaces_are_refused() {
    let trim = [[U[0], V[0]], [U[2], V[0]], [U[2], V[2]], [U[0], V[2]]];
    for (periodic, drop_node) in [
        ([true, false], false),
        ([false, true], false),
        ([false, false], true),
    ] {
        let g = face_graph(&trim, surface_fields(periodic, drop_node));
        assert!(ParametricSurface::read(&g, 1).is_err());
        assert!(face(&g, 0).is_err());
    }
}

/// Fields of a Hermite surface over the node lines `us` and `vs`, the envelope their own
/// range, whose node at `(u, v)` is `node(u, v)`: the point, the two tangents and the mixed
/// derivative.
fn hermite_fields(us: &[f64], vs: &[f64], node: impl Fn(f64, f64) -> [[f64; 3]; 4]) -> Value {
    let mut nodes = Vec::new();
    for &v in vs {
        for &u in us {
            let [p, du, dv, twist] = node(u, v);
            nodes.push(json!({
                "m_iPoint": p, "m_iTangent": [du, dv], "m_iMixedDer": twist,
            }));
        }
    }
    let last = |k: &[f64]| k[k.len() - 1];
    json!({
        "m_Envelope": {"m_corners": [[us[0], vs[0]], [last(us), last(vs)]]},
        "m_orientFlag": true,
        "m_periodic": [false, false],
        "m_constructedOK": true,
        "m_uParams": us,
        "m_vParams": vs,
        "m_NodeArray": nodes,
    })
}

/// The greatest gap between the surface and the chord across each piece of `lattice` along
/// `u` at height `v`, sampled at nine places in each piece.
fn chord_gap_along_u(surface: &ParametricSurface, lattice: &[f64], v: f64) -> f64 {
    let z = |u: f64| surface.evaluate(u, v).expect("inside")[2];
    let mut gap = 0.0_f64;
    for w in lattice.windows(2) {
        for i in 1..10 {
            let s = f64::from(i) / 10.;
            let u = w[0] + (w[1] - w[0]) * s;
            gap = gap.max((z(u) - (z(w[0]) * (1. - s) + z(w[1]) * s)).abs());
        }
    }
    gap
}

#[test]
fn hermite_steps_bound_the_cell_after_a_node_line() {
    // flat before u = 0.5 and x^3 - 1.5 x^2 (x = u - 0.5) after it: both cells end flat at the
    // node line, so the second derivative is 0 at every end but the right cell's start (-3)
    let us = [0., 0.5, 1.];
    let z = |u: f64| {
        let x = (u - 0.5).max(0.);
        (x * x * x - 1.5 * x * x, 3. * x * x - 3. * x)
    };
    let g = face_graph(
        &[[0., 0.], [1., 0.], [1., 1.], [0., 1.]],
        hermite_fields(&us, &[0., 1.], |u, v| {
            let (h, hu) = z(u);
            [[u, v, h], [1., 0., hu], [0., 1., 0.], [0., 0., 0.]]
        }),
    );
    let surface = ParametricSurface::read(&g, 1).expect("HermiteSurf reads");
    let chord = 0.001;
    let [nu, _] = surface
        .hermite_steps([0., 0.], [1., 1.], chord)
        .expect("Hermite steps");
    // the mesher's lattice: the equal steps with the node line
    let mut lattice: Vec<f64> = (0..=nu).map(|i| i as f64 / nu as f64).collect();
    lattice.push(0.5);
    lattice.sort_by(f64::total_cmp);
    lattice.dedup_by(|a, b| (*a - *b).abs() < 1e-12);
    let gap = chord_gap_along_u(&surface, &lattice, 0.5);
    assert!(gap <= chord, "{nu} steps leave a gap of {gap} ft");
}

#[test]
fn hermite_steps_share_one_budget_between_the_axes() {
    // u^2 + v^2 bends a cell's diagonal by the bends along both axes together
    let g = face_graph(
        &[[0., 0.], [1., 0.], [1., 1.], [0., 1.]],
        hermite_fields(&[0., 1.], &[0., 1.], |u, v| {
            [
                [u, v, u * u + v * v],
                [1., 0., 2. * u],
                [0., 1., 2. * v],
                [0., 0., 0.],
            ]
        }),
    );
    let surface = ParametricSurface::read(&g, 1).expect("HermiteSurf reads");
    let chord = 0.001;
    let [nu, nv] = surface
        .hermite_steps([0., 0.], [1., 1.], chord)
        .expect("Hermite steps");
    let (hu, hv) = (1. / nu as f64, 1. / nv as f64);
    let z = |u: f64, v: f64| surface.evaluate(u, v).expect("inside")[2];
    // both diagonals of the first cell, at their midpoints (the surface bends the same in
    // every cell)
    let mid = z(hu / 2., hv / 2.);
    let gaps = [
        (mid - (z(0., 0.) + z(hu, hv)) / 2.).abs(),
        (mid - (z(hu, 0.) + z(0., hv)) / 2.).abs(),
    ];
    assert!(
        gaps.iter().all(|g| *g <= chord),
        "[{nu}, {nv}] steps leave gaps {gaps:?}"
    );
}

/// Two faces on Hermite surfaces trimmed to `[0, 1]^2` sharing the edge `u = 1` of the
/// first (`u = 0` of the second). Objects: face A, surface A, loop A, face B, surface B,
/// loop B, the shared edge, then A's other three edges and B's.
fn two_face_graph(a: Value, b: Value) -> ObjectGraph {
    let face = |surface: usize, first_loop: usize| {
        json!({
            "m_pFirstLoop": reference(Some(first_loop)),
            "m_pSurf": reference(Some(surface)),
            "m_faceRegions": [],
            "m_faceFlags_v9": 0,
            "m_renderStyleId": 0,
        })
    };
    let edge_loop = |face: usize, first: usize| {
        json!({
            "m_pFace": reference(Some(face)),
            "m_next": reference(Some(first)),
            "m_nextLoop": reference(None),
            "m_open": false,
        })
    };
    let plain = |face: usize, next: usize, p: [f64; 2], q: [f64; 2]| {
        json!({
            "m_pFace": [reference(Some(face)), reference(None)],
            "m_next": [reference(Some(next)), reference(None)],
            "m_firstAndLastEdgePnts": [{"uv": [p, [0., 0.]]}, {"uv": [q, [0., 0.]]}],
            "m_interiorEdgePnts": [],
        })
    };
    object_graph(vec![
        ("Face", face(1, 2)),
        ("HermiteSurf", a),
        ("EdgeLoop", edge_loop(0, 7)),
        ("Face", face(4, 5)),
        ("HermiteSurf", b),
        ("EdgeLoop", edge_loop(3, 10)),
        (
            "Edge",
            json!({
                "m_pFace": [reference(Some(0)), reference(Some(3))],
                "m_next": [reference(Some(8)), reference(Some(5))],
                "m_firstAndLastEdgePnts": [
                    {"uv": [[1., 0.], [0., 0.]]}, {"uv": [[1., 1.], [0., 1.]]}
                ],
                "m_interiorEdgePnts": [],
            }),
        ),
        ("Edge", plain(0, 6, [0., 0.], [1., 0.])),
        ("Edge", plain(0, 9, [1., 1.], [0., 1.])),
        ("Edge", plain(0, 2, [0., 1.], [0., 0.])),
        ("Edge", plain(3, 11, [0., 0.], [1., 0.])),
        ("Edge", plain(3, 12, [1., 0.], [1., 1.])),
        ("Edge", plain(3, 6, [1., 1.], [0., 1.])),
    ])
}

#[test]
fn hermite_faces_step_a_shared_curved_edge_alike() {
    // A = (u, v, v^2) bends little along the edge; B = (1 + u, v, (1 + 3u) v^2) bends more
    // across it, so on its own B would step the shared edge x = 1 far finer than A
    let a = hermite_fields(&[0., 1.], &[0., 1.], |u, v| {
        [[u, v, v * v], [1., 0., 0.], [0., 1., 2. * v], [0., 0., 0.]]
    });
    let b = hermite_fields(&[0., 1.], &[0., 1.], |u, v| {
        [
            [1. + u, v, (1. + 3. * u) * v * v],
            [1., 0., 3. * v * v],
            [0., 1., 2. * (1. + 3. * u) * v],
            [0., 0., 6. * v],
        ]
    });
    let g = two_face_graph(a, b);
    let edge_vs = |fi: usize| {
        let mesh = face(&g, fi).expect("meshed").expect("bounded face");
        let mut vs: Vec<f64> = mesh
            .vertices
            .iter()
            .filter(|p| (p[0] - 1.).abs() < 1e-12)
            .map(|p| p[1])
            .collect();
        vs.sort_by(f64::total_cmp);
        vs.dedup_by(|x, y| (*x - *y).abs() < 1e-9);
        vs
    };
    let (va, vb) = (edge_vs(0), edge_vs(3));
    assert!(va.len() > 2, "A draws the edge through {} points", va.len());
    assert_eq!(
        va.len(),
        vb.len(),
        "A and B step the shared edge differently"
    );
    assert!(va.iter().zip(&vb).all(|(x, y)| (x - y).abs() < 1e-9));
}

#[test]
fn hermite_face_takes_a_trimmed_revolutions_edge_points() {
    // a turn of 1.2 of a unit cylinder, (cos u, sin u, v), trimmed with a slanted top so it is
    // no rectangle, above a Hermite face B whose top edge v = 1 runs along the cylinder's foot
    // for u in [0, 1]: B = (cos u, sin u, v - 1) at its nodes, so a cubic close to the arc. The
    // revolution steps the arc in equal angles over its 1.2 turn, which B's own equal steps
    // over [0, 1] miss, and the edge saves only its ends
    let b = hermite_fields(&[0., 1.], &[0., 1.], |u, v| {
        let (s, c) = u.sin_cos();
        [[c, s, v - 1.], [-s, c, 0.], [0., 0., 1.], [0., 0., 0.]]
    });
    let plain = |face: usize, next: usize, p: [f64; 2], q: [f64; 2]| {
        json!({
            "m_pFace": [reference(Some(face)), reference(None)],
            "m_next": [reference(Some(next)), reference(None)],
            "m_firstAndLastEdgePnts": [{"uv": [p, [0., 0.]]}, {"uv": [q, [0., 0.]]}],
            "m_interiorEdgePnts": [],
        })
    };
    let face_record = |surface: usize, first_loop: usize| {
        json!({
            "m_pFirstLoop": reference(Some(first_loop)),
            "m_pSurf": reference(Some(surface)),
            "m_faceRegions": [],
            "m_faceFlags_v9": 0,
            "m_renderStyleId": 0,
        })
    };
    let edge_loop = |face: usize, first: usize| {
        json!({
            "m_pFace": reference(Some(face)),
            "m_next": reference(Some(first)),
            "m_nextLoop": reference(None),
            "m_open": false,
        })
    };
    // objects: the revolution's face, surface, profile and loop; B's face, surface and loop;
    // the shared edge; the revolution's other four edges, then B's three
    let g = object_graph(vec![
        ("Face", face_record(1, 3)),
        (
            "SurfRev",
            json!({
                "m_center": [0., 0., 0.], "m_xVec": [1., 0., 0.],
                "m_yVec": [0., 1., 0.], "m_zVec": [0., 0., 1.],
                "m_orientFlag": true, "m_Envelope": {"m_corners": [[0., 0.], [1.2, 1.]]},
                "m_pProfileCurve": reference(Some(2)),
            }),
        ),
        (
            "GLine",
            json!({"m_origin": [1., 0., 0.], "m_dirVec": [0., 0., 1.], "m_endParams": [0., 1.]}),
        ),
        ("EdgeLoop", edge_loop(0, 7)),
        ("Face", face_record(5, 6)),
        ("HermiteSurf", b),
        ("EdgeLoop", edge_loop(4, 12)),
        (
            "Edge",
            json!({
                "m_pFace": [reference(Some(0)), reference(Some(4))],
                "m_next": [reference(Some(8)), reference(Some(14))],
                "m_firstAndLastEdgePnts": [
                    {"uv": [[0., 0.], [0., 1.]]}, {"uv": [[1., 0.], [1., 1.]]}
                ],
                "m_interiorEdgePnts": [],
            }),
        ),
        ("Edge", plain(0, 9, [1., 0.], [1.2, 0.])),
        ("Edge", plain(0, 10, [1.2, 0.], [1.2, 1.])),
        ("Edge", plain(0, 11, [1.2, 1.], [0., 0.5])),
        ("Edge", plain(0, 3, [0., 0.5], [0., 0.])),
        ("Edge", plain(4, 13, [0., 0.], [1., 0.])),
        ("Edge", plain(4, 7, [1., 0.], [1., 1.])),
        ("Edge", plain(4, 6, [0., 1.], [0., 0.])),
    ]);
    let mesh = |fi: usize| face(&g, fi).expect("meshed").expect("bounded face");
    // the angles the revolution draws on the shared stretch of its foot
    let mut angles: Vec<f64> = mesh(0)
        .vertices
        .iter()
        .filter(|p| p[2].abs() < 1e-12)
        .map(|p| p[1].atan2(p[0]))
        .filter(|a| *a < 1. + 1e-9)
        .collect();
    angles.sort_by(f64::total_cmp);
    angles.dedup_by(|x, y| (*x - *y).abs() < 1e-9);
    // B's points on its top edge, which lies at height 0
    let top: Vec<[f64; 3]> = mesh(4)
        .vertices
        .into_iter()
        .filter(|p| p[2].abs() < 1e-12)
        .collect();
    let surface = ParametricSurface::read(&g, 5).expect("HermiteSurf reads");
    assert!(
        angles.len() > 2,
        "the revolution draws the edge through {} points",
        angles.len()
    );
    for a in &angles {
        let want = surface.evaluate(*a, 1.).expect("inside");
        assert!(
            top.iter()
                .any(|p| (0..3).all(|k| (p[k] - want[k]).abs() < 1e-9)),
            "B draws no point at the revolution's angle {a}"
        );
    }
}
