//! Tessellation of bounded saved planar and cylindrical BRep faces. No application or vendor runtime.
use crate::graph_value::Fv;
use crate::native_parameters::ObjectGraph;
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

mod planar_corner;
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FaceMesh {
    pub face_index: usize,
    pub face_tag: i64,
    pub render_style_id: i64,
    pub vertices: Vec<[f64; 3]>,
    pub triangles: Vec<[u32; 3]>,
    pub normal: [f64; 3],
    #[serde(default)]
    pub normals: Vec<[f64; 3]>,
    #[serde(default)]
    pub analytic_surface: Option<AnalyticCylinder>,
    #[serde(default)]
    pub trim_uv: Vec<[f64; 2]>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalyticCylinder {
    pub center: [f64; 3],
    pub radius: f64,
    pub x_vec: [f64; 3],
    pub y_vec: [f64; 3],
    pub z_vec: [f64; 3],
    pub orient_flag: bool,
    pub u_range: [f64; 2],
    pub v_range: [f64; 2],
}
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct CylinderTessellationProfile {
    pub chord_error: f64,
    pub max_v_edge: f64,
}
impl Default for CylinderTessellationProfile {
    fn default() -> Self {
        Self {
            chord_error: 0.001,
            max_v_edge: 1.0,
        }
    }
}
struct PointerIndex<'a> {
    graph: &'a ObjectGraph,
    lookup: &'a crate::native_parameters::PointerLookup,
}
impl<'a> PointerIndex<'a> {
    fn new(graph: &'a ObjectGraph) -> Self {
        Self {
            graph,
            lookup: graph.lookup(),
        }
    }
    fn resolve(&self, source: usize, v: &Fv) -> Result<Option<usize>> {
        let g = self.graph;
        let t = v["pointer_token"]
            .as_u64()
            .context("missing pointer token")?;
        if t == 0 {
            return Ok(None);
        }
        let off = v["offset"].as_u64().context("pointer offset")? as usize;
        let edges = self
            .lookup
            .edges
            .get(&(source, off))
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        if edges.len() == 1 {
            let e = &g.edges[edges[0]];
            let target = g
                .objects
                .get(e.target_object_index)
                .context("pointer target out of bounds")?;
            ensure!(
                e.pointer_token as u64 == t && target.class_tag == e.target_class_tag,
                "pointer edge metadata mismatch"
            );
            if let Some(tag) = v["class_tag"].as_u64() {
                ensure!(
                    tag == target.class_tag as u64,
                    "pointer target class mismatch"
                )
            }
            return Ok(Some(e.target_object_index));
        }
        ensure!(edges.is_empty(), "ambiguous pointer edge");
        ensure!(t != u32::MAX as u64, "unresolved anonymous pointer");
        let objs = self.lookup.tokens.get(&t).map(Vec::as_slice).unwrap_or(&[]);
        ensure!(objs.len() == 1, "unresolved or ambiguous token {t}");
        Ok(Some(objs[0]))
    }
}
pub fn pointer(g: &ObjectGraph, source: usize, v: &Fv) -> Result<Option<usize>> {
    PointerIndex::new(g).resolve(source, v)
}
fn point<const N: usize>(v: &Fv) -> Result<[f64; N]> {
    let a = v.as_array().context("point array")?;
    ensure!(a.len() == N, "point dimension");
    let mut p = [0.; N];
    for (i, x) in a.iter().enumerate() {
        p[i] = x.as_f64().context("point number")?;
        ensure!(p[i].is_finite(), "nonfinite point")
    }
    Ok(p)
}
/// The parameter an edge's samples change, where they hold the other fixed: `Some(0)` for
/// an interval of `u`, `Some(1)` for one of `v`, `None` for an edge across both.
pub(crate) fn isoparametric_axis(samples: &[[f64; 2]]) -> Option<usize> {
    let (start, end) = (*samples.first()?, *samples.last()?);
    let axis = if (start[1] - end[1]).abs() < 1e-7 && (start[0] - end[0]).abs() > 1e-7 {
        0
    } else if (start[0] - end[0]).abs() < 1e-7 && (start[1] - end[1]).abs() > 1e-7 {
        1
    } else {
        return None;
    };
    samples
        .iter()
        .all(|uv| (uv[1 - axis] - start[1 - axis]).abs() < 1e-7)
        .then_some(axis)
}
fn close(a: [f64; 2], b: [f64; 2]) -> bool {
    (a[0] - b[0]).hypot(a[1] - b[1]) < 1e-7
}
/// How far apart, feet, the end of one edge of a plane face's loop and the
/// start of the next may lie in the plane and still be the loop's one
/// vertex. The loop's own pointers already say the two edges meet; Revit
/// stores each edge's ends on its own, and on rme_advanced (Revit 2024) floor
/// 576122 two edges of its top and bottom faces meet 0.00019 ft apart, which
/// left the whole floor drawn as its record box.
const PLANE_JOINT_FEET: f64 = 5e-4;
fn joined(a: [f64; 2], b: [f64; 2]) -> bool {
    (a[0] - b[0]).hypot(a[1] - b[1]) < PLANE_JOINT_FEET
}
fn cross(a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> f64 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}
fn area(r: &[[f64; 2]]) -> f64 {
    (0..r.len())
        .map(|i| r[i][0] * r[(i + 1) % r.len()][1] - r[(i + 1) % r.len()][0] * r[i][1])
        .sum::<f64>()
        / 2.
}
fn retain_boundary_points(
    points: &[[f64; 2]],
    boundary_edges: &BTreeSet<(u32, u32)>,
    triangles: &mut Vec<[u32; 3]>,
) -> Result<()> {
    // Which points a triangle uses, kept as splits add them, instead of a
    // search of every triangle for every point.
    let mut used = vec![false; points.len()];
    for &vertex in triangles.iter().flatten() {
        if let Some(slot) = used.get_mut(vertex as usize) {
            *slot = true;
        }
    }
    for pi in 0..points.len() {
        if used[pi] {
            continue;
        }
        let p = points[pi];
        let mut split = None;
        for (ti, t) in triangles.iter().enumerate() {
            for edge in 0..3 {
                let a = t[edge] as usize;
                let b = t[(edge + 1) % 3] as usize;
                // Only a segment containing this sample can restore it.
                // Reject other segments before searching the face boundary.
                let ab = [points[b][0] - points[a][0], points[b][1] - points[a][1]];
                let ap = [p[0] - points[a][0], p[1] - points[a][1]];
                let length2 = ab[0] * ab[0] + ab[1] * ab[1];
                let dot = ap[0] * ab[0] + ap[1] * ab[1];
                if !(length2 > 1e-24
                    && dot > 1e-12
                    && dot < length2 - 1e-12
                    && cross(points[a], points[b], p).abs() <= 1e-8)
                {
                    continue;
                }
                let edge_key = (
                    t[edge].min(t[(edge + 1) % 3]),
                    t[edge].max(t[(edge + 1) % 3]),
                );
                let boundary_line = boundary_edges.contains(&edge_key)
                    || boundary_edges.iter().any(|(u, v)| {
                        cross(points[*u as usize], points[*v as usize], points[a]).abs() <= 1e-8
                            && cross(points[*u as usize], points[*v as usize], points[b]).abs()
                                <= 1e-8
                            && cross(points[*u as usize], points[*v as usize], p).abs() <= 1e-8
                    });
                if boundary_line {
                    let c = t[(edge + 2) % 3];
                    split = Some((
                        ti,
                        [t[edge], pi as u32, c],
                        [pi as u32, t[(edge + 1) % 3], c],
                    ));
                    break;
                }
            }
            if split.is_some() {
                break;
            }
        }
        let Some((ti, first, second)) = split else {
            bail!("boundary sample was discarded by triangulation")
        };
        triangles[ti] = first;
        triangles.push(second);
        used[pi] = true;
    }
    Ok(())
}

/// How many edge and station pairs [`conform_used_planar_stations`] may test for one
/// face, over all of its outer rings, before it keeps the triangles as they are.
const PLANAR_STATION_PAIR_BUDGET: u64 = 1_000_000;

/// Split a triangle edge that only one triangle of a planar face uses wherever a
/// boundary point another triangle already uses lies on it. Earcut can use such a point
/// in one triangle and leave the longer edge through it in the next, which leaves a
/// T-junction in a closed body. No point moves or is added, the winding is kept and every
/// new triangle has an area; `None` means nothing to split or the pair budget ran out,
/// and an error means a split could not be proved safe. Either keeps the triangles.
/// `pairs_left` is the face's budget, shared by its rings; it is zero once it ran out.
fn conform_used_planar_stations(
    points: &[[f64; 2]],
    plane_x: [f64; 3],
    plane_y: [f64; 3],
    triangles: &[[u32; 3]],
    pairs_left: &mut u64,
) -> Result<Option<Vec<[u32; 3]>>> {
    use crate::vector_math::{cross as vector_cross, dot};
    const DISTANCE_FT: f64 = 1e-10;
    let Some(&[u0, v0]) = points.first() else {
        return Ok(None);
    };
    let key = |a: u32, b: u32| (a.min(b), a.max(b));
    let mut incidences = BTreeMap::<_, usize>::new();
    for &[a, b, c] in triangles {
        for (u, v) in [(a, b), (b, c), (c, a)] {
            *incidences.entry(key(u, v)).or_default() += 1;
        }
    }
    let boundary: Vec<_> = incidences
        .iter()
        .filter_map(|(&edge, &count)| (count == 1).then_some(edge))
        .collect();
    let stations: BTreeSet<_> = boundary.iter().flat_map(|&(a, b)| [a, b]).collect();
    // Distances are tested in feet in the model, not in the plane's own units.
    let positions: Vec<[f64; 3]> = points
        .iter()
        .map(|&[u, v]| std::array::from_fn(|k| (u - u0) * plane_x[k] + (v - v0) * plane_y[k]))
        .collect();
    ensure!(
        positions.iter().flatten().all(|c| c.is_finite()),
        "invalid planar boundary positions"
    );
    let by_axis: [Vec<u32>; 3] = std::array::from_fn(|axis| {
        let mut order: Vec<_> = stations.iter().copied().collect();
        order.sort_unstable_by(|&a, &b| {
            positions[a as usize][axis]
                .total_cmp(&positions[b as usize][axis])
                .then(a.cmp(&b))
        });
        order
    });
    let local = |a: u32, b: u32| -> [f64; 3] {
        std::array::from_fn(|axis| positions[b as usize][axis] - positions[a as usize][axis])
    };
    let mut splits = BTreeMap::new();
    for (a, b) in boundary {
        let run = local(a, b);
        let length2 = dot(run, run);
        if length2 <= DISTANCE_FT * DISTANCE_FT {
            continue;
        }
        let limit2 = DISTANCE_FT * DISTANCE_FT * length2;
        let margin = DISTANCE_FT * length2.sqrt();
        // A point that near the edge lies inside its span along the edge's longest
        // axis, so only the stations sorted into that span are tested.
        let axis = (0..3)
            .max_by(|&x, &y| run[x].abs().total_cmp(&run[y].abs()))
            .unwrap_or(0);
        let (pa, pb) = (positions[a as usize][axis], positions[b as usize][axis]);
        let (lo, hi) = (pa.min(pb) - DISTANCE_FT, pa.max(pb) + DISTANCE_FT);
        let first = by_axis[axis].partition_point(|&p| positions[p as usize][axis] < lo);
        let end = by_axis[axis].partition_point(|&p| positions[p as usize][axis] <= hi);
        let mut ordered = Vec::new();
        for &p in &by_axis[axis][first..end] {
            if *pairs_left == 0 {
                return Ok(None);
            }
            *pairs_left -= 1;
            let toward = local(a, p);
            let along = dot(toward, run);
            if along > margin && along < length2 - margin {
                let off = vector_cross(toward, run);
                if dot(off, off) <= limit2 {
                    ordered.push((along, p));
                }
            }
        }
        if ordered.is_empty() {
            continue;
        }
        ordered.sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        ensure!(
            ordered
                .windows(2)
                .all(|pair| pair[1].0 - pair[0].0 > margin),
            "ambiguous coincident planar boundary stations"
        );
        splits.insert(
            (a, b),
            ordered.into_iter().map(|(_, p)| p).collect::<Vec<_>>(),
        );
    }
    if splits.is_empty() {
        return Ok(None);
    }
    let mut result = Vec::with_capacity(triangles.len() + splits.len());
    for &triangle in triangles {
        let mut pending = vec![triangle];
        while let Some(t) = pending.pop() {
            let Some(i) = (0..3).find(|&i| splits.contains_key(&key(t[i], t[(i + 1) % 3]))) else {
                result.push(t);
                continue;
            };
            let (a, b, c) = (t[i], t[(i + 1) % 3], t[(i + 2) % 3]);
            let mut chain = splits
                .remove(&key(a, b))
                .context("planar split edge disappeared")?;
            if a > b {
                chain.reverse();
            }
            let winding =
                cross(points[a as usize], points[b as usize], points[c as usize]).signum();
            let mut previous = a;
            for next in chain.into_iter().chain([b]) {
                let signed = cross(
                    points[previous as usize],
                    points[next as usize],
                    points[c as usize],
                );
                ensure!(
                    signed * winding > 1e-12,
                    "planar boundary split degenerates or reverses a triangle"
                );
                pending.push([previous, next, c]);
                previous = next;
            }
        }
    }
    ensure!(splits.is_empty(), "unapplied planar boundary split");
    Ok(Some(result))
}

/// How far, feet, a surface of revolution's end of a shared edge may lie from the plane's
/// saved point there and still be drawn at that point (`saved_plane_anchor`).
const PLANE_ANCHOR_LIMIT: f64 = 3.9e-4;

/// A saved end of an edge between a surface of revolution and a plane where the two meet
/// only at the plane's point.
pub(crate) struct SharedPlaneAnchor {
    /// The end's index among the edge's samples.
    pub sample: usize,
    /// The end in the revolution's parameters.
    pub uv: [f64; 2],
    /// The plane's saved point there, in the model.
    pub position: [f64; 3],
}

/// The end of edge `edge_index` that both faces draw at the plane's saved point, where
/// `curved_face` (on `surface`, a surface of revolution, with the edge's samples
/// `samples` in its parameters) meets a plane at every other saved point and leaves it
/// at exactly one end, by less than `PLANE_ANCHOR_LIMIT` and off the plane. `None` when
/// the other face is not a plane, or the samples part anywhere else.
pub(crate) fn saved_plane_anchor(
    g: &ObjectGraph,
    curved_face: usize,
    edge_index: usize,
    surface: &crate::native_parametric_surface::ParametricSurface,
    samples: &[[f64; 2]],
) -> Result<Option<SharedPlaneAnchor>> {
    if samples.len() < 3 {
        return Ok(None);
    }
    let edge = &g.objects[edge_index];
    let faces = edge.fields["m_pFace"]
        .as_array()
        .context("edge face pair")?;
    ensure!(faces.len() == 2, "edge face pair length");
    let curved_side = usize::from(pointer(g, edge_index, &faces[0])? != Some(curved_face));
    ensure!(
        pointer(g, edge_index, &faces[curved_side])? == Some(curved_face),
        "edge does not belong to revolution"
    );
    let plane_side = 1 - curved_side;
    let Some(plane_face) = pointer(g, edge_index, &faces[plane_side])? else {
        return Ok(None);
    };
    let Some(plane_index) = pointer(g, plane_face, &g.objects[plane_face].fields["m_pSurf"])?
    else {
        return Ok(None);
    };
    let plane = &g.objects[plane_index];
    if plane.class_name != "Plane" {
        return Ok(None);
    }
    let origin = point::<3>(&plane.fields["m_origin"])?;
    let x = point::<3>(&plane.fields["m_xVec"])?;
    let y = point::<3>(&plane.fields["m_yVec"])?;
    let normal = [
        x[1] * y[2] - x[2] * y[1],
        x[2] * y[0] - x[0] * y[2],
        x[0] * y[1] - x[1] * y[0],
    ];
    let length = normal.iter().map(|v| v * v).sum::<f64>().sqrt();
    ensure!(
        length.is_finite() && length > 1e-12,
        "singular shared plane basis"
    );
    let normal = normal.map(|v| v / length);
    let ends = edge.fields["m_firstAndLastEdgePnts"]
        .as_array()
        .context("edge endpoints")?;
    ensure!(ends.len() == 2, "edge endpoint count");
    let inner = edge.fields["m_interiorEdgePnts"]
        .as_array()
        .context("edge interior samples")?;
    ensure!(
        inner.len() + 2 == samples.len(),
        "shared edge sample count mismatch"
    );
    let saved = std::iter::once(&ends[0])
        .chain(inner)
        .chain(std::iter::once(&ends[1]));
    let mut planar = Vec::with_capacity(samples.len());
    let mut curved = Vec::with_capacity(samples.len());
    for (p, &uv) in saved.zip(samples) {
        let plane_uv = point::<2>(&p["uv"][plane_side])?;
        planar.push(std::array::from_fn(|k| {
            origin[k] + plane_uv[0] * x[k] + plane_uv[1] * y[k]
        }));
        curved.push(surface.evaluate(uv[0], uv[1])?);
    }
    Ok(
        single_saved_plane_endpoint(&curved, &planar, normal, PLANE_ANCHOR_LIMIT).map(|sample| {
            SharedPlaneAnchor {
                sample,
                uv: samples[sample],
                position: planar[sample],
            }
        }),
    )
}

/// The one end at which `curved` and `planar` (paired samples) part, by less than
/// `max_gap` and off the plane with unit `normal`; `None` if they part nowhere, at an
/// interior sample, at both ends, or too far.
fn single_saved_plane_endpoint(
    curved: &[[f64; 3]],
    planar: &[[f64; 3]],
    normal: [f64; 3],
    max_gap: f64,
) -> Option<usize> {
    if curved.len() != planar.len() || curved.len() < 3 || !max_gap.is_finite() || max_gap <= 1e-7 {
        return None;
    }
    let mut chosen = None;
    for (i, (&a, &b)) in curved.iter().zip(planar).enumerate() {
        let d = crate::vector_math::distance(a, b);
        if !d.is_finite() {
            return None;
        }
        if d <= 1e-7 {
            continue;
        }
        let normal_gap = (0..3).map(|k| (a[k] - b[k]) * normal[k]).sum::<f64>().abs();
        if chosen.is_some()
            || (i != 0 && i + 1 != curved.len())
            || d >= max_gap
            || normal_gap <= 1e-7
        {
            return None;
        }
        chosen = Some(i);
    }
    chosen
}

// Refine a particular shared edge in its curved surface's parameter domain.
// The planar side is reconstructed from the same evaluated 3D positions, not
// from interpolation along the old polygon's chords.
/// A plane's frame: its parameters are feet along its axes.
struct PlaneFrame {
    origin: [f64; 3],
    x: [f64; 3],
    y: [f64; 3],
    gram: [f64; 3],
    det: f64,
}
fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a.iter().zip(b).map(|(a, b)| a * b).sum()
}
impl PlaneFrame {
    /// The plane under the face `face`.
    fn of_face(g: &ObjectGraph, index: &PointerIndex<'_>, face: usize) -> Result<Self> {
        let plane_index = index
            .resolve(face, &g.objects[face].fields["m_pSurf"])?
            .context("plane surface missing")?;
        let plane = &g.objects[plane_index];
        ensure!(
            plane.class_name == "Plane",
            "edge refinement requires a plane"
        );
        let origin = point::<3>(&plane.fields["m_origin"])?;
        let x = point::<3>(&plane.fields["m_xVec"])?;
        let y = point::<3>(&plane.fields["m_yVec"])?;
        let gram = [dot3(x, x), dot3(x, y), dot3(y, y)];
        let det = gram[0] * gram[2] - gram[1] * gram[1];
        ensure!(
            det.is_finite() && det > 1e-24,
            "singular shared plane basis"
        );
        Ok(Self {
            origin,
            x,
            y,
            gram,
            det,
        })
    }
    /// The plane's parameters of `q`, which must lie on it within 1e-7 ft.
    fn project(&self, q: [f64; 3]) -> Result<[f64; 2]> {
        let Self {
            origin,
            x,
            y,
            gram: [xx, xy, yy],
            det,
        } = *self;
        let d = std::array::from_fn(|k| q[k] - origin[k]);
        let dx = dot3(d, x);
        let dy = dot3(d, y);
        let p = [(dx * yy - dy * xy) / det, (dy * xx - dx * xy) / det];
        let residual = (0..3)
            .map(|k| (origin[k] + p[0] * x[k] + p[1] * y[k] - q[k]).powi(2))
            .sum::<f64>();
        ensure!(
            residual <= 1e-14,
            "shared curved edge leaves adjacent plane"
        );
        Ok(p)
    }
    /// The model point at `p` in the plane's coordinates.
    fn point(&self, p: [f64; 2]) -> [f64; 3] {
        std::array::from_fn(|k| self.origin[k] + p[0] * self.x[k] + p[1] * self.y[k])
    }
    /// The plane's unit normal.
    fn normal(&self) -> Option<[f64; 3]> {
        let [x, y] = [self.x, self.y];
        let n = [
            x[1] * y[2] - x[2] * y[1],
            x[2] * y[0] - x[0] * y[2],
            x[0] * y[1] - x[1] * y[0],
        ];
        let length = dot3(n, n).sqrt();
        (length > 1e-12).then(|| n.map(|c| c / length))
    }
}
fn refined_plane_edge(
    g: &ObjectGraph,
    index: &PointerIndex<'_>,
    face: usize,
    edge_index: usize,
    plane_side: usize,
    original: Vec<[f64; 2]>,
) -> Result<Vec<[f64; 2]>> {
    let edge = &g.objects[edge_index];
    let faces = edge.fields["m_pFace"]
        .as_array()
        .context("edge face pair")?;
    ensure!(faces.len() == 2, "edge face pair length");
    let other_side = 1 - plane_side;
    let Some(other) = index.resolve(edge_index, &faces[other_side])? else {
        return Ok(original);
    };
    let other_surface = index
        .resolve(other, &g.objects[other].fields["m_pSurf"])?
        .context("shared edge surface missing")?;
    let kind = g.objects[other_surface].class_name.as_str();
    if !matches!(
        kind,
        "CylSurf" | "SurfRev" | "RuledSurf" | "ConeSurf" | "HermiteSurf"
    ) {
        return Ok(original);
    }
    type SurfaceEval = Box<dyn Fn([f64; 2]) -> Result<[f64; 3]>>;
    // How near two knots of the neighbour's grid, or a knot and an end of the edge, are one
    // point: a trimmed face's strip sides merge at 1e-9 (`conforming_strips`).
    let mut knot_tol = 1e-12;
    let mut chord_breaks: Option<(
        Vec<f64>,
        crate::native_parametric_surface::ParametricSurface,
        crate::native_parametric_mesh::PlaneAnchors,
    )> = None;
    // The sample, an end, where a surface of revolution meets this plane only at the
    // plane's saved point (`saved_plane_anchor`): the plane keeps its point there.
    let mut shared_end = None;
    // The `u` values a trimmed curved neighbour's strips are cut at, where it has loops.
    let mut strip_u: Option<Vec<f64>> = None;
    // The points a cylinder draws along an edge it crosses obliquely (`oblique_plane_edge`).
    let mut oblique = None;
    let (u_values, v_values, evaluate): (Vec<f64>, Vec<f64>, SurfaceEval) = if kind == "CylSurf" {
        let profile = CylinderTessellationProfile::default();
        let (mesh, mut plane_edges) = cylinder_face_with_plane_edges(g, other, profile)?;
        oblique = plane_edges.remove(&edge_index);
        let cylinder = mesh
            .analytic_surface
            .context("cylinder analytic metadata missing")?;
        let min: [f64; 2] = std::array::from_fn(|k| {
            mesh.trim_uv
                .iter()
                .map(|p| p[k])
                .fold(f64::INFINITY, f64::min)
        });
        let max: [f64; 2] = std::array::from_fn(|k| {
            mesh.trim_uv
                .iter()
                .map(|p| p[k])
                .fold(f64::NEG_INFINITY, f64::max)
        });
        let step = (4.
            * (profile.chord_error / (2. * cylinder.radius))
                .min(1.)
                .sqrt()
                .asin())
        .min(std::f64::consts::FRAC_PI_2);
        let us = tessellation_axis(min[0], max[0], step, mesh.trim_uv.iter().map(|p| p[0]))?;
        let vs = tessellation_axis(
            min[1],
            max[1],
            profile.max_v_edge,
            mesh.trim_uv.iter().map(|p| p[1]),
        )?;
        let eval = Box::new(move |uv: [f64; 2]| {
            let (sn, cs) = uv[0].sin_cos();
            Ok(std::array::from_fn(|k| {
                cylinder.center[k]
                    + cylinder.radius * (cs * cylinder.x_vec[k] + sn * cylinder.y_vec[k])
                    + uv[1] * cylinder.z_vec[k]
            }))
        });
        (us, vs, eval)
    } else {
        let grid = crate::native_parametric_mesh::face_grid(g, other)?;
        // A cone is meshed by its own code unless one of its edges is a chord: the
        // planes beside the other cones keep their saved points.
        if kind == "ConeSurf"
            && (grid.chord_edges.is_empty()
                || crate::native_parametric_mesh::left_handed_cone(&grid.surface))
        {
            return Ok(original);
        }
        // Along an edge that crosses both parameters of a face that draws it straight
        // between its saved points, the plane draws it so too, with a point wherever the
        // face's strips cross it: both faces then have the same points on it.
        strip_u = grid
            .loops
            .as_ref()
            .map(|loops| crate::native_parametric_mesh::strip_breaks(loops, &grid.u));
        if grid.chord_edges.contains(&edge_index) {
            shared_end = grid.anchored_edges.get(&edge_index).copied();
            chord_breaks = Some((
                strip_u.clone().context("chord edge without loops")?,
                grid.surface.clone(),
                grid.plane_anchors.clone(),
            ));
        }
        // A trimmed face's strip sides hold the equal steps of `v` and the saved points,
        // a rectangular one's grid every saved value.
        if grid.loops.is_some() {
            knot_tol = 1e-9;
        }
        let v = if grid.loops.is_some() {
            grid.v_lattice
        } else {
            grid.v
        };
        (
            grid.u,
            v,
            Box::new(move |uv: [f64; 2]| grid.surface.evaluate(uv[0], uv[1])),
        )
    };
    let ends = edge.fields["m_firstAndLastEdgePnts"]
        .as_array()
        .context("edge endpoints")?;
    ensure!(ends.len() == 2, "edge endpoint count");
    let mut samples = vec![point::<2>(&ends[0]["uv"][other_side])?];
    for sample in edge.fields["m_interiorEdgePnts"]
        .as_array()
        .context("edge interior samples")?
    {
        samples.push(point::<2>(&sample["uv"][other_side])?);
    }
    samples.push(point::<2>(&ends[1]["uv"][other_side])?);
    let start = samples[0];
    let end = *samples.last().unwrap();
    let axis = match (isoparametric_axis(&samples), &chord_breaks) {
        (Some(axis), _) => Some(axis),
        (None, Some(_)) => None,
        (None, None) if oblique.is_some() => None,
        (None, None) => bail!("shared curved edge is not an isoparametric interval"),
    };
    let frame = PlaneFrame::of_face(g, index, face)?;
    let project_point = |q: [f64; 3]| frame.project(q);
    let project = |uv: [f64; 2]| -> Result<[f64; 2]> { project_point(evaluate(uv)?) };
    ensure!(
        samples.len() == original.len(),
        "shared edge sample count mismatch"
    );
    // The ends the plane keeps its own saved point at: the shared end, and an end the
    // curved face draws on the plane but off the plane's saved corner (`corner_anchor`).
    let last = samples.len() - 1;
    let mut anchored = [shared_end == Some(0), shared_end == Some(last)];
    for (i, (uv, expected)) in samples.iter().zip(&original).enumerate() {
        if shared_end == Some(i) {
            continue;
        }
        if close(project(*uv)?, *expected) {
            continue;
        }
        let end = if i == 0 {
            Some(0)
        } else {
            (i == last).then_some(1)
        };
        match end {
            Some(end) if corner_anchor(&*evaluate, *uv, frame.point(*expected))? => {
                anchored[end] = true;
            }
            _ => bail!("shared edge surface samples disagree"),
        }
    }
    let is_anchored = |i: usize| (i == 0 && anchored[0]) || (i == last && anchored[1]);
    // A sample's point on the plane: the plane's own at an anchored end.
    let on_plane = |i: usize| -> Result<[f64; 2]> {
        if is_anchored(i) {
            Ok(original[i])
        } else {
            project(samples[i])
        }
    };
    let Some(axis) = axis else {
        if let Some(points) = oblique {
            return points.into_iter().map(project).collect();
        }
        // The edge's saved points, and a point on each span between them wherever the
        // curved face's strips cross it.
        let (breaks, surface, anchors) = chord_breaks.context("chord breaks")?;
        let mut out: Vec<[f64; 2]> = Vec::new();
        for (i, a) in samples.iter().enumerate() {
            out.push(on_plane(i)?);
            let Some(b) = samples.get(i + 1) else {
                continue;
            };
            if (a[0] - b[0]).abs() <= 1e-12 {
                // A span along one `u`: the curved face's strip sides hold the grid's `v`
                // values there, on the surface.
                let (lo, hi) = (a[1].min(b[1]), a[1].max(b[1]));
                let mut inside = v_values
                    .iter()
                    .copied()
                    .filter(|v| *v > lo + 1e-9 && *v < hi - 1e-9)
                    .collect::<Vec<_>>();
                if a[1] > b[1] {
                    inside.reverse();
                }
                for v in inside {
                    out.push(project([a[0], v])?);
                }
                continue;
            }
            let (lo, hi) = (a[0].min(b[0]), a[0].max(b[0]));
            let mut inside = breaks
                .iter()
                .copied()
                .filter(|u| *u > lo + 1e-9 && *u < hi - 1e-9)
                .collect::<Vec<_>>();
            if a[0] > b[0] {
                inside.reverse();
            }
            let (first, last) = (on_plane(i)?, on_plane(i + 1)?);
            for u in inside {
                let t = (u - a[0]) / (b[0] - a[0]);
                let p = project_point(crate::native_parametric_mesh::chord_point(
                    &surface, &anchors, *a, *b, t,
                )?)?;
                // a point that is an end of the span (`CHORD_SNAP_FEET`) is the end's
                let same = |q: [f64; 2]| (p[0] - q[0]).hypot(p[1] - q[1]) < 1e-9;
                if !same(first) && !same(last) {
                    out.push(p);
                }
            }
        }
        return Ok(out);
    };
    let knots = if axis == 0 {
        strip_u.unwrap_or(u_values)
    } else {
        v_values
    };
    let lo = start[axis].min(end[axis]);
    let hi = start[axis].max(end[axis]);
    // the edge's own saved points are knots too: a trimmed curved face's strip sides hold
    // them with the equal steps
    let mut values = knots
        .into_iter()
        .chain(samples.iter().map(|sample| sample[axis]))
        .filter(|v| *v > lo + knot_tol && *v < hi - knot_tol)
        .collect::<Vec<_>>();
    values.sort_by(f64::total_cmp);
    values.dedup_by(|a, b| (*a - *b).abs() <= knot_tol);
    values.insert(0, lo);
    values.push(hi);
    if start[axis] > end[axis] {
        values.reverse();
    }
    let count = values.len();
    values
        .into_iter()
        .enumerate()
        .map(|(k, t)| {
            // The first and last values are the edge's ends.
            if k == 0 && is_anchored(0) {
                return Ok(original[0]);
            }
            if k + 1 == count && is_anchored(last) {
                return Ok(original[last]);
            }
            let mut uv = start;
            uv[axis] = t;
            project(uv)
        })
        .collect()
}
/// Whether the plane keeps its own saved corner `own` at an end of an edge it shares with
/// a curved face, where the curved face's end sample `uv` lies on the plane but not at that
/// corner. It does where the two are at most `PLANE_ANCHOR_LIMIT` apart and the gap runs
/// along the curve the faces meet on, not across it: `own` lies on the curved surface to
/// within a tenth of the gap, so the faces differ only in where along that curve the edge
/// ends (a plane's corner rounded differently from the curved face's). A gap across that
/// curve is refused.
fn corner_anchor(
    evaluate: &dyn Fn([f64; 2]) -> Result<[f64; 3]>,
    uv: [f64; 2],
    own: [f64; 3],
) -> Result<bool> {
    let apart = dist3(evaluate(uv)?, own);
    if apart > PLANE_ANCHOR_LIMIT {
        return Ok(false);
    }
    Ok(surface_distance(evaluate, uv, own).is_ok_and(|off| off <= apart / 10.))
}
/// How far `target` lies from a curved surface near `uv`: Gauss-Newton steps from `uv` to
/// the surface point nearest it, tangents by central differences (one-sided where `uv` is
/// at a bound of the surface's parameters, and a step that would leave them ends the
/// steps). Meant for a target within a small gap of the surface point at `uv`; one the
/// steps do not reach is as far as the last step left it.
fn surface_distance(
    evaluate: &dyn Fn([f64; 2]) -> Result<[f64; 3]>,
    mut uv: [f64; 2],
    target: [f64; 3],
) -> Result<f64> {
    const H: f64 = 1e-6;
    for _ in 0..8 {
        let p = evaluate(uv)?;
        let r: [f64; 3] = std::array::from_fn(|k| target[k] - p[k]);
        let tangent = |k: usize| -> Result<[f64; 3]> {
            let (mut lo, mut hi) = (uv, uv);
            lo[k] -= H;
            hi[k] += H;
            let (a, b, span) = match (evaluate(lo), evaluate(hi)) {
                (Ok(a), Ok(b)) => (a, b, 2. * H),
                (Ok(a), Err(_)) => (a, p, H),
                (Err(_), Ok(b)) => (p, b, H),
                (Err(e), Err(_)) => return Err(e),
            };
            Ok(std::array::from_fn(|j| (b[j] - a[j]) / span))
        };
        let (du, dv) = (tangent(0)?, tangent(1)?);
        let (a, b, c) = (dot3(du, du), dot3(du, dv), dot3(dv, dv));
        let det = a * c - b * b;
        if !det.is_finite() || det <= 1e-24 {
            break;
        }
        let (ru, rv) = (dot3(du, r), dot3(dv, r));
        let step = [(c * ru - b * rv) / det, (a * rv - b * ru) / det];
        let next = [uv[0] + step[0], uv[1] + step[1]];
        if evaluate(next).is_err() {
            break;
        }
        uv = next;
        if step[0].hypot(step[1]) <= 1e-15 {
            break;
        }
    }
    Ok(dist3(target, evaluate(uv)?))
}
fn inside(p: [f64; 2], r: &[[f64; 2]]) -> bool {
    let mut hit = false;
    for i in 0..r.len() {
        let a = r[i];
        let b = r[(i + 1) % r.len()];
        if (a[1] > p[1]) != (b[1] > p[1])
            && p[0] < (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) + a[0]
        {
            hit = !hit
        }
    }
    hit
}
/// Every trim loop of face `fi` in UV, outer boundary and holes.
pub(crate) fn face_loops_uv(g: &ObjectGraph, fi: usize) -> Result<Vec<Vec<[f64; 2]>>> {
    let index = PointerIndex::new(g);
    let f = g.objects.get(fi).context("face index")?;
    let mut li = index
        .resolve(fi, &f.fields["m_pFirstLoop"])?
        .context("face loop")?;
    let mut loops = Vec::new();
    let mut seen = BTreeSet::new();
    loop {
        ensure!(seen.insert(li), "loop-list cycle");
        loops.push(ring(g, &index, fi, li)?);
        match index.resolve(li, &g.objects[li].fields["m_nextLoop"])? {
            Some(next) => li = next,
            None => break,
        }
    }
    Ok(loops)
}
/// Check the recorded loop header before walking or repairing its edges.
fn validate_face_loop(
    g: &ObjectGraph,
    index: &PointerIndex<'_>,
    face: usize,
    li: usize,
) -> Result<()> {
    let l = &g.objects[li];
    ensure!(
        ["EdgeLoop", "EdgeLoopWithChainEnvelopes"].contains(&l.class_name.as_str()),
        "unsupported loop {}",
        l.class_name
    );
    ensure!(l.fields["m_open"] == false, "open face loop");
    ensure!(
        index.resolve(li, &l.fields["m_pFace"])? == Some(face),
        "loop owner mismatch"
    );
    Ok(())
}
/// The loops of `face`, first to last.
fn face_loops(g: &ObjectGraph, index: &PointerIndex<'_>, face: usize) -> Result<Vec<usize>> {
    let (mut next, mut seen, mut loops) = (
        index.resolve(face, &g.objects[face].fields["m_pFirstLoop"])?,
        BTreeSet::new(),
        Vec::new(),
    );
    while let Some(li) = next {
        ensure!(seen.insert(li), "loop-list cycle");
        loops.push(li);
        next = index.resolve(li, &g.objects[li].fields["m_nextLoop"])?;
    }
    Ok(loops)
}
/// The loop `li` of `face` as its edges and each edge's side of it, in the loop's order.
fn loop_edges(
    g: &ObjectGraph,
    index: &PointerIndex<'_>,
    face: usize,
    li: usize,
) -> Result<Vec<(usize, usize)>> {
    let mut cur = index
        .resolve(li, &g.objects[li].fields["m_next"])?
        .context("empty loop")?;
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    while cur != li {
        ensure!(seen.insert(cur), "edge chain cycle before loop sentinel");
        let e = &g.objects[cur];
        ensure!(e.class_name == "Edge", "nonedge loop member");
        let faces = e.fields["m_pFace"].as_array().context("edge face pair")?;
        let mut side = None;
        for (i, p) in faces.iter().enumerate() {
            if index.resolve(cur, p)? == Some(face) {
                ensure!(side.is_none(), "ambiguous edge face side");
                side = Some(i);
            }
        }
        let side = side.context("edge not on the face")?;
        out.push((cur, side));
        cur = index
            .resolve(cur, &e.fields["m_next"][side])?
            .context("null next edge")?;
    }
    Ok(out)
}
/// The trim ring of the cylinder face `face`, its loop `li`.
fn ring(
    g: &ObjectGraph,
    index: &PointerIndex<'_>,
    face: usize,
    li: usize,
) -> Result<Vec<[f64; 2]>> {
    ring_impl(g, index, face, li, false, false, None)
}
/// What a cylinder face's ring takes for one edge in place of its saved samples: given the
/// edge, the face's side of it and those samples, the points to use, or `None` to keep them.
type EdgePoints<'a> = &'a mut dyn FnMut(usize, usize, &[[f64; 2]]) -> Option<Vec<[f64; 2]>>;
fn ring_impl(
    g: &ObjectGraph,
    index: &PointerIndex<'_>,
    face: usize,
    li: usize,
    plane: bool,
    refine: bool,
    mut edge_points: Option<EdgePoints<'_>>,
) -> Result<Vec<[f64; 2]>> {
    validate_face_loop(g, index, face, li)?;
    let l = &g.objects[li];
    let mut cur = index
        .resolve(li, &l.fields["m_next"])?
        .context("empty loop")?;
    let mut seen = BTreeSet::new();
    let mut segments = Vec::new();
    while cur != li {
        ensure!(seen.insert(cur), "edge chain cycle before loop sentinel");
        let e = &g.objects[cur];
        ensure!(e.class_name == "Edge", "nonedge loop member");
        let faces = e.fields["m_pFace"].as_array().context("edge face pair")?;
        let sides: Vec<_> = faces
            .iter()
            .enumerate()
            .filter_map(|(i, p)| match index.resolve(cur, p) {
                Ok(Some(f)) if f == face => Some(Ok(i)),
                Err(e) => Some(Err(e)),
                _ => None,
            })
            .collect::<Result<Vec<_>>>()?;
        ensure!(sides.len() == 1, "ambiguous edge face side");
        let side = sides[0];
        let endpoints = e.fields["m_firstAndLastEdgePnts"]
            .as_array()
            .context("edge endpoints")?;
        ensure!(endpoints.len() == 2, "edge endpoint count");
        let mut pts = vec![point::<2>(&endpoints[0]["uv"][side])?];
        for p in e.fields["m_interiorEdgePnts"]
            .as_array()
            .context("edge interior points")?
        {
            pts.push(point::<2>(&p["uv"][side])?)
        }
        pts.push(point::<2>(&endpoints[1]["uv"][side])?);
        if plane && refine {
            // where the curved neighbour's parameters do not give
            // the edge (a slanted or curved trim there), keep Revit's own
            // samples of the edge, which the neighbour's loop also uses.
            pts = refined_plane_edge(g, index, face, cur, side, pts.clone()).unwrap_or(pts);
        }
        if let Some(points) = edge_points.as_mut().and_then(|f| f(cur, side, &pts)) {
            pts = points;
        }
        segments.push(pts);
        cur = index
            .resolve(cur, &e.fields["m_next"][side])?
            .context("null next edge")?;
    }
    // Saved circular loops can be represented by two connected arc edges
    // (typically two semicircles). A third edge is not a topology invariant;
    // closure, nonzero area, and connected ordering below remain mandatory.
    ensure!(segments.len() >= 2, "too few boundary edges");
    ensure!(
        segments.iter().all(|s: &Vec<_>| !s.is_empty()),
        "empty boundary edge"
    );
    // A plane's parameters are feet along its unit axes; a curved surface's
    // are not, and keep the exact joint.
    let meet = |a: [f64; 2], b: [f64; 2]| {
        if plane { joined(a, b) } else { close(a, b) }
    };
    // On a surface of revolution, two ends on its pole that differ in `u` are one point:
    // both stay, and the ring runs along the pole between them (`pole_between`).
    let revolution = if plane {
        None
    } else {
        index
            .resolve(face, &g.objects[face].fields["m_pSurf"])?
            .filter(|&si| g.objects[si].class_name == "SurfRev")
            .and_then(|si| crate::native_parametric_surface::ParametricSurface::read(g, si).ok())
    };
    let on_pole = |a: [f64; 2], b: [f64; 2]| {
        revolution
            .as_ref()
            .is_some_and(|surface| pole_between(surface, a, b).unwrap_or(false))
    };
    let mut output = None;
    let mut used_pole = false;
    for reverse in [false, true] {
        let mut out = segments[0].clone();
        if reverse {
            out.reverse()
        };
        let mut valid = true;
        let mut pole = false;
        for s in &segments[1..] {
            let last = *out.last().unwrap();
            let tail = *s.last().unwrap();
            if meet(last, s[0]) {
                out.extend_from_slice(&s[1..])
            } else if meet(last, tail) {
                out.extend(s.iter().rev().skip(1).copied())
            } else if on_pole(last, s[0]) {
                out.extend_from_slice(s);
                pole = true;
            } else if on_pole(last, tail) {
                out.extend(s.iter().rev().copied());
                pole = true;
            } else {
                valid = false;
                break;
            }
        }
        if !valid {
            continue;
        }
        let (first, last) = (out[0], *out.last().unwrap());
        if meet(first, last) {
            out.pop();
        } else if on_pole(last, first) {
            pole = true;
        } else {
            continue;
        }
        used_pole = pole;
        output = Some(out);
        break;
    }
    if output.is_none() && !plane {
        output = touching_ring(g, index, face, &segments);
    }
    let mut out = output.context("disconnected UV boundary")?;
    out.dedup_by(|a, b| close(*a, *b));
    ensure!(
        out.len() >= 3 && area(&out).abs() > 1e-12,
        "degenerate boundary"
    );
    if used_pole {
        // Its entries are not all its points: it needs three apart in the model.
        let surface = revolution.as_ref().context("pole without a revolution")?;
        let mut seen: Vec<[f64; 3]> = Vec::with_capacity(3);
        for p in &out {
            let at = surface.evaluate(p[0], p[1])?;
            if seen.iter().all(|q| dist3(*q, at) >= POLE_JOIN) {
                seen.push(at);
                if seen.len() == 3 {
                    break;
                }
            }
        }
        ensure!(seen.len() == 3, "degenerate boundary");
    }
    Ok(out)
}
/// How near, feet, every point of a run along a pole lies to every other: the 1e-7 ft
/// joint of curved faces' edges in the model.
const POLE_JOIN: f64 = 1e-7;
fn dist3(a: [f64; 3], b: [f64; 3]) -> f64 {
    dot3(
        std::array::from_fn(|k| a[k] - b[k]),
        std::array::from_fn(|k| a[k] - b[k]),
    )
    .sqrt()
}
/// Whether the straight run in the parameters from `p` to `q` is one point in the model by
/// the surface's construction: a pole of a surface of revolution, where its profile meets
/// the axis and every `u` gives the same point (a dome, a half-dome, a rounded end, whose
/// trim loop steps along it between two edges whose `u` differ). Only a surface of
/// revolution qualifies, and only a run along `u` (the same `v` at both ends): every point
/// of the run is then the profile's point at that `v` turned about the axis, so any two lie
/// within twice its greatest distance from the axis, which must be under `POLE_JOIN`. A seam
/// (the profile away from the axis) is not a pole.
fn pole_between(
    surface: &crate::native_parametric_surface::ParametricSurface,
    p: [f64; 2],
    q: [f64; 2],
) -> Result<bool> {
    let crate::native_parametric_surface::ParametricSurface::SurfRev { x, y, profile, .. } =
        surface
    else {
        return Ok(false);
    };
    if p[1].to_bits() != q[1].to_bits() {
        return Ok(false);
    }
    // Both ends inside the surface's range; `evaluate` refuses either outside it.
    surface.evaluate(p[0], p[1])?;
    surface.evaluate(q[0], q[1])?;
    let at = profile.eval(p[1]);
    // `x (a cos u - b sin u) + y (a sin u + b cos u)` is `p cos u + q sin u` with
    // `p = a x + b y`, `q = a y - b x`: its greatest length over `u` is the root of the
    // larger eigenvalue of the Gram matrix of `p` and `q`.
    let pv: [f64; 3] = std::array::from_fn(|k| at[0] * x[k] + at[1] * y[k]);
    let qv: [f64; 3] = std::array::from_fn(|k| at[0] * y[k] - at[1] * x[k]);
    let (pp, qq, pq) = (dot3(pv, pv), dot3(qv, qv), dot3(pv, qv));
    let reach = (0.5 * (pp + qq) + (0.25 * (pp - qq).powi(2) + pq * pq).sqrt()).sqrt();
    Ok(2. * reach < POLE_JOIN)
}

/// Two ends of a cylinder face's ring edges this close along the surface, in feet, are one
/// point: 0.003 mm, which takes in the gaps of curtain mullions whose bodies then match
/// Revit's export. A plane face already joins up to [`PLANE_JOINT_FEET`]. Wider gaps stay
/// refused.
const RING_TOUCHING: f64 = 1e-5;
/// The ring of a cylinder face's `segments` where every gap between edges is a step along the
/// surface (a helix, so a step across the seam is a whole turn and never qualifies) under
/// [`RING_TOUCHING`]: each such pair of ends is one point, the ring's own, the next edge's
/// stored end being dropped. No edge is added. A ring with an edge whose ends lie within that
/// distance of each other, or whose gap could join at either end, stays refused, as does a
/// face whose surface is not a cylinder.
fn touching_ring(
    g: &ObjectGraph,
    index: &PointerIndex<'_>,
    face: usize,
    segments: &[Vec<[f64; 2]>],
) -> Option<Vec<[f64; 2]>> {
    let surface = &g.objects[index
        .resolve(face, &g.objects[face].fields["m_pSurf"])
        .ok()??];
    if surface.class_name != "CylSurf" {
        return None;
    }
    let radius = surface.fields["m_radius"].as_f64()?;
    let z = point::<3>(&surface.fields["m_zVec"]).ok()?;
    let height = z.iter().map(|k| k * k).sum::<f64>().sqrt();
    let step = |a: [f64; 2], b: [f64; 2]| (radius * (b[0] - a[0])).hypot(height * (b[1] - a[1]));
    if !segments
        .iter()
        .all(|s| step(s[0], s[s.len() - 1]) >= RING_TOUCHING)
    {
        return None;
    }
    for reverse in [false, true] {
        let mut out = segments[0].clone();
        if reverse {
            out.reverse()
        };
        let mut valid = true;
        for s in &segments[1..] {
            let last = *out.last().unwrap();
            let tail = *s.last().unwrap();
            if close(last, s[0]) {
                out.extend_from_slice(&s[1..])
            } else if close(last, tail) {
                out.extend(s.iter().rev().skip(1).copied())
            } else {
                let (head_step, tail_step) = (step(last, s[0]), step(last, tail));
                if head_step.min(tail_step) >= RING_TOUCHING
                    || head_step.max(tail_step) < RING_TOUCHING
                {
                    valid = false;
                    break;
                }
                if head_step < tail_step {
                    out.extend_from_slice(&s[1..])
                } else {
                    out.extend(s.iter().rev().skip(1).copied())
                }
            }
        }
        if !valid {
            continue;
        }
        let (first, last) = (out[0], *out.last().unwrap());
        if close(first, last) || step(last, first) < RING_TOUCHING {
            out.pop();
            return Some(out);
        }
    }
    None
}

fn tessellation_axis(
    min: f64,
    max: f64,
    step: f64,
    knots: impl Iterator<Item = f64>,
) -> Result<Vec<f64>> {
    ensure!(
        min.is_finite() && max.is_finite() && step.is_finite() && step > 0. && max > min,
        "invalid tessellation axis"
    );
    let count = ((max - min) / step).ceil();
    ensure!(
        count.is_finite() && (1. ..=2_000_000.).contains(&count),
        "tessellation axis too large"
    );
    let n = count as usize;
    let mut values = (0..=n)
        .map(|i| min + (max - min) * i as f64 / n as f64)
        .collect::<Vec<_>>();
    values.extend(knots.filter(|v| v.is_finite() && *v > min && *v < max));
    values.sort_by(f64::total_cmp);
    values.dedup_by(|a, b| (*a - *b).abs() <= 1e-12);
    ensure!(values.len() >= 2, "degenerate tessellation axis");
    Ok(values)
}
type PlaneMesh = (Vec<[f64; 3]>, Vec<[u32; 3]>);
/// The vertices on the plane (`origin + u x + v y`) and the triangles of a planar face's
/// rings `loops`, in the plane's own coordinates: every ring at an even nesting depth is
/// an outer ring and the rings one level in are its holes. The triangles must add up to
/// the area the rings enclose.
fn plane_mesh(
    loops: &[Vec<[f64; 2]>],
    orient: bool,
    origin: [f64; 3],
    x: [f64; 3],
    y: [f64; 3],
) -> Result<PlaneMesh> {
    // A face can contain multiple disconnected outer rings, with nested holes.
    let depths: Vec<_> = loops
        .iter()
        .enumerate()
        .map(|(i, r)| {
            loops
                .iter()
                .enumerate()
                .filter(|(j, s)| *j != i && inside(r[0], s))
                .count()
        })
        .collect();
    let mut pairs_left = PLANAR_STATION_PAIR_BUDGET;
    let mut rings = Vec::new();
    for (i, outer) in loops
        .iter()
        .enumerate()
        .filter(|(i, _)| depths[*i] % 2 == 0)
    {
        let mut pts = outer.clone();
        let mut holes = Vec::new();
        let mut boundary_edges = BTreeSet::new();
        let mut add_boundary_edges = |start: usize, end: usize| {
            for k in start..end {
                let a = k as u32;
                let b = (if k + 1 == end { start } else { k + 1 }) as u32;
                boundary_edges.insert((a.min(b), a.max(b)));
            }
        };
        add_boundary_edges(0, pts.len());
        let mut expected = area(outer).abs();
        for (j, h) in loops.iter().enumerate() {
            if depths[j] == depths[i] + 1 && inside(h[0], outer) {
                holes.push(pts.len() as u32);
                let start = pts.len();
                pts.extend_from_slice(h);
                add_boundary_edges(start, pts.len());
                expected -= area(h).abs()
            }
        }
        let mut ts = Vec::<u32>::new();
        earcut::Earcut::new().earcut(pts.iter().copied(), &holes, &mut ts);
        ensure!(
            !ts.is_empty() && ts.len().is_multiple_of(3),
            "triangulation failed"
        );
        let mut earcut_triangles = ts
            .chunks_exact(3)
            .map(|t| [t[0], t[1], t[2]])
            .collect::<Vec<_>>();
        ensure!(
            earcut_triangles
                .iter()
                .flatten()
                .all(|i| (*i as usize) < pts.len()),
            "triangle bounds"
        );
        // Earcut can retain collinear points only in zero-area triangles. Drop
        // those first so boundary restoration does not mistake them for usable
        // incident triangles and subsequently leave a T-junction behind.
        earcut_triangles.retain(|t| {
            cross(pts[t[0] as usize], pts[t[1] as usize], pts[t[2] as usize]).abs() > 1e-12
        });
        retain_boundary_points(&pts, &boundary_edges, &mut earcut_triangles)?;
        // A split that cannot be proved safe keeps the triangles above.
        let conformed =
            conform_used_planar_stations(&pts, x, y, &earcut_triangles, &mut pairs_left)
                .ok()
                .flatten();
        rings.push((pts, earcut_triangles, conformed, expected));
    }
    // A face whose rings ran out of the shared budget keeps every ring's triangles.
    let budget_left = pairs_left > 0;
    let mut vertices = Vec::new();
    let mut triangles = Vec::new();
    for (pts, original, conformed, expected) in rings {
        let mut earcut_triangles = match conformed {
            Some(conformed) if budget_left => conformed,
            _ => original,
        };
        let mut sum = 0.;
        let base = vertices.len() as u32;
        for t in &mut earcut_triangles {
            ensure!(
                t.iter().all(|v| (*v as usize) < pts.len()),
                "triangle bounds"
            );
            let a = cross(pts[t[0] as usize], pts[t[1] as usize], pts[t[2] as usize]);
            sum += a.abs() / 2.;
            if a.abs() <= 1e-12 {
                continue;
            }
            if (a > 0.) != orient {
                t.swap(1, 2)
            }
            triangles.push([base + t[0], base + t[1], base + t[2]])
        }
        ensure!(
            (sum - expected).abs() <= 1e-7 * expected.max(1.),
            "triangulated area mismatch: {sum} vs {expected}"
        );
        for uv in pts {
            vertices.push(std::array::from_fn(|k| {
                origin[k] + uv[0] * x[k] + uv[1] * y[k]
            }))
        }
    }
    if triangles.is_empty() {
        bail!("no bounded triangles")
    }
    Ok((vertices, triangles))
}
/// Returns no mesh for a face with no trimming boundary (an auxiliary surface).
pub fn face(g: &ObjectGraph, fi: usize) -> Result<Option<FaceMesh>> {
    face_indexed(g, &PointerIndex::new(g), fi)
}
fn face_indexed(g: &ObjectGraph, index: &PointerIndex<'_>, fi: usize) -> Result<Option<FaceMesh>> {
    let f = g.objects.get(fi).context("face index")?;
    ensure!(f.class_name == "Face", "not Face");
    let Some(li) = index.resolve(fi, &f.fields["m_pFirstLoop"])? else {
        return Ok(None);
    };
    // a face split into regions (Revit's Split Face) keeps its
    // own trimming loops round the whole face; its regions are further Faces
    // inside it. The face is drawn whole from its own loops.
    f.fields["m_faceRegions"]
        .as_array()
        .context("face regions")?;
    let pi = index
        .resolve(fi, &f.fields["m_pSurf"])?
        .context("face surface")?;
    let p = &g.objects[pi];
    if p.class_name == "CylSurf" {
        return Ok(Some(cylinder_face(
            g,
            fi,
            CylinderTessellationProfile::default(),
        )?));
    }
    if p.class_name == "ConeSurf" {
        return Ok(Some(cone_face(
            g,
            fi,
            CylinderTessellationProfile::default(),
        )?));
    }
    if matches!(
        p.class_name.as_str(),
        "SurfRev" | "RuledSurf" | "HermiteSurf"
    ) {
        return Ok(Some(crate::native_parametric_mesh::face(g, fi)?));
    }
    ensure!(
        p.class_name == "Plane",
        "unsupported surface {}",
        p.class_name
    );
    let origin = point::<3>(&p.fields["m_origin"])?;
    let x = point::<3>(&p.fields["m_xVec"])?;
    let y = point::<3>(&p.fields["m_yVec"])?;
    let orient = p.fields["m_orientFlag"]
        .as_bool()
        .context("plane orientation")?
        ^ (f.fields["m_faceFlags_v9"].as_u64().context("face flags")? & 2 != 0);
    let mut normal = [
        x[1] * y[2] - x[2] * y[1],
        x[2] * y[0] - x[0] * y[2],
        x[0] * y[1] - x[1] * y[0],
    ];
    let norm = normal.iter().map(|v| v * v).sum::<f64>().sqrt();
    ensure!(norm > 1e-12, "singular plane");
    for v in &mut normal {
        *v /= if orient { norm } else { -norm }
    }
    let first_loop = li;
    let build = |refine: bool| -> Result<Option<FaceMesh>> {
        let mut li = first_loop;
        let mut loops = Vec::new();
        let mut seen = BTreeSet::new();
        loop {
            ensure!(seen.insert(li), "loop-list cycle");
            loops.push(ring_impl(g, index, fi, li, true, refine, None)?);
            match index.resolve(li, &g.objects[li].fields["m_nextLoop"])? {
                Some(next) => li = next,
                None => break,
            }
        }
        let (vertices, triangles) = plane_mesh(&loops, orient, origin, x, y)?;
        let vertex_count = vertices.len();
        Ok(Some(FaceMesh {
            face_index: fi,
            face_tag: f.fields["m_GInfo"]["m_tag"].as_i64().unwrap_or(-1),
            render_style_id: crate::native_metadata::identifier(&f.fields["m_renderStyleId"])
                .context("render style id")?,
            vertices,
            triangles,
            normal,
            normals: vec![normal; vertex_count],
            analytic_surface: None,
            trim_uv: Vec::new(),
        }))
    };
    // The plane's edges are refined to meet the curved faces beside it; a face the
    // refinement leaves unable to be triangulated is drawn from the saved points, as
    // it was without it.
    build(true).or_else(|_| build(false))
}

/// for a convex trim polygon in (u, v), the span of v it covers at
/// draw every trim, convex ones included; this stays for its test.
#[cfg(test)]
fn convex_trim_columns(trim: Vec<[f64; 2]>, tol: f64) -> Option<impl Fn(f64) -> (f64, f64)> {
    let n = trim.len();
    if n < 3 {
        return None;
    }
    let mut sign = 0.0_f64;
    for i in 0..n {
        let (a, b, c) = (trim[i], trim[(i + 1) % n], trim[(i + 2) % n]);
        let cross = (b[0] - a[0]) * (c[1] - b[1]) - (b[1] - a[1]) * (c[0] - b[0]);
        if cross.abs() <= tol {
            continue;
        }
        if sign != 0.0 && cross.signum() != sign {
            return None;
        }
        sign = cross.signum();
    }
    Some(move |u: f64| {
        let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
        for i in 0..n {
            let (a, b) = (trim[i], trim[(i + 1) % n]);
            let (u0, u1) = (a[0].min(b[0]), a[0].max(b[0]));
            if u < u0 - tol || u > u1 + tol {
                continue;
            }
            let du = b[0] - a[0];
            let vs = if du.abs() <= tol {
                [a[1], b[1]]
            } else {
                let v = a[1] + (u - a[0]) / du * (b[1] - a[1]);
                [v, v]
            };
            for v in vs {
                lo = lo.min(v);
                hi = hi.max(v);
            }
        }
        if lo > hi { (0.0, 0.0) } else { (lo, hi) }
    })
}
/// Tessellate one Face whose saved surface is a bounded cylindrical surface.
/// The analytic surface and UV trim are retained alongside the mesh.
pub fn cylinder_face(
    g: &ObjectGraph,
    fi: usize,
    profile: CylinderTessellationProfile,
) -> Result<FaceMesh> {
    cylinder_face_with_plane_edges(g, fi, profile).map(|(mesh, _)| mesh)
}
/// The points a cylinder face drew along each edge it shares obliquely with a plane
/// ([`oblique_plane_edge`]), by edge, in its parameters.
type PlaneEdges = BTreeMap<usize, Vec<[f64; 2]>>;
/// [`cylinder_face`], with its [`PlaneEdges`].
fn cylinder_face_with_plane_edges(
    g: &ObjectGraph,
    fi: usize,
    profile: CylinderTessellationProfile,
) -> Result<(FaceMesh, PlaneEdges)> {
    ensure!(
        profile.chord_error.is_finite() && profile.chord_error > 0.,
        "invalid cylinder chord error"
    );
    ensure!(
        profile.max_v_edge.is_finite() && profile.max_v_edge > 0.,
        "invalid cylinder V edge"
    );
    let index = PointerIndex::new(g);
    let face = g.objects.get(fi).context("face index")?;
    ensure!(face.class_name == "Face", "not Face");
    // a split face is drawn whole from its own loops.
    ensure!(face.fields["m_faceRegions"].is_array(), "face regions");
    let surface_index = index
        .resolve(fi, &face.fields["m_pSurf"])?
        .context("face surface")?;
    let surface = &g.objects[surface_index];
    ensure!(
        surface.class_name == "CylSurf",
        "unsupported surface {}",
        surface.class_name
    );
    let center = point::<3>(&surface.fields["m_center"])?;
    let radius = surface.fields["m_radius"]
        .as_f64()
        .context("cylinder radius")?;
    ensure!(radius.is_finite() && radius > 0., "invalid cylinder radius");
    let x_vec = point::<3>(&surface.fields["m_xVec"])?;
    let y_vec = point::<3>(&surface.fields["m_yVec"])?;
    let z_vec = point::<3>(&surface.fields["m_zVec"])?;
    let dot = |a: [f64; 3], b: [f64; 3]| a.iter().zip(b).map(|(x, y)| x * y).sum::<f64>();
    let norm = |a: [f64; 3]| dot(a, a).sqrt();
    ensure!(
        (norm(x_vec) - 1.).abs() < 1e-7
            && (norm(y_vec) - 1.).abs() < 1e-7
            && (norm(z_vec) - 1.).abs() < 1e-7,
        "cylinder basis not unit"
    );
    ensure!(
        dot(x_vec, y_vec).abs() < 1e-7
            && dot(x_vec, z_vec).abs() < 1e-7
            && dot(y_vec, z_vec).abs() < 1e-7,
        "cylinder basis not orthogonal"
    );
    let cross_xy = [
        x_vec[1] * y_vec[2] - x_vec[2] * y_vec[1],
        x_vec[2] * y_vec[0] - x_vec[0] * y_vec[2],
        x_vec[0] * y_vec[1] - x_vec[1] * y_vec[0],
    ];
    // a left-handed basis (z = y x x) is the same cylinder; only
    // the winding of the (u, v) grid against the radial normal turns over.
    let left_handed = dot(cross_xy, z_vec) < -(1. - 1e-7);
    ensure!(
        left_handed || dot(cross_xy, z_vec) > 1. - 1e-7,
        "cylinder basis not orthonormal"
    );
    let envelope = surface.fields["m_Envelope"]["m_corners"]
        .as_array()
        .context("cylinder envelope")?;
    ensure!(envelope.len() == 2, "cylinder envelope bounds");
    let u_range = [
        envelope[0][0].as_f64().context("u min")?,
        envelope[1][0].as_f64().context("u max")?,
    ];
    let v_range = [
        envelope[0][1].as_f64().context("v min")?,
        envelope[1][1].as_f64().context("v max")?,
    ];
    ensure!(
        u_range.iter().chain(v_range.iter()).all(|v| v.is_finite()),
        "nonfinite cylinder envelope"
    );
    ensure!(
        u_range[1] > u_range[0]
            && u_range[1] - u_range[0] <= std::f64::consts::TAU + 1e-7
            && v_range[1] > v_range[0],
        "invalid cylinder envelope or seam crossing"
    );
    let loop_index = index
        .resolve(fi, &face.fields["m_pFirstLoop"])?
        .context("cylinder trim loop")?;
    // Every trim loop of the face (an outer boundary and its holes).
    let mut loops = Vec::new();
    let mut seen_loops = BTreeSet::new();
    let mut li = loop_index;
    loop {
        ensure!(seen_loops.insert(li), "loop-list cycle");
        loops.push(ring(g, &index, fi, li)?);
        match index.resolve(li, &g.objects[li].fields["m_nextLoop"])? {
            Some(next) => li = next,
            None => break,
        }
    }
    let trim_uv = loops[0].clone();
    ensure!(!trim_uv.is_empty(), "empty cylinder trim");
    let mut trim_min = [f64::INFINITY; 2];
    let mut trim_max = [f64::NEG_INFINITY; 2];
    for uv in loops.iter().flatten() {
        for k in 0..2 {
            trim_min[k] = trim_min[k].min(uv[k]);
            trim_max[k] = trim_max[k].max(uv[k]);
        }
    }
    ensure!(
        (trim_min[0] - trim_max[0]).abs() > 1e-12 && (trim_min[1] - trim_max[1]).abs() > 1e-12,
        "degenerate cylinder trim"
    );
    let tol = 1e-7;
    for uv in loops.iter().flatten() {
        ensure!(
            uv[0] >= u_range[0] - tol
                && uv[0] <= u_range[1] + tol
                && uv[1] >= v_range[0] - tol
                && uv[1] <= v_range[1] + tol,
            "cylinder trim outside envelope"
        );
    }
    // A single rectangular trim keeps its regular grid; any other trim
    // (curved cuts, notches, holes) is tessellated in UV strips.
    let rectangular = loops.len() == 1
        && (|| -> Result<()> {
            ensure!(trim_uv.len() >= 4, "nonrectangular cylinder trim");
            let mut covered = [0.; 4];
            let mut perimeter = 0.;
            for (a, b) in trim_uv
                .iter()
                .zip(trim_uv.iter().cycle().skip(1))
                .take(trim_uv.len())
            {
                ensure!(
                    a[0] >= u_range[0] - tol
                        && a[0] <= u_range[1] + tol
                        && a[1] >= v_range[0] - tol
                        && a[1] <= v_range[1] + tol
                        && b[0] >= u_range[0] - tol
                        && b[0] <= u_range[1] + tol
                        && b[1] >= v_range[0] - tol
                        && b[1] <= v_range[1] + tol,
                    "cylinder trim outside envelope"
                );
                let du = b[0] - a[0];
                let dv = b[1] - a[1];
                let length = du.hypot(dv);
                ensure!(length > tol, "repeated cylinder trim vertex");
                ensure!(
                    du.abs() < tol || dv.abs() < tol,
                    "nonrectangular cylinder trim"
                );
                let side = if dv.abs() < tol && (a[1] - trim_min[1]).abs() < tol {
                    0
                } else if du.abs() < tol && (a[0] - trim_max[0]).abs() < tol {
                    1
                } else if dv.abs() < tol && (a[1] - trim_max[1]).abs() < tol {
                    2
                } else if du.abs() < tol && (a[0] - trim_min[0]).abs() < tol {
                    3
                } else {
                    bail!("nonrectangular cylinder trim")
                };
                covered[side] += length;
                perimeter += length;
            }
            let expected_perimeter =
                2. * ((trim_max[0] - trim_min[0]) + (trim_max[1] - trim_min[1]));
            ensure!(
                (perimeter - expected_perimeter).abs() <= tol * expected_perimeter.max(1.),
                "incomplete or self-intersecting cylinder trim"
            );
            ensure!(
                (covered[0] - (trim_max[0] - trim_min[0])).abs() <= tol
                    && (covered[1] - (trim_max[1] - trim_min[1])).abs() <= tol
                    && (covered[2] - (trim_max[0] - trim_min[0])).abs() <= tol
                    && (covered[3] - (trim_max[1] - trim_min[1])).abs() <= tol,
                "incomplete cylinder trim perimeter"
            );
            Ok(())
        })()
        .is_ok();
    // Keep a full-turn trim from collapsing to coincident seam vertices when a
    // deliberately coarse profile is supplied. This is a geometric validity
    // bound, independent of the analytic chord-error policy.
    let sagitta_ratio = (profile.chord_error / (2. * radius)).min(1.);
    let angular_step = (4. * sagitta_ratio.sqrt().asin()).min(std::f64::consts::FRAC_PI_2);
    ensure!(
        angular_step.is_finite() && angular_step > 0.,
        "cylinder tessellation precision underflow"
    );
    let orient = surface.fields["m_orientFlag"]
        .as_bool()
        .context("cylinder orientation")?
        ^ (face.fields["m_faceFlags_v9"]
            .as_u64()
            .context("face flags")?
            & 2
            != 0);
    let eval = |u: f64, v: f64| {
        let (s, c) = u.sin_cos();
        [
            center[0] + radius * (c * x_vec[0] + s * y_vec[0]) + v * z_vec[0],
            center[1] + radius * (c * x_vec[1] + s * y_vec[1]) + v * z_vec[1],
            center[2] + radius * (c * x_vec[2] + s * y_vec[2]) + v * z_vec[2],
        ]
    };
    let radial = |u: f64| {
        let (s, c) = u.sin_cos();
        let n = [
            c * x_vec[0] + s * y_vec[0],
            c * x_vec[1] + s * y_vec[1],
            c * x_vec[2] + s * y_vec[2],
        ];
        if orient { n } else { [-n[0], -n[1], -n[2]] }
    };
    // Counter-clockwise (u, v) triangles face along +radial on a
    // right-handed basis; a left-handed one turns them over.
    let keep_winding = orient ^ left_handed;
    let u_values = tessellation_axis(
        trim_min[0],
        trim_max[0],
        angular_step,
        loops.iter().flatten().map(|p| p[0]),
    )
    .context("cylinder tessellation grid too large")?;
    const MAX_GRID_VERTICES: usize = 2_000_000;
    let mut vertices = Vec::new();
    let mut normals = Vec::new();
    let mut triangles = Vec::new();
    let mut plane_edges = BTreeMap::new();
    if rectangular {
        let v_values = tessellation_axis(
            trim_min[1],
            trim_max[1],
            profile.max_v_edge,
            trim_uv.iter().map(|p| p[1]),
        )
        .context("cylinder tessellation grid too large")?;
        ensure!(
            u_values.len() <= MAX_GRID_VERTICES && v_values.len() <= MAX_GRID_VERTICES,
            "cylinder tessellation grid too large"
        );
        let nu = u_values.len() - 1;
        let nv = v_values.len() - 1;
        let grid_vertices = (nu + 1)
            .checked_mul(nv + 1)
            .context("cylinder vertex count overflow")?;
        let grid_triangles = nu
            .checked_mul(nv)
            .and_then(|v| v.checked_mul(2))
            .context("cylinder triangle count overflow")?;
        ensure!(
            grid_vertices <= MAX_GRID_VERTICES && grid_triangles <= MAX_GRID_VERTICES * 2,
            "cylinder tessellation grid too large"
        );
        for &v in v_values.iter().take(nv + 1) {
            for &u in u_values.iter().take(nu + 1) {
                vertices.push(eval(u, v));
                normals.push(radial(u));
            }
        }
        let row = nu + 1;
        for j in 0..nv {
            for i in 0..nu {
                let a = (j * row + i) as u32;
                let b = a + 1;
                let c = a + row as u32;
                let d = c + 1;
                if keep_winding {
                    triangles.extend([[a, b, d], [a, d, c]]);
                } else {
                    triangles.extend([[a, d, b], [a, c, d]]);
                }
            }
        }
    } else {
        // Where an edge with a plane crosses the strips obliquely, both faces draw the
        // plane's own points at the strip cuts (`oblique_plane_edge`). A ring that will not
        // join so keeps every saved sample, on both faces.
        let breaks = uv_strip_breaks(&loops, &u_values);
        let cylinder = AnalyticCylinder {
            center,
            radius,
            x_vec,
            y_vec,
            z_vec,
            orient_flag: orient,
            u_range,
            v_range,
        };
        let mut planned = Vec::new();
        let mut li = loop_index;
        let joined = loop {
            let mut plan = |edge: usize, side: usize, samples: &[[f64; 2]]| {
                let points =
                    oblique_plane_edge(g, &index, edge, side, samples, &breaks, &cylinder)?;
                plane_edges.insert(edge, points.clone());
                Some(points)
            };
            match ring_impl(g, &index, fi, li, false, false, Some(&mut plan)) {
                Ok(points) => planned.push(points),
                Err(_) => break false,
            }
            match index.resolve(li, &g.objects[li].fields["m_nextLoop"])? {
                Some(next) => li = next,
                None => break true,
            }
        };
        if !joined {
            plane_edges.clear();
            planned = loops.clone();
        }
        let (uv, tris) = uv_strip_triangles(&planned, &u_values, profile.max_v_edge)?;
        ensure!(
            uv.len() <= MAX_GRID_VERTICES,
            "cylinder tessellation grid too large"
        );
        for p in &uv {
            vertices.push(eval(p[0], p[1]));
            normals.push(radial(p[0]));
        }
        for t in tris {
            triangles.push(if keep_winding { t } else { [t[0], t[2], t[1]] });
        }
        ensure!(!triangles.is_empty(), "empty cylinder trim");
    }
    let mesh = FaceMesh {
        face_index: fi,
        face_tag: face.fields["m_GInfo"]["m_tag"].as_i64().unwrap_or(-1),
        render_style_id: crate::native_metadata::identifier(&face.fields["m_renderStyleId"])?,
        vertices,
        triangles,
        normal: normals[0],
        normals,
        analytic_surface: Some(AnalyticCylinder {
            center,
            radius,
            x_vec,
            y_vec,
            z_vec,
            orient_flag: orient,
            u_range,
            v_range,
        }),
        trim_uv,
    };
    Ok((mesh, plane_edges))
}
/// Tessellate one Face on a `ConeSurf`. The surface is
/// `center + v (cos a z + sin a (cos u x + sin u y))`, `a` = `m_halfAngle`:
/// `v` is the slant distance from the apex `m_center` (measured on rme_basic
/// 2024 pipe transitions: at `v` 0.24191 the radius `v sin a` is 0.052083 ft,
/// the radius the adjacent plane's edge samples give). Any trim, any loops.
pub fn cone_face(
    g: &ObjectGraph,
    fi: usize,
    profile: CylinderTessellationProfile,
) -> Result<FaceMesh> {
    let index = PointerIndex::new(g);
    let face = g.objects.get(fi).context("face index")?;
    ensure!(face.class_name == "Face", "not Face");
    ensure!(
        face.fields["m_faceRegions"]
            .as_array()
            .is_some_and(|items| items.is_empty()),
        "face regions need subdivision"
    );
    let surface_index = index
        .resolve(fi, &face.fields["m_pSurf"])?
        .context("face surface")?;
    let surface = &g.objects[surface_index];
    ensure!(surface.class_name == "ConeSurf", "not a cone");
    // A cone with an edge it shares with a plane across both of its parameters is meshed
    // with the grid and the chords the plane beside it takes (`FaceGrid::chord_edges`).
    if crate::native_parametric_mesh::face_grid(g, fi).is_ok_and(|grid| {
        !grid.chord_edges.is_empty()
            && !crate::native_parametric_mesh::left_handed_cone(&grid.surface)
    }) {
        return crate::native_parametric_mesh::face(g, fi);
    }
    let center = point::<3>(&surface.fields["m_center"])?;
    let x = point::<3>(&surface.fields["m_xVec"])?;
    let y = point::<3>(&surface.fields["m_yVec"])?;
    let z = point::<3>(&surface.fields["m_zVec"])?;
    let half = surface.fields["m_halfAngle"]
        .as_f64()
        .context("cone half angle")?;
    ensure!(
        half.is_finite() && half > 0. && half < std::f64::consts::FRAC_PI_2,
        "invalid cone half angle"
    );
    let dot = |a: [f64; 3], b: [f64; 3]| a.iter().zip(b).map(|(p, q)| p * q).sum::<f64>();
    let cross = [
        x[1] * y[2] - x[2] * y[1],
        x[2] * y[0] - x[0] * y[2],
        x[0] * y[1] - x[1] * y[0],
    ];
    let left_handed = dot(cross, z) < 0.;
    ensure!(
        (dot(cross, z).abs() - 1.).abs() < 1e-6 && dot(x, y).abs() < 1e-6,
        "cone basis not orthonormal"
    );
    let orient = surface.fields["m_orientFlag"]
        .as_bool()
        .context("cone orientation")?
        ^ (face.fields["m_faceFlags_v9"]
            .as_u64()
            .context("face flags")?
            & 2
            != 0);
    let loops = face_loops_uv(g, fi)?;
    let (sa, ca) = half.sin_cos();
    let v_max = loops
        .iter()
        .flatten()
        .map(|p| p[1].abs())
        .fold(0., f64::max);
    let radius = (v_max * sa).max(1e-6);
    let step = (4. * (profile.chord_error / (2. * radius)).min(1.).sqrt().asin())
        .min(std::f64::consts::FRAC_PI_2);
    let (u_lo, u_hi) = loops
        .iter()
        .flatten()
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), p| {
            (a.min(p[0]), b.max(p[0]))
        });
    let u_grid = tessellation_axis(u_lo, u_hi, step, std::iter::empty())?;
    let (uv, tris) = uv_strip_triangles(&loops, &u_grid, profile.max_v_edge)?;
    ensure!(uv.len() <= 2_000_000, "cone tessellation too large");
    let ruling = |u: f64| {
        let (s, c) = u.sin_cos();
        let r: [f64; 3] = std::array::from_fn(|k| c * x[k] + s * y[k]);
        r
    };
    let mut vertices = Vec::with_capacity(uv.len());
    let mut normals = Vec::with_capacity(uv.len());
    for p in &uv {
        let r = ruling(p[0]);
        vertices.push(std::array::from_fn(|k| {
            center[k] + p[1] * (ca * z[k] + sa * r[k])
        }));
        let n: [f64; 3] = std::array::from_fn(|k| ca * r[k] - sa * z[k]);
        normals.push(if orient { n } else { n.map(|c| -c) });
    }
    let keep_winding = orient ^ left_handed;
    let mut triangles = Vec::with_capacity(tris.len());
    for t in tris {
        let [a, b, c] = t.map(|i| vertices[i as usize]);
        let u: [f64; 3] = std::array::from_fn(|k| b[k] - a[k]);
        let w: [f64; 3] = std::array::from_fn(|k| c[k] - a[k]);
        let n = [
            u[1] * w[2] - u[2] * w[1],
            u[2] * w[0] - u[0] * w[2],
            u[0] * w[1] - u[1] * w[0],
        ];
        if dot(n, n) > 1e-24 {
            triangles.push(if keep_winding { t } else { [t[0], t[2], t[1]] });
        }
    }
    ensure!(!triangles.is_empty(), "empty cone trim");
    Ok(FaceMesh {
        face_index: fi,
        face_tag: face.fields["m_GInfo"]["m_tag"].as_i64().unwrap_or(-1),
        render_style_id: crate::native_metadata::identifier(&face.fields["m_renderStyleId"])?,
        normal: normals[0],
        vertices,
        normals,
        triangles,
        analytic_surface: None,
        trim_uv: loops[0].clone(),
    })
}
/// UV points and their triangles.
pub type UvTriangles = (Vec<[f64; 2]>, Vec<[u32; 3]>);
/// The `u` values [`uv_strip_triangles`] cuts its strips at: every loop point's, and the
/// grid's inside the loops.
fn uv_strip_breaks(loops: &[Vec<[f64; 2]>], u_grid: &[f64]) -> Vec<f64> {
    let mut breaks: Vec<f64> = loops.iter().flatten().map(|p| p[0]).collect();
    let (lo, hi) = breaks
        .iter()
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), &u| {
            (a.min(u), b.max(u))
        });
    breaks.extend(u_grid.iter().copied().filter(|u| *u > lo && *u < hi));
    breaks.sort_by(f64::total_cmp);
    breaks.dedup_by(|a, b| (*a - *b).abs() <= 1e-12);
    breaks
}
/// The points a cylinder face and the plane beside it both draw along their shared `edge`,
/// in the cylinder's parameters, where the edge crosses the cylinder's strips obliquely:
/// its saved samples, with a point on the analytic intersection of the plane and the
/// cylinder at each strip cut `breaks` between two of them. Without them the cylinder cuts
/// the edge's chords straight in its parameters, off the plane, and the plane keeps only
/// the samples. `None` (both keep the saved samples) unless the neighbour is a plane, the
/// edge runs one way in `u` over less than half a turn, every sample of both faces is one
/// point on the plane (as [`refined_plane_edge`] checks) and every new point lies in the
/// cylinder's envelope.
fn oblique_plane_edge(
    g: &ObjectGraph,
    index: &PointerIndex<'_>,
    edge_index: usize,
    side: usize,
    samples: &[[f64; 2]],
    breaks: &[f64],
    cylinder: &AnalyticCylinder,
) -> Option<Vec<[f64; 2]>> {
    let (&first, &last) = (samples.first()?, samples.last()?);
    let direction = (last[0] - first[0]).signum();
    if isoparametric_axis(samples).is_some()
        || (last[0] - first[0]).abs() >= std::f64::consts::PI
        || samples
            .windows(2)
            .any(|p| direction * (p[1][0] - p[0][0]) <= 1e-12)
    {
        return None;
    }
    let edge = &g.objects[edge_index];
    let faces = edge.fields["m_pFace"].as_array()?;
    let other = index.resolve(edge_index, faces.get(1 - side)?).ok()??;
    let frame = PlaneFrame::of_face(g, index, other).ok()?;
    let normal = frame.normal()?;
    let curve_point = |[u, v]: [f64; 2]| -> [f64; 3] {
        let (s, c) = u.sin_cos();
        std::array::from_fn(|k| {
            cylinder.center[k]
                + cylinder.radius * (c * cylinder.x_vec[k] + s * cylinder.y_vec[k])
                + v * cylinder.z_vec[k]
        })
    };
    let ends = edge.fields["m_firstAndLastEdgePnts"].as_array()?;
    let interior = edge.fields["m_interiorEdgePnts"].as_array()?;
    let [start, end] = ends else {
        return None;
    };
    let on_plane = std::iter::once(start)
        .chain(interior)
        .chain(std::iter::once(end))
        .map(|p| point::<2>(&p["uv"][1 - side]).ok())
        .collect::<Option<Vec<_>>>()?;
    if on_plane.len() != samples.len()
        || samples.iter().zip(&on_plane).any(|(uv, saved)| {
            !frame
                .project(curve_point(*uv))
                .is_ok_and(|p| close(p, *saved))
        })
    {
        return None;
    }
    let slope = dot3(cylinder.z_vec, normal);
    if slope.abs() < 1e-7 {
        return None;
    }
    // The plane through the cylinder's line at `u`, as `v`.
    let crossing = |u: f64| -> [f64; 2] {
        let p = curve_point([u, 0.]);
        let offset: [f64; 3] = std::array::from_fn(|k| p[k] - frame.origin[k]);
        [u, -dot3(offset, normal) / slope]
    };
    let mut out = vec![first];
    let mut added = false;
    for pair in samples.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let (lo, hi) = (a[0].min(b[0]), a[0].max(b[0]));
        let start = breaks.partition_point(|u| *u <= lo + 1e-12);
        let stop = breaks.partition_point(|u| *u < hi - 1e-12);
        let mut inside = breaks[start..stop.max(start)]
            .iter()
            .map(|&u| crossing(u))
            .filter(|q| !close(*q, a) && !close(*q, b))
            .collect::<Vec<_>>();
        for q in &inside {
            if !q[1].is_finite()
                || q[1] < cylinder.v_range[0] - 1e-7
                || q[1] > cylinder.v_range[1] + 1e-7
            {
                return None;
            }
        }
        if direction < 0. {
            inside.reverse();
        }
        added |= !inside.is_empty();
        out.extend(inside);
        out.push(b);
    }
    added.then_some(out)
}
/// Triangles covering the region the closed UV `loops` bound (even-odd: an
/// outer boundary and its holes, in any orientation, any number of them),
/// counter-clockwise in (u, v). The region is cut into strips at every loop
/// vertex's u and at `u_grid`; inside a strip each crossing edge is a straight
/// segment, and the area between the 1st and 2nd, 3rd and 4th... of them is a
/// trapezoid, split along v where it is taller than `max_v`. The u grid
/// bounds the chord error on a curved surface.
///
/// Even-odd fills the part two crossing loops share, so loops that cross are
/// found first (`crossing_loops`): those one loop that crosses none of them
/// encloses (cutouts that overlap inside one boundary) are drawn as their
/// union; any other crossing (a cutout across the boundary, pieces that
/// overlap) is refused.
pub fn uv_strip_triangles(
    loops: &[Vec<[f64; 2]>],
    u_grid: &[f64],
    max_v: f64,
) -> Result<UvTriangles> {
    ensure!(max_v.is_finite() && max_v > 0., "invalid v edge");
    let breaks = uv_strip_breaks(loops, u_grid);
    ensure!(breaks.len() >= 2, "degenerate trim");
    let edges: Vec<Vec<([f64; 2], [f64; 2])>> = loops
        .iter()
        .map(|l| {
            l.iter()
                .zip(l.iter().cycle().skip(1))
                .take(l.len())
                .map(|(a, b)| if a[0] <= b[0] { (*a, *b) } else { (*b, *a) })
                // Even a short edge can cross a strip after nearby knots merge.
                .filter(|(a, b)| b[0] > a[0])
                .collect()
        })
        .collect();
    let groups = crossing_loops(loops, &edges, &breaks)?;
    let mut uv = Vec::new();
    let mut tris = Vec::new();
    for w in breaks.windows(2) {
        let (u0, u1) = (w[0], w[1]);
        let by_loop = strip_crossings(&edges, u0, u1);
        let mut cross: Vec<StripCrossing> = Vec::new();
        for (li, found) in by_loop.iter().enumerate() {
            if !groups.iter().any(|group| group.contains(&li)) {
                cross.extend_from_slice(found);
            }
        }
        for group in &groups {
            let mut spans = Vec::new();
            for &li in group {
                spans.extend(loop_spans(&by_loop[li])?);
            }
            for [below, above] in union_of_spans(spans)? {
                cross.extend([below, above]);
            }
        }
        ensure!(cross.len().is_multiple_of(2), "open trim loop");
        cross.sort_by(|a, b| a.0.total_cmp(&b.0));
        for pair in cross.chunks(2) {
            let ((_, b0, b1), (_, t0, t1)) = (pair[0], pair[1]);
            let n = (((t0 - b0).max(t1 - b1)) / max_v).ceil().max(1.) as usize;
            ensure!(
                tris.len() + 2 * n <= 4_000_000,
                "trim tessellation too large"
            );
            for k in 0..n {
                let f0 = k as f64 / n as f64;
                let f1 = (k + 1) as f64 / n as f64;
                let base = uv.len() as u32;
                uv.extend([
                    [u0, b0 + (t0 - b0) * f0],
                    [u1, b1 + (t1 - b1) * f0],
                    [u1, b1 + (t1 - b1) * f1],
                    [u0, b0 + (t0 - b0) * f1],
                ]);
                let q = |i: u32| uv[(base + i) as usize];
                let area = |a: [f64; 2], b: [f64; 2], c: [f64; 2]| {
                    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
                };
                for t in [[0, 1, 2], [0, 2, 3]] {
                    if area(q(t[0]), q(t[1]), q(t[2])) > 1e-18 {
                        tris.push([base + t[0], base + t[1], base + t[2]]);
                    }
                }
            }
        }
    }
    Ok((uv, tris))
}
/// Where one loop edge crosses a strip of [`uv_strip_triangles`]: its `v` at the
/// strip's middle, and at its two sides.
type StripCrossing = (f64, f64, f64);
/// The height tolerance two crossings of one strip side are one height within.
const STRIP_TOL: f64 = 1e-9;
/// The work [`crossing_loops`] may do comparing spans across all strips: as
/// many comparisons as the strips' triangles may number.
const CROSSING_WORK_BUDGET: usize = 20_000_000;
/// Where each loop's edges (`edges`, by loop, each from lower to higher `u`)
/// cross the strip from `u0` to `u1`, by loop. Every loop point's `u` is a strip
/// side, so an edge crosses a strip whole or not at all.
fn strip_crossings(
    edges: &[Vec<([f64; 2], [f64; 2])>],
    u0: f64,
    u1: f64,
) -> Vec<Vec<StripCrossing>> {
    let um = 0.5 * (u0 + u1);
    // A strip side can lie just beyond a merged knot. Do not extrapolate
    // along a steep edge past its actual endpoints.
    let at = |(a, b): &([f64; 2], [f64; 2]), u: f64| {
        a[1] + (b[1] - a[1]) * ((u - a[0]) / (b[0] - a[0])).clamp(0., 1.)
    };
    edges
        .iter()
        .map(|l| {
            l.iter()
                // A knot merged into a grid line can lie at the midpoint.
                // Count a crossing there on the outgoing edge only.
                .filter(|(a, b)| a[0] <= um && b[0] > um)
                .map(|e| (at(e, um), at(e, u0), at(e, u1)))
                .collect()
        })
        .collect()
}
/// The spans of one strip a single loop covers: its crossings taken in pairs
/// by height, each as `[below, above]`.
fn loop_spans(crossings: &[StripCrossing]) -> Result<Vec<[StripCrossing; 2]>> {
    ensure!(crossings.len().is_multiple_of(2), "open trim loop");
    let mut sorted = crossings.to_vec();
    sorted.sort_by(|a, b| a.0.total_cmp(&b.0));
    Ok(sorted.chunks_exact(2).map(|p| [p[0], p[1]]).collect())
}
/// The loops that cross, in groups each to be drawn as its union; an error where
/// a crossing has no such reading. Two loops cross where they share area and
/// neither lies inside the other, read at both sides of every strip, where the
/// spans are exact: a loop inside another in one strip and beside it in the next
/// crosses it though no single strip shows it. A group is drawn as its union only
/// where one loop that crosses none of it encloses every loop of it (cutouts of
/// one boundary): of loops that cross with nothing round them, which is the
/// boundary and which a cutout is not known. Only loops whose boxes in (u, v)
/// overlap are compared, so a face of many separate holes costs nothing extra.
fn crossing_loops(
    loops: &[Vec<[f64; 2]>],
    edges: &[Vec<([f64; 2], [f64; 2])>],
    breaks: &[f64],
) -> Result<Vec<Vec<usize>>> {
    // `flags[i * n + j]`: a span of loop `i` shares height with one of loop `j`
    // (`SHARES`), or lies inside none of loop `j`'s (`OUTSIDE`).
    const SHARES: u8 = 1;
    const OUTSIDE: u8 = 2;
    let n = loops.len();
    let boxes: Vec<[[f64; 2]; 2]> = loops
        .iter()
        .map(|l| {
            l.iter().fold(
                [[f64::INFINITY; 2], [f64::NEG_INFINITY; 2]],
                |[lo, hi], p| {
                    [
                        [lo[0].min(p[0]), lo[1].min(p[1])],
                        [hi[0].max(p[0]), hi[1].max(p[1])],
                    ]
                },
            )
        })
        .collect();
    let mut pairs = Vec::new();
    for i in 0..n {
        for j in i + 1..n {
            let (a, b) = (boxes[i], boxes[j]);
            if a[0][0] < b[1][0] && b[0][0] < a[1][0] && a[0][1] < b[1][1] && b[0][1] < a[1][1] {
                pairs.push((i, j));
            }
        }
    }
    if pairs.is_empty() {
        return Ok(Vec::new());
    }
    let mut flags = vec![0u8; n * n];
    let mut work = 0usize;
    // Whether `a` shares height with a span of `bs` on `side`, and whether it lies
    // inside one of them.
    let compare = |a: &[StripCrossing; 2], bs: &[[StripCrossing; 2]], side: usize| {
        let pick = |c: StripCrossing| if side == 0 { c.1 } else { c.2 };
        let (a0, a1) = (pick(a[0]), pick(a[1]));
        let mut shares = false;
        let mut inside = false;
        for b in bs {
            let (b0, b1) = (pick(b[0]), pick(b[1]));
            shares |= a1.min(b1) - a0.max(b0) > STRIP_TOL;
            inside |= b0 <= a0 + STRIP_TOL && a1 <= b1 + STRIP_TOL;
            // Apart at both sides but in the other order at each: they meet inside. A side
            // where both orders hold (both spans one point there) shows no order.
            let order = |c: fn(StripCrossing) -> f64| {
                (
                    c(a[1]) <= c(b[0]) + STRIP_TOL,
                    c(b[1]) <= c(a[0]) + STRIP_TOL,
                )
            };
            let ((below0, above0), (below1, above1)) = (order(|c| c.1), order(|c| c.2));
            let (lo0, hi0, lo1, hi1) = (
                below0 && !above0,
                above0 && !below0,
                below1 && !above1,
                above1 && !below1,
            );
            shares |= (lo0 && hi1) || (hi0 && lo1);
        }
        (shares, inside)
    };
    for w in breaks.windows(2) {
        let by_loop = strip_crossings(edges, w[0], w[1]);
        let mut spans: Vec<Option<Vec<[StripCrossing; 2]>>> = vec![None; n];
        for &(i, j) in &pairs {
            if by_loop[i].is_empty() && by_loop[j].is_empty() {
                continue;
            }
            for k in [i, j] {
                if spans[k].is_none() {
                    spans[k] = Some(loop_spans(&by_loop[k])?);
                }
            }
            let (si, sj) = (spans[i].as_deref().unwrap(), spans[j].as_deref().unwrap());
            // Only spans on both sides are compared; an empty one is outside the other.
            work = work.saturating_add(2 * si.len() * sj.len());
            ensure!(
                work <= CROSSING_WORK_BUDGET,
                "trim crossing budget exceeded"
            );
            for (x, y, sx, sy) in [(i, j, si, sj), (j, i, sj, si)] {
                for a in sx {
                    for side in 0..2 {
                        let (shares, inside) = compare(a, sy, side);
                        if shares {
                            flags[x * n + y] |= SHARES;
                        }
                        if !inside {
                            flags[x * n + y] |= OUTSIDE;
                        }
                    }
                }
            }
        }
    }
    let crosses = |i: usize, j: usize| {
        flags[i * n + j] & SHARES != 0
            && flags[i * n + j] & OUTSIDE != 0
            && flags[j * n + i] & OUTSIDE != 0
    };
    // A loop never compared with `ring` (their boxes apart) does not enclose it.
    let compared = |a: usize, b: usize| pairs.contains(&(a.min(b), a.max(b)));
    let encloses =
        |outer: usize, ring: usize| compared(outer, ring) && flags[ring * n + outer] & OUTSIDE == 0;
    // Loops joined by crossings, the smallest index as each group's root.
    let mut root: Vec<usize> = (0..n).collect();
    fn find(root: &mut [usize], mut i: usize) -> usize {
        while root[i] != i {
            root[i] = root[root[i]];
            i = root[i];
        }
        i
    }
    for &(i, j) in &pairs {
        if crosses(i, j) {
            let (a, b) = (find(&mut root, i), find(&mut root, j));
            root[a.max(b)] = a.min(b);
        }
    }
    let mut groups: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for i in 0..n {
        let r = find(&mut root, i);
        groups.entry(r).or_default().push(i);
    }
    let groups: Vec<Vec<usize>> = groups.into_values().filter(|g| g.len() > 1).collect();
    for group in &groups {
        ensure!(
            (0..n)
                .any(|outer| !group.contains(&outer)
                    && group.iter().all(|&ring| encloses(outer, ring))),
            "trim loops cross"
        );
    }
    Ok(groups)
}
/// The union of spans of one strip, `[below, above]` each, as disjoint spans; an
/// error where two of them change order inside the strip, which one span of the
/// strip cannot draw.
fn union_of_spans(mut spans: Vec<[StripCrossing; 2]>) -> Result<Vec<[StripCrossing; 2]>> {
    // Whether `a` is at or below `b` across the strip: above it at neither side. A
    // side where the two meet takes no part; an error where `a` is below at one side
    // and above at the other.
    let at_or_below = |a: StripCrossing, b: StripCrossing| -> Result<bool> {
        let below = [a.1 < b.1 - STRIP_TOL, a.2 < b.2 - STRIP_TOL];
        let above = [a.1 > b.1 + STRIP_TOL, a.2 > b.2 + STRIP_TOL];
        ensure!(
            !(below[0] && above[1]) && !(above[0] && below[1]),
            "trim loops cross inside a strip"
        );
        Ok(!above[0] && !above[1])
    };
    spans.sort_by(|a, b| a[0].0.total_cmp(&b[0].0));
    let mut out: Vec<[StripCrossing; 2]> = Vec::new();
    for span in spans {
        if let Some(last) = out.last_mut() {
            ensure!(
                at_or_below(last[0], span[0])?,
                "trim loops cross inside a strip"
            );
            if at_or_below(span[0], last[1])? {
                if !at_or_below(span[1], last[1])? {
                    last[1] = span[1];
                }
                continue;
            }
        }
        out.push(span);
    }
    Ok(out)
}
#[cfg(test)]
mod uv_strip_tests {
    use super::uv_strip_triangles;
    fn area(uv: &[[f64; 2]], tris: &[[u32; 3]]) -> f64 {
        tris.iter()
            .map(|t| {
                let (a, b, c) = (uv[t[0] as usize], uv[t[1] as usize], uv[t[2] as usize]);
                0.5 * ((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]))
            })
            .sum()
    }
    #[test]
    fn square_with_square_hole_has_the_ring_area_all_counter_clockwise() {
        let outer = vec![[0., 0.], [4., 0.], [4., 4.], [0., 4.]];
        let hole = vec![[1., 1.], [1., 3.], [3., 3.], [3., 1.]];
        let (uv, tris) = uv_strip_triangles(&[outer, hole], &[0.5, 2.0, 3.5], 10.).unwrap();
        assert!((area(&uv, &tris) - 12.).abs() < 1e-9);
        assert!(tris.iter().all(|t| area(&uv, &[*t]) > 0.));

        // The first triangle misses all three omitted boundary samples.
        // Each must split an edge along the second triangle's base.
        let points = [
            [0., 0.],
            [0.25, 0.],
            [0.5, 0.],
            [0.75, 0.],
            [1., 0.],
            [1., 1.],
            [0., 1.],
        ];
        let edges = (0..6).map(|i| (i, i + 1)).chain([(0, 6)]).collect();
        let mut shifted = vec![[0, 5, 6], [0, 4, 5]];
        super::retain_boundary_points(&points, &edges, &mut shifted).unwrap();
        assert_eq!(shifted.len(), 5);
        assert_eq!(area(&points, &shifted), 1.);
        assert!((0..7).all(|i| shifted.iter().flatten().any(|&v| v == i)));
    }
    #[test]
    fn slanted_cut_triangle_and_v_split() {
        let tri = vec![[0., 0.], [2., 0.], [0., 2.]];
        let (uv, tris) = uv_strip_triangles(&[tri], &[1.0], 0.25).unwrap();
        assert!((area(&uv, &tris) - 2.).abs() < 1e-9);
        assert!(tris.len() > 4);

        // The grid merges the vertex at 1 with its left neighbour.
        // The strip centred on that vertex must still have two crossings.
        let ring = vec![[0., 0.], [2., 0.], [2., 1.], [1., 1.], [0., 1.]];
        let step = 2.0_f64.powi(-40);
        let grid = [1. - step, 1. + step];
        let (uv, tris) = uv_strip_triangles(&[ring], &grid, 2.).unwrap();
        assert!((area(&uv, &tris) - 2.).abs() < 1e-12);

        let narrow = vec![
            [0., 0.],
            [1., 0.],
            [1. + 0.75e-12, 0.5],
            [1. + 1.5e-12, 1.],
            [0., 1.],
        ];
        let (uv, tris) = uv_strip_triangles(&[narrow], &[0.5], 2.).unwrap();
        assert!((area(&uv, &tris) - 1.).abs() < 1e-9);
        assert!(uv.iter().all(|p| (0.0..=1.0).contains(&p[1])));
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Primitive {
    pub source_owner_id: Option<u64>,
    pub object_index: usize,
    pub face_tag: i64,
    pub render_style_id: i64,
    pub material_id: Option<i64>,
    pub vertices: Vec<[f64; 3]>,
    pub normals: Vec<[f64; 3]>,
    pub triangles: Vec<[u32; 3]>,
    /// when set, `vertices` and `normals` are still in the frame
    /// of the graph they were read from (a family symbol's) and this places
    /// them in the document; when `None` they are in the document frame.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frame: Option<crate::native_graphics_traversal::GraphicsTransform>,
    /// Whether a branch flagged not visible lies on the way to it. Only a
    /// decode that includes hidden branches ([`graphics_including_hidden`])
    /// holds any.
    #[serde(default, skip_serializing_if = "is_false")]
    pub hidden: bool,
    /// Whether a filter that rejects the context lies on the way to it. Only
    /// a decode that includes filtered branches ([`graphics_including_filtered`])
    /// holds any.
    #[serde(default, skip_serializing_if = "is_false")]
    pub filtered: bool,
}
fn is_false(value: &bool) -> bool {
    !*value
}
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct GraphicsMeshes {
    /// A successfully decoded face used a null ruled-profile pointer's point.
    /// Body admission still requires the owning element's measured category.
    #[serde(default, skip_serializing_if = "is_false")]
    pub has_collapsed_ruled_profile: bool,
    pub primitives: Vec<Primitive>,
    pub diagnostics: Vec<String>,
    pub unbounded_faces: usize,
    /// Boundary-empty cutout records recognized by an observed saved profile.
    /// Their source records remain in the native graph; no surface is invented.
    #[serde(default)]
    pub empty_trim_faces: usize,
    pub rejected_filters: usize,
    #[serde(default)]
    pub excluded_visibility_branches: usize,
    #[serde(default)]
    pub excluded_non_surface_branches: usize,
    #[serde(default)]
    pub profile_observations: Vec<String>,
}
/// Decode selected saved graphics. Positions and normals are in the owning
/// document frame; length units remain Revit internal feet.
pub fn graphics(g: &ObjectGraph) -> GraphicsMeshes {
    graphics_with_resolver(g, &|_| None)
}
pub fn graphics_with_resolver<'a>(
    g: &'a ObjectGraph,
    resolver: &dyn Fn(u64) -> Option<&'a ObjectGraph>,
) -> GraphicsMeshes {
    graphics_with_resolver_at_detail(g, resolver, 3)
}
/// Decode the explicit saved3D detail representation (native levels1,2,3).
pub fn graphics_with_resolver_at_detail<'a>(
    g: &'a ObjectGraph,
    resolver: &dyn Fn(u64) -> Option<&'a ObjectGraph>,
    detail_level: i64,
) -> GraphicsMeshes {
    graphics_impl(g, resolver, detail_level, false, false, false)
}
/// [`graphics_with_resolver_at_detail`], with `keep_frame` leaving
/// each primitive in its source graph's frame ([`Primitive::frame`]).
pub fn graphics_framed<'a>(
    g: &'a ObjectGraph,
    resolver: &dyn Fn(u64) -> Option<&'a ObjectGraph>,
    detail_level: i64,
    keep_frame: bool,
) -> GraphicsMeshes {
    graphics_impl(g, resolver, detail_level, false, false, keep_frame)
}
/// [`graphics_with_resolver_at_detail`], also decoding the branches whose
/// visibility flags hide them; each [`Primitive`] one lies on the way to is
/// marked [`Primitive::hidden`].
pub fn graphics_including_hidden<'a>(
    g: &'a ObjectGraph,
    resolver: &dyn Fn(u64) -> Option<&'a ObjectGraph>,
    detail_level: i64,
) -> GraphicsMeshes {
    graphics_impl(g, resolver, detail_level, true, false, false)
}
/// [`graphics_including_hidden`], also decoding the children of a filter
/// whose conditions reject the context or are not read; each [`Primitive`]
/// one lies on the way to is marked [`Primitive::filtered`].
pub fn graphics_including_filtered<'a>(
    g: &'a ObjectGraph,
    resolver: &dyn Fn(u64) -> Option<&'a ObjectGraph>,
    detail_level: i64,
) -> GraphicsMeshes {
    graphics_impl(g, resolver, detail_level, true, true, false)
}
/// Whether a solid that lists `faces` faces and decoded to `meshes` is tried for the repair
/// of a corner its edges miss. Public for `tests/planar_saved_corner.rs` only.
#[doc(hidden)]
pub fn planar_corner_wanted(faces: usize, meshes: &[Primitive]) -> bool {
    planar_corner::wanted(faces, meshes)
}
fn graphics_impl<'a>(
    g: &'a ObjectGraph,
    resolver: &dyn Fn(u64) -> Option<&'a ObjectGraph>,
    detail_level: i64,
    include_hidden: bool,
    include_filtered: bool,
    keep_frame: bool,
) -> GraphicsMeshes {
    let walk = |keep_light_sources: bool| {
        graphics_from(
            g,
            resolver,
            crate::native_graphics_traversal::select_graphics_impl(
                g,
                resolver,
                detail_level,
                include_hidden,
                include_filtered,
                keep_light_sources,
            ),
            keep_frame,
        )
    };
    let (out, light_source_filters) = walk(false);
    // A light-source filter that is all an element draws is its body, not a
    // light beside it: Snowdon Towers' 17 Honey-Locust trees draw nothing but
    // such a filter, a `GImposter` with the tree's mesh.
    if out.primitives.is_empty() && light_source_filters > 0 {
        return walk(true).0;
    }
    out
}
/// The meshes of `selection`, and how many light-source filters it left out.
fn graphics_from<'a>(
    g: &'a ObjectGraph,
    resolver: &dyn Fn(u64) -> Option<&'a ObjectGraph>,
    selection: crate::native_graphics_traversal::GraphicsSelection,
    keep_frame: bool,
) -> (GraphicsMeshes, usize) {
    let light_source_filters = selection.light_source_filters;
    let mut out = GraphicsMeshes {
        diagnostics: selection
            .diagnostics
            .iter()
            .map(|d| format!("object {}: {}", d.object_index, d.message))
            .collect(),
        rejected_filters: selection.rejected_filters,
        excluded_visibility_branches: selection.excluded_visibility_branches,
        excluded_non_surface_branches: selection.excluded_non_surface_branches,
        profile_observations: selection.profile_observations,
        ..Default::default()
    };
    let mut pointer_indices = BTreeMap::new();
    // Each owner graph's empty-trim evidence, from one walk of it: the walk
    // for each unbounded face cost faces × objects.
    let mut empty_trims = BTreeMap::new();
    for selected in selection.selected {
        let g = match selected.source_owner_id {
            None => g,
            Some(id) => match resolver(id) {
                Some(graph) => graph,
                None => {
                    out.diagnostics
                        .push(format!("resolved graphics owner {id} disappeared"));
                    continue;
                }
            },
        };
        let index = pointer_indices
            .entry(selected.source_owner_id)
            .or_insert_with(|| PointerIndex::new(g));
        let oi = selected.object_index;
        let obj = &g.objects[oi];
        let mut decoded = Vec::new();
        let result = (|| -> Result<()> {
            if obj.class_name == "Geometry" {
                let primitive = |m: FaceMesh| {
                    let normals = if m.normals.len() == m.vertices.len() {
                        m.normals
                    } else {
                        vec![m.normal; m.vertices.len()]
                    };
                    Primitive {
                        source_owner_id: selected.source_owner_id,
                        object_index: oi,
                        face_tag: m.face_tag,
                        render_style_id: m.render_style_id,
                        material_id: None,
                        vertices: m.vertices,
                        normals,
                        triangles: m.triangles,
                        frame: None,
                        hidden: selected.hidden,
                        filtered: selected.filtered,
                    }
                };
                let prior_unbounded = out.unbounded_faces;
                let prior_empty_trim = out.empty_trim_faces;
                let faces = obj.fields["m_pFaces"]
                    .as_array()
                    .context("geometry faces")?;
                for ptr in faces {
                    let fi = index.resolve(oi, ptr)?.context("null geometry face")?;
                    match face_indexed(g, index, fi)? {
                        Some(m) => {
                            let face = &g.objects[fi];
                            if let Some(si) = index.resolve(fi, &face.fields["m_pSurf"])? {
                                let surface = &g.objects[si];
                                if surface.class_name == "RuledSurf"
                                    && ["m_pProfileCurve1", "m_pProfileCurve2"].iter().any(|name| {
                                        surface.fields[*name]["pointer_token"].as_u64() == Some(0)
                                    })
                                {
                                    out.has_collapsed_ruled_profile = true;
                                }
                            }
                            decoded.push(primitive(m));
                        }
                        None => {
                            let empty_trim = empty_trims
                                .entry(selected.source_owner_id)
                                .or_insert_with(|| {
                                    crate::native_empty_faces::EmptyTrimIndex::new(g)
                                });
                            if empty_trim.is_observed_empty_trim_face(g, fi) {
                                out.empty_trim_faces += 1;
                            } else {
                                out.unbounded_faces += 1;
                            }
                        }
                    }
                }
                // A plane face joins edge ends up to `PLANE_JOINT_FEET` apart, so a
                // gap at a corner leaves the shell open rather than refused. The
                // repair takes all of the carrier's faces together, or none.
                if planar_corner_wanted(faces.len(), &decoded)
                    && let Ok(meshes) = planar_corner::repair(g, index, oi)
                {
                    out.unbounded_faces = prior_unbounded;
                    out.empty_trim_faces = prior_empty_trim;
                    decoded = meshes.into_iter().map(primitive).collect();
                }
            } else if obj.class_name == "GPolyMesh" {
                let ti = index
                    .resolve(oi, &obj.fields["m_pFacetedTopology"])?
                    .context("faceted topology")?;
                let topology = &g.objects[ti];
                // FacetedTopology0 (ordinary meshes) and FacetedTopology8 (RPC
                ensure!(
                    topology.class_name.starts_with("FacetedTopology"),
                    "unsupported faceted topology"
                );
                let f = &topology.fields;
                let vertices = f["m_pointsArr"]
                    .as_array()
                    .context("mesh points")?
                    .iter()
                    .map(point::<3>)
                    .collect::<Result<Vec<_>>>()?;
                let normals = match f["m_normalsArr"].as_array() {
                    Some(a) => a.iter().map(point::<3>).collect::<Result<Vec<_>>>()?,
                    None => Vec::new(),
                };
                // Binding 0 is the ordinary mesh's; binding 2 is one normal
                // per facet, which every RPC mesh (FacetedTopology8) of
                // rac_basic 2024 and Technical School 2026 carries
                // (normals = facets on all of them). Without accepting
                // it no RPC tree, person or car decoded.
                ensure!(
                    normals.is_empty() || matches!(f["m_normalsFlag"].as_u64(), Some(0 | 2)),
                    "unsupported normal binding"
                );
                let triangles = f["m_facetsArr"]
                    .as_array()
                    .context("mesh facets")?
                    .iter()
                    .map(|v| -> Result<[u32; 3]> {
                        let a = v.as_array().context("facet array")?;
                        ensure!(a.len() == 3, "nontriangle facet");
                        let mut t = [0; 3];
                        for i in 0..3 {
                            t[i] = u32::try_from(a[i].as_u64().context("facet index")?)?;
                            ensure!((t[i] as usize) < vertices.len(), "facet index bounds")
                        }
                        Ok(t)
                    })
                    .collect::<Result<Vec<_>>>()?;
                // Normals that do not match the facets are left out; the
                // facet normal is computed from the triangle.
                let normals = if normals.len() == triangles.len() {
                    normals
                } else {
                    Vec::new()
                };
                let facet_normals = !normals.is_empty();

                let mut expanded_vertices = Vec::new();
                let mut expanded_normals = Vec::new();
                let mut expanded_triangles = Vec::new();
                for (i, t) in triangles.iter().enumerate() {
                    let base = expanded_vertices.len() as u32;
                    let normal = if facet_normals {
                        normals[i]
                    } else {
                        let a = vertices[t[0] as usize];
                        let b = vertices[t[1] as usize];
                        let c = vertices[t[2] as usize];
                        let u: [f64; 3] = std::array::from_fn(|k| b[k] - a[k]);
                        let v: [f64; 3] = std::array::from_fn(|k| c[k] - a[k]);
                        [
                            u[1] * v[2] - u[2] * v[1],
                            u[2] * v[0] - u[0] * v[2],
                            u[0] * v[1] - u[1] * v[0],
                        ]
                    };
                    for idx in t {
                        expanded_vertices.push(vertices[*idx as usize]);
                        expanded_normals.push(normal);
                    }
                    expanded_triangles.push([base, base + 1, base + 2]);
                }
                let (vertices, normals, triangles) =
                    (expanded_vertices, expanded_normals, expanded_triangles);
                decoded.push(Primitive {
                    source_owner_id: selected.source_owner_id,
                    object_index: oi,
                    face_tag: obj.fields["m_GInfo"]["m_tag"].as_i64().unwrap_or(-1),
                    render_style_id: crate::native_metadata::identifier(
                        &obj.fields["m_interiorGStyleID"],
                    )
                    .context("polymesh style")?,
                    material_id: Some(
                        crate::native_metadata::identifier(&obj.fields["m_materialID"])
                            .context("polymesh material")?,
                    )
                    .filter(|v| *v >= 0),
                    vertices,
                    normals,
                    triangles,
                    frame: None,
                    hidden: selected.hidden,
                    filtered: selected.filtered,
                })
            }
            for mesh in &mut decoded {
                if keep_frame {
                    mesh.frame = Some(selected.world_transform);
                } else {
                    transform(mesh, selected.world_transform)?
                }
            }
            Ok(())
        })();
        match result {
            Ok(()) => out.primitives.extend(decoded),
            Err(e) => out.diagnostics.push(format!("object {oi}: {e:#}")),
        }
    }
    (out, light_source_filters)
}
/// Place `p` in the document by `m` (positions, normals and, for a mirroring
/// `m`, the winding).
pub fn transform(p: &mut Primitive, m: [[f64; 4]; 4]) -> Result<()> {
    let a = [m[0][0], m[1][0], m[2][0]];
    let b = [m[0][1], m[1][1], m[2][1]];
    let c = [m[0][2], m[1][2], m[2][2]];
    let cp = |a: [f64; 3], b: [f64; 3]| {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    };
    let bc = cp(b, c);
    let ca = cp(c, a);
    let ab = cp(a, b);
    let det = (0..3).map(|i| a[i] * bc[i]).sum::<f64>();
    ensure!(
        det.is_finite() && det.abs() > 1e-12,
        "singular graphics transform"
    );
    for v in &mut p.vertices {
        let old = *v;
        *v = std::array::from_fn(|i| m[i][3] + (0..3).map(|j| m[i][j] * old[j]).sum::<f64>());
        ensure!(
            v.iter().all(|x| x.is_finite()),
            "nonfinite transformed vertex"
        )
    }
    for n in &mut p.normals {
        let old = *n;
        *n = std::array::from_fn(|i| (bc[i] * old[0] + ca[i] * old[1] + ab[i] * old[2]) / det);
        let len = n.iter().map(|v| v * v).sum::<f64>().sqrt();
        ensure!(len > 1e-12 && len.is_finite(), "invalid transformed normal");
        for v in n {
            *v /= len
        }
    }
    if det < 0. {
        for t in &mut p.triangles {
            t.swap(1, 2)
        }
    }
    Ok(())
}

#[cfg(test)]
mod s379_tests {
    use super::convex_trim_columns;

    #[test]
    fn a_mitred_trim_spans_between_its_sloped_ends() {
        // A wall sweep's cylinder face: u across the arc, v along the sweep,
        // both ends mitred.
        let trim = [[0.0, 0.0], [1.0, 1.0], [1.0, 9.0], [0.0, 10.0]];
        let span = convex_trim_columns(trim.to_vec(), 1e-9).expect("convex");
        assert_eq!(span(0.0), (0.0, 10.0));
        assert_eq!(span(0.5), (0.5, 9.5));
        assert_eq!(span(1.0), (1.0, 9.0));
        let notched = [[0.0, 0.0], [2.0, 0.0], [1.0, 1.0], [2.0, 2.0], [0.0, 2.0]];
        assert!(convex_trim_columns(notched.to_vec(), 1e-9).is_none());
    }
}
