//! The openings each element is voided by, cut out of its drawn body for the
//! viewer's GLB ([`super::gltf`]).
//!
//! The STEP file keeps an element's body whole and voids it through
//! `IfcRelVoidsElement`, which an IFC viewer subtracts. The GLB has no such
//! relation, so an opening is subtracted here from the host's triangles: every
//! opening the STEP writer writes, placed as it places it, in the host's own
//! frame.
//!
//! An opening is a prism: a plane outline swept along a vector. The outline
//! is cut into convex pieces (its triangulation, or itself where it is
//! convex). The host's triangles lose what lies inside any piece, boundary
//! included, and the opening's own faces are added where they lie inside the
//! host, wound to face into the void. "Inside the host" is the mesh's
//! generalised winding number, so a body need not be convex; a body that is
//! not closed (a two-sided shape) gets its hole but no reveals.
//!
//! Most hosts need none of it: where Revit's saved graphics decode, the drawn
//! body is Revit's own, its openings already cut, and it is left as it is
//! ([`drawn_as_saved`]).
//!
//! The pieces are joined corner to corner ([`joined`]), so the feature edges
//! drawn over the body are the opening's and never the seams between pieces.

use super::IfcModel;
use super::body_geometry::NO_FACE_MATERIAL;
use super::body_geometry::{MAX_TRIANGULATED_POINTS, Mesh, Placement, Point2, exact_section};
use super::entities::{Extrusion, IfcEntity, OpeningCut, ProfileDef};
use crate::vector_math::{cross, dot, sub};
use std::cell::Cell as Counter;
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// Distance within which a point lies on a plane, feet (0.03 mm). Revit
/// saves an opening that ends at its wall's face a few hundred-thousandths of
/// a foot short of it or past it; the sliver of wall that would leave is
/// rounding, and is cut away with the opening.
const ON_PLANE_FEET: f64 = 1e-4;

/// Surface an opening must remove before a body is redrawn, square feet.
const REMOVED_SQUARE_FEET: f64 = 1e-6;

/// How far behind a reveal its body is looked for, feet: well inside
/// [`ON_PLANE_FEET`], so the thinnest sliver of body an opening leaves keeps
/// its reveal.
const BEHIND_FEET: f64 = ON_PLANE_FEET / 100.0;

/// Area below which a clipped piece is dropped, square feet.
const SLIVER_SQUARE_FEET: f64 = 1e-10;

/// Steps one host may take, preparing its openings ([`openings_by_host`]) and
/// cutting them out of every layer of its body ([`subtract`]): an outline's
/// point set against another to triangulate or compare it, a corner of a piece set against a
/// plane, a piece set against an opening's box, a triangle of the body read
/// for a point, or a corner looked for along an edge. The pieces grow with the
/// square of the openings' sides and each reveal is tested against every
/// triangle, and a hostile file sets both, so a body past them is drawn whole,
/// as one whose openings do not triangulate is. The most a body of 126 public
/// project files takes is 2,767,034, a twelfth of it.
const MAX_BODY_STEPS: u64 = 1 << 25;

/// Steps the bodies of one model may take together: [`MODEL_STEPS`], twice what
/// one body may, so that one body drawn whole leaves the others their cuts, and
/// [`MODEL_STEPS_PER_BODY`] for each body with an opening, so that the work
/// stays in proportion to the model however large it is. The most one of those
/// files takes is 11.7 million.
const MODEL_STEPS: u64 = 2 * MAX_BODY_STEPS;
const MODEL_STEPS_PER_BODY: u64 = 1 << 18;

/// Openings one body may have and still be cut: each is set against the ones
/// before it, to keep one of those that coincide. The most a body of those
/// files has is 33.
const MAX_BODY_OPENINGS: usize = 4096;

/// The steps left to one body ([`MAX_BODY_STEPS`]) and to its model
/// ([`MODEL_STEPS`]).
#[derive(Debug)]
pub(crate) struct Steps {
    body: Counter<u64>,
    model: Counter<u64>,
}

impl Steps {
    /// The steps of a model that has openings in `bodies` of its bodies.
    pub(crate) fn new(bodies: usize) -> Self {
        let bodies = u64::try_from(bodies).unwrap_or(u64::MAX);
        Self {
            body: Counter::new(MAX_BODY_STEPS),
            model: Counter::new(
                MODEL_STEPS.saturating_add(MODEL_STEPS_PER_BODY.saturating_mul(bodies)),
            ),
        }
    }

    /// Go on with the body that has `left` steps.
    pub(crate) fn start_body(&self, left: u64) {
        self.body.set(left);
    }

    /// Take `steps`; `None` once the body or the model has none left.
    fn take(&self, steps: usize) -> Option<()> {
        let steps = u64::try_from(steps).ok()?;
        self.body.set(self.body.get().checked_sub(steps)?);
        self.model.set(self.model.get().checked_sub(steps)?);
        Some(())
    }
}

/// A plane: points `p` with `dot(normal, p) <= offset` lie inside.
#[derive(Debug, Clone, Copy)]
struct Plane {
    normal: [f64; 3],
    offset: f64,
}

impl Plane {
    fn distance(&self, p: [f64; 3]) -> f64 {
        dot(self.normal, p) - self.offset
    }
}

/// One convex piece of an opening: the planes bounding it.
#[derive(Debug, Clone)]
struct Cell {
    planes: Vec<Plane>,
    min: [f64; 3],
    max: [f64; 3],
}

impl Cell {
    /// Whether `face` lies on a side of the cell that faces `outward`.
    fn has_face(&self, face: &[[f64; 3]], outward: [f64; 3]) -> bool {
        self.planes.iter().any(|plane| {
            dot(plane.normal, outward) > 0.0
                && face
                    .iter()
                    .all(|&p| plane.distance(p).abs() <= ON_PLANE_FEET)
        })
    }
}

/// An opening in its host's frame: `outline` swept along `sweep`.
#[derive(Debug, Clone)]
pub(crate) struct OpeningPrism {
    /// The points the triangles index, in the host's frame.
    outline: Vec<[f64; 3]>,
    /// The outline's outer ring, then its holes, wound the other way.
    rings: Vec<Vec<[f64; 3]>>,
    /// Triangles over `outline` covering what lies between the rings.
    triangles: Vec<[usize; 3]>,
    sweep: [f64; 3],
    cells: Vec<Cell>,
}

/// Frame a plane outline is drawn in: `origin + x * u + y * v`.
struct OutlineFrame {
    origin: [f64; 3],
    u: [f64; 3],
    v: [f64; 3],
}

impl OpeningPrism {
    /// The prism of `sketch`, or `None` where it has no volume.
    fn new(sketch: &Sketch) -> Option<OpeningPrism> {
        let Sketch {
            outline,
            holes,
            frame,
            sweep,
        } = sketch;
        let sweep = *sweep;
        if !sweep.iter().all(|v| v.is_finite()) || dot(sweep, sweep).sqrt() <= ON_PLANE_FEET {
            return None;
        }
        // Exactly the outline: where it does not triangulate (a ring that
        // crosses itself) the body is left whole, never cut by a box around it.
        let section = exact_section(outline, holes)?;
        let at = |&(x, y): &Point2| {
            [
                frame.origin[0] + x * frame.u[0] + y * frame.v[0],
                frame.origin[1] + x * frame.u[1] + y * frame.v[1],
                frame.origin[2] + x * frame.u[2] + y * frame.v[2],
            ]
        };
        let outline3: Vec<[f64; 3]> = section.cap_points.iter().map(at).collect();
        let rings: Vec<Vec<[f64; 3]>> = section
            .rings
            .iter()
            .map(|ring| ring.iter().map(at).collect())
            .collect();
        if outline3.iter().flatten().any(|v| !v.is_finite()) {
            return None;
        }
        let triangles: Vec<[usize; 3]> = section
            .cap_triangles
            .iter()
            .map(|&[a, b, c]| [a as usize, b as usize, c as usize])
            .collect();
        let pieces: Vec<Vec<[f64; 3]>> = if rings.len() == 1 && is_convex(&section.rings[0]) {
            vec![outline3.clone()]
        } else {
            triangles
                .iter()
                .map(|t| t.iter().map(|&i| outline3[i]).collect())
                .collect()
        };
        let cells: Vec<Cell> = pieces
            .iter()
            .filter_map(|base| prism_cell(base, sweep))
            .collect();
        if cells.is_empty() {
            return None;
        }
        Some(OpeningPrism {
            outline: outline3,
            rings,
            triangles,
            sweep,
            cells,
        })
    }

    /// The same prism in another frame: `map` moves a point.
    fn mapped(&self, map: impl Fn([f64; 3]) -> [f64; 3]) -> Option<OpeningPrism> {
        let origin = map([0.0; 3]);
        let outline: Vec<[f64; 3]> = self.outline.iter().map(|&p| map(p)).collect();
        let sweep = sub(map(self.sweep), origin);
        let pieces: Vec<Vec<[f64; 3]>> = if self.cells.len() == 1 {
            vec![outline.clone()]
        } else {
            self.triangles
                .iter()
                .map(|t| t.iter().map(|&i| outline[i]).collect())
                .collect()
        };
        let cells: Vec<Cell> = pieces
            .iter()
            .filter_map(|base| prism_cell(base, sweep))
            .collect();
        (!cells.is_empty()).then(|| OpeningPrism {
            outline,
            rings: self
                .rings
                .iter()
                .map(|ring| ring.iter().map(|&p| map(p)).collect())
                .collect(),
            triangles: self.triangles.clone(),
            sweep,
            cells,
        })
    }

    /// Whether `other` is the same prism, to within [`ON_PLANE_FEET`]; `None`
    /// where the steps run out.
    fn same_as(&self, other: &OpeningPrism, steps: &Steps) -> Option<bool> {
        let near = |a: [f64; 3], b: [f64; 3]| {
            let d = sub(a, b);
            dot(d, d).sqrt() <= ON_PLANE_FEET * 10.0
        };
        let mut compared = 1;
        let same = self.outline.len() == other.outline.len()
            && self.rings.len() == other.rings.len()
            && near(self.sweep, other.sweep)
            && self.outline.iter().zip(&other.outline).all(|(&a, &b)| {
                compared += 1;
                near(a, b)
            });
        steps.take(compared)?;
        Some(same)
    }

    /// The opening's faces, each wound to face out of the prism.
    fn faces(&self) -> Vec<Vec<[f64; 3]>> {
        let mut faces = Vec::new();
        let top = |p: [f64; 3]| add(p, self.sweep);
        // Facing `outward`: reversed where its own winding faces the other way.
        let mut push = |mut face: Vec<[f64; 3]>, outward: [f64; 3]| {
            if dot(newell(&face), outward) < 0.0 {
                face.reverse();
            }
            faces.push(face);
        };
        for t in &self.triangles {
            let base: Vec<[f64; 3]> = t.iter().map(|&i| self.outline[i]).collect();
            let lid: Vec<[f64; 3]> = base.iter().map(|&p| top(p)).collect();
            push(base, scale(self.sweep, -1.0));
            push(lid, self.sweep);
        }
        // The outer ring runs counter-clockwise about its own normal, so an
        // edge's outside lies along the edge crossed with that normal; a
        // hole runs the other way, so its outside is into the hole.
        let normal = self.rings.first().map_or([0.0; 3], |ring| newell(ring));
        for ring in &self.rings {
            for i in 0..ring.len() {
                let a = ring[i];
                let b = ring[(i + 1) % ring.len()];
                push(vec![a, b, top(b), top(a)], cross(sub(b, a), normal));
            }
        }
        faces
    }
}

/// The convex cell of a convex `base` polygon swept along `sweep`.
fn prism_cell(base: &[[f64; 3]], sweep: [f64; 3]) -> Option<Cell> {
    if base.len() < 3 {
        return None;
    }
    let n = unit(newell(base))?;
    let centre = add(polygon_centre(base), scale(sweep, 0.5));
    let mut planes = Vec::with_capacity(base.len() + 2);
    let mut push = |normal: [f64; 3], through: [f64; 3]| {
        let mut plane = Plane {
            normal,
            offset: dot(normal, through),
        };
        if plane.distance(centre) > 0.0 {
            plane = Plane {
                normal: scale(normal, -1.0),
                offset: -plane.offset,
            };
        }
        planes.push(plane);
    };
    // A sweep in the outline's plane has no volume.
    if dot(n, sweep).abs() <= ON_PLANE_FEET {
        return None;
    }
    push(n, base[0]);
    push(n, add(base[0], sweep));
    for i in 0..base.len() {
        let a = base[i];
        let b = base[(i + 1) % base.len()];
        if let Some(normal) = unit(cross(sub(b, a), sweep)) {
            push(normal, a);
        }
    }
    let mut min = [f64::INFINITY; 3];
    let mut max = [f64::NEG_INFINITY; 3];
    for &p in base {
        for q in [p, add(p, sweep)] {
            for k in 0..3 {
                min[k] = min[k].min(q[k]);
                max[k] = max[k].max(q[k]);
            }
        }
    }
    Some(Cell { planes, min, max })
}

fn is_convex(ring: &[Point2]) -> bool {
    let n = ring.len();
    (0..n).all(|i| {
        let (a, b, c) = (ring[i], ring[(i + 1) % n], ring[(i + 2) % n]);
        (b.0 - a.0) * (c.1 - b.1) - (b.1 - a.1) * (c.0 - b.0) >= -1e-12
    })
}

fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn scale(a: [f64; 3], k: f64) -> [f64; 3] {
    [a[0] * k, a[1] * k, a[2] * k]
}

fn unit(v: [f64; 3]) -> Option<[f64; 3]> {
    let length = dot(v, v).sqrt();
    (length.is_finite() && length > 1e-12).then(|| scale(v, 1.0 / length))
}

/// A polygon's normal (Newell's method), its length twice the area.
fn newell(polygon: &[[f64; 3]]) -> [f64; 3] {
    let mut n = [0.0; 3];
    for i in 0..polygon.len() {
        let a = polygon[i];
        let b = polygon[(i + 1) % polygon.len()];
        n[0] += (a[1] - b[1]) * (a[2] + b[2]);
        n[1] += (a[2] - b[2]) * (a[0] + b[0]);
        n[2] += (a[0] - b[0]) * (a[1] + b[1]);
    }
    n
}

fn polygon_centre(polygon: &[[f64; 3]]) -> [f64; 3] {
    let mut sum = [0.0; 3];
    for &p in polygon {
        sum = add(sum, p);
    }
    scale(sum, 1.0 / polygon.len().max(1) as f64)
}

fn area(polygon: &[[f64; 3]]) -> f64 {
    dot(newell(polygon), newell(polygon)).sqrt() / 2.0
}

/// `polygon` split by `plane` into the part outside it and the part inside,
/// a point on the plane counting as inside. Both keep the polygon's winding.
fn split(polygon: &[[f64; 3]], plane: &Plane) -> (Vec<[f64; 3]>, Vec<[f64; 3]>) {
    let mut outside = Vec::new();
    let mut inside = Vec::new();
    let n = polygon.len();
    for i in 0..n {
        let p = polygon[i];
        let q = polygon[(i + 1) % n];
        let (dp, dq) = (plane.distance(p), plane.distance(q));
        // A point on the plane belongs to both parts.
        if dp >= -ON_PLANE_FEET {
            outside.push(p);
        }
        if dp <= ON_PLANE_FEET {
            inside.push(p);
        }
        // An edge from strictly one side to strictly the other crosses.
        if (dp > ON_PLANE_FEET && dq < -ON_PLANE_FEET)
            || (dp < -ON_PLANE_FEET && dq > ON_PLANE_FEET)
        {
            let t = dp / (dp - dq);
            let x = add(p, scale(sub(q, p), t));
            outside.push(x);
            inside.push(x);
        }
    }
    // A part needs a point strictly on its side; a polygon lying on the
    // plane is inside it.
    let any_out = polygon.iter().any(|&p| plane.distance(p) > ON_PLANE_FEET);
    let any_in = polygon.iter().any(|&p| plane.distance(p) < -ON_PLANE_FEET);
    if !any_out {
        return (Vec::new(), polygon.to_vec());
    }
    if !any_in {
        return (polygon.to_vec(), Vec::new());
    }
    let keep = |polygon: Vec<[f64; 3]>| {
        if polygon.len() >= 3 && area(&polygon) > SLIVER_SQUARE_FEET {
            polygon
        } else {
            Vec::new()
        }
    };
    (keep(outside), keep(inside))
}

fn bounds(polygon: &[[f64; 3]]) -> ([f64; 3], [f64; 3]) {
    let mut min = [f64::INFINITY; 3];
    let mut max = [f64::NEG_INFINITY; 3];
    for p in polygon {
        for k in 0..3 {
            min[k] = min[k].min(p[k]);
            max[k] = max[k].max(p[k]);
        }
    }
    (min, max)
}

fn overlaps(cell: &Cell, (min, max): ([f64; 3], [f64; 3])) -> bool {
    (0..3).all(|k| min[k] <= cell.max[k] + ON_PLANE_FEET && max[k] >= cell.min[k] - ON_PLANE_FEET)
}

/// The parts of `polygon` outside every cell, or `None` where the steps run
/// out.
fn outside_cells<'a>(
    polygon: Vec<[f64; 3]>,
    cells: impl Iterator<Item = &'a Cell>,
    steps: &Steps,
) -> Option<Vec<Vec<[f64; 3]>>> {
    let mut pieces = vec![polygon];
    for cell in cells {
        steps.take(pieces.len())?;
        let mut next = Vec::with_capacity(pieces.len());
        for piece in pieces {
            if !overlaps(cell, bounds(&piece)) {
                next.push(piece);
                continue;
            }
            let mut rest = piece;
            for plane in &cell.planes {
                steps.take(rest.len())?;
                let (outside, inside) = split(&rest, plane);
                if !outside.is_empty() {
                    next.push(outside);
                }
                rest = inside;
                if rest.is_empty() {
                    break;
                }
            }
        }
        pieces = next;
    }
    Some(pieces)
}

/// The generalised winding number of a closed mesh about `p`: 1 inside, 0
/// outside, a half on its surface.
fn winding_number(mesh: &Mesh, p: [f64; 3]) -> f64 {
    let mut total = 0.0;
    for &[a, b, c] in &mesh.triangles {
        let (Some(&a), Some(&b), Some(&c)) = (
            mesh.vertices.get(a as usize),
            mesh.vertices.get(b as usize),
            mesh.vertices.get(c as usize),
        ) else {
            continue;
        };
        let (a, b, c) = (sub(a, p), sub(b, p), sub(c, p));
        let (la, lb, lc) = (dot(a, a).sqrt(), dot(b, b).sqrt(), dot(c, c).sqrt());
        let numerator = dot(a, cross(b, c));
        let denominator = la * lb * lc + dot(a, b) * lc + dot(b, c) * la + dot(c, a) * lb;
        total += 2.0 * numerator.atan2(denominator);
    }
    total / (4.0 * std::f64::consts::PI)
}

/// The distinct planes of a mesh's triangles, or `None` where the steps run
/// out.
fn mesh_planes(mesh: &Mesh, steps: &Steps) -> Option<Vec<Plane>> {
    let mut planes: Vec<Plane> = Vec::new();
    for &[a, b, c] in &mesh.triangles {
        let (Some(&a), Some(&b), Some(&c)) = (
            mesh.vertices.get(a as usize),
            mesh.vertices.get(b as usize),
            mesh.vertices.get(c as usize),
        ) else {
            continue;
        };
        let Some(normal) = unit(cross(sub(b, a), sub(c, a))) else {
            continue;
        };
        let plane = Plane {
            normal,
            offset: dot(normal, a),
        };
        steps.take(planes.len())?;
        let known = planes.iter().any(|q| {
            let same = dot(q.normal, plane.normal);
            (same > 1.0 - 1e-9 && (q.offset - plane.offset).abs() <= ON_PLANE_FEET)
                || (same < -1.0 + 1e-9 && (q.offset + plane.offset).abs() <= ON_PLANE_FEET)
        });
        if !known {
            planes.push(plane);
        }
    }
    Some(planes)
}

/// The parts of `polygon` with `mesh` behind them: the polygon is cut by
/// every plane of the mesh's triangles that crosses it, so each part lies
/// wholly inside or wholly outside, and a part is kept where the mesh winds
/// about a point just behind its centre. `None` where the steps run out.
fn inside_mesh(
    polygon: Vec<[f64; 3]>,
    mesh: &Mesh,
    planes: &[Plane],
    steps: &Steps,
) -> Option<Vec<Vec<[f64; 3]>>> {
    let mut pieces = vec![polygon];
    for plane in planes {
        let mut next = Vec::with_capacity(pieces.len());
        for piece in pieces {
            steps.take(piece.len())?;
            let crossed = piece.iter().any(|&p| plane.distance(p) > ON_PLANE_FEET)
                && piece.iter().any(|&p| plane.distance(p) < -ON_PLANE_FEET);
            if !crossed {
                next.push(piece);
                continue;
            }
            let (outside, inside) = split(&piece, plane);
            next.extend([outside, inside].into_iter().filter(|p| !p.is_empty()));
        }
        pieces = next;
    }
    // A piece faces into the void with the body's material behind it, tested
    // just behind its centre. Where it lies on a face of the body that faces
    // it, to within [`ON_PLANE_FEET`], the opening ends there and the material
    // up to that face is rounding, so it is looked for past that distance: it
    // is there where the body is solids set side by side and the opening ends
    // at their joint.
    let mut kept = Vec::new();
    for piece in pieces {
        // Both tests read every triangle.
        steps.take(mesh.triangles.len().saturating_mul(2))?;
        let Some(normal) = unit(newell(&piece)) else {
            continue;
        };
        let centre = polygon_centre(&piece);
        let behind = if on_surface(mesh, centre, normal) {
            2.0 * ON_PLANE_FEET
        } else {
            BEHIND_FEET
        };
        if winding_number(mesh, sub(centre, scale(normal, behind))) > 0.5 {
            kept.push(piece);
        }
    }
    Some(kept)
}

/// Whether `p`, on a plane facing `normal`, lies on a triangle of `mesh` in
/// that plane facing the other way, to within [`ON_PLANE_FEET`]: on the face
/// of the body the opening ends at. A triangle facing the same way is a side
/// of a hole the body already has, which the reveal takes the place of.
fn on_surface(mesh: &Mesh, p: [f64; 3], normal: [f64; 3]) -> bool {
    triangles_of(mesh).any(|[a, b, c]| {
        let Some(n) = unit(cross(sub(b, a), sub(c, a))) else {
            return false;
        };
        if dot(n, normal) > -1.0 + 1e-9 || dot(n, sub(p, a)).abs() > ON_PLANE_FEET {
            return false;
        }
        // Inside the triangle, edges included, to within the tolerance.
        [(a, b), (b, c), (c, a)].iter().all(|&(from, to)| {
            unit(cross(n, sub(to, from)))
                .is_none_or(|inward| dot(inward, sub(p, from)) >= -ON_PLANE_FEET)
        })
    })
}

/// A convex piece of the cut body, and the triangle of the body it is part of:
/// `None` for a reveal.
type Piece = (Vec<[f64; 3]>, Option<usize>);

/// Each point's number, points within [`ON_PLANE_FEET`] of one already
/// numbered sharing its number, and the numbered points.
fn weld(pieces: &[Piece]) -> (Vec<Vec<usize>>, Vec<[f64; 3]>) {
    let mut points: Vec<[f64; 3]> = Vec::new();
    let mut grid: HashMap<[i64; 3], Vec<usize>> = HashMap::new();
    let mut number = |p: [f64; 3]| -> usize {
        let cell = p.map(|v| (v / ON_PLANE_FEET).floor() as i64);
        for i in 0..27_i64 {
            let near = [i % 3, i / 3 % 3, i / 9];
            let near: [i64; 3] = std::array::from_fn(|k| cell[k].saturating_add(near[k] - 1));
            let found = grid.get(&near).into_iter().flatten().find(|&&q| {
                let d = sub(points[q], p);
                dot(d, d).sqrt() <= ON_PLANE_FEET
            });
            if let Some(&found) = found {
                return found;
            }
        }
        points.push(p);
        grid.entry(cell).or_default().push(points.len() - 1);
        points.len() - 1
    };
    let rings = pieces
        .iter()
        .map(|(polygon, _)| {
            let mut ring: Vec<usize> = polygon.iter().map(|&p| number(p)).collect();
            ring.dedup();
            while ring.len() > 1 && ring.first() == ring.last() {
                ring.pop();
            }
            ring
        })
        .collect();
    (rings, points)
}

/// The mesh of `pieces` of `mesh`, joined corner to corner: a corner of one
/// piece along another's edge is a corner of both, so no seam is open and an
/// edge between two pieces of one face has a triangle on each side, which
/// [`super::gltf::feature_edges`] does not draw. Each triangle keeps the
/// material and the texture coordinates of the triangle it is part of. A reveal
/// takes the body's material where all of its faces have one, else the
/// element's own colour. `None` where the steps run out.
fn joined(mesh: &Mesh, pieces: &[Piece], steps: &Steps) -> Option<Mesh> {
    let coloured =
        !mesh.face_materials.is_empty() && mesh.face_materials.len() == mesh.triangles.len();
    let textured = !mesh.uvs.is_empty() && mesh.uvs.len() == mesh.vertices.len();
    let reveal_material = match mesh.face_materials.split_first() {
        Some((first, rest)) if rest.iter().all(|m| m == first) => *first,
        _ => NO_FACE_MATERIAL,
    };
    steps.take(pieces.iter().map(|(polygon, _)| polygon.len()).sum())?;
    let (rings, points) = weld(pieces);
    // The points in order along each axis: an edge reads those between its
    // ends on the axis that has the fewest.
    let along: [Vec<usize>; 3] = std::array::from_fn(|k| {
        let mut order: Vec<usize> = (0..points.len()).collect();
        order.sort_by(|&a, &b| points[a][k].total_cmp(&points[b][k]));
        order
    });
    let mut out = Mesh::default();
    for ((_, source), ring) in pieces.iter().zip(&rings) {
        let mut corners: Vec<[f64; 3]> = Vec::with_capacity(ring.len());
        for (i, &a) in ring.iter().enumerate() {
            let b = ring[(i + 1) % ring.len()];
            corners.push(points[a]);
            corners.extend(between(a, b, &points, &along, steps)?);
        }
        if corners.len() < 3 || area(&corners) <= SLIVER_SQUARE_FEET {
            continue;
        }
        let Ok(base) = u32::try_from(out.vertices.len()) else {
            return Some(out);
        };
        let n = corners.len();
        // A fan from a corner no edge through which holds another corner, else
        // from the centre: a triangle along a straight edge has no area.
        let flat = |i: usize| {
            (1..n - 1).any(|k| {
                let t = [corners[i], corners[(i + k) % n], corners[(i + k + 1) % n]];
                area(&t) <= SLIVER_SQUARE_FEET
            })
        };
        let start = if n == 3 {
            Some(0)
        } else {
            steps.take(n.saturating_mul(n))?;
            (0..n).find(|&i| !flat(i))
        };
        let at = |i: usize| base + (i % n) as u32;
        match start {
            Some(s) => out
                .triangles
                .extend((1..n - 1).map(|k| [at(s), at(s + k), at(s + k + 1)])),
            None => {
                let centre = base + n as u32;
                out.triangles
                    .extend((0..n).map(|i| [centre, at(i), at(i + 1)]));
                corners.push(polygon_centre(&corners));
            }
        }
        if coloured {
            let material = source.map_or(reveal_material, |t| mesh.face_materials[t]);
            out.face_materials.resize(out.triangles.len(), material);
        }
        if textured {
            out.uvs.extend(corners.iter().map(|&p| match source {
                Some(t) => texture_at(mesh, *t, p),
                None => [0.0; 2],
            }));
        }
        out.vertices.append(&mut corners);
    }
    Some(out)
}

/// The points strictly between points `a` and `b` on the edge from one to the
/// other, in order, or `None` where the steps run out.
fn between(
    a: usize,
    b: usize,
    points: &[[f64; 3]],
    along: &[Vec<usize>; 3],
    steps: &Steps,
) -> Option<Vec<[f64; 3]>> {
    let (from, to) = (points[a], points[b]);
    let edge = sub(to, from);
    let length = dot(edge, edge).sqrt();
    let Some(direction) = unit(edge) else {
        return Some(Vec::new());
    };
    let candidates = (0..3)
        .map(|k| {
            let (lo, hi) = (from[k].min(to[k]), from[k].max(to[k]));
            let start = along[k].partition_point(|&p| points[p][k] < lo - ON_PLANE_FEET);
            let end = along[k].partition_point(|&p| points[p][k] <= hi + ON_PLANE_FEET);
            &along[k][start..end.max(start)]
        })
        .min_by_key(|range| range.len())?;
    steps.take(candidates.len())?;
    let mut found: Vec<(f64, [f64; 3])> = candidates
        .iter()
        .filter(|&&p| p != a && p != b)
        .filter_map(|&p| {
            let from_a = sub(points[p], from);
            let t = dot(from_a, direction);
            let off = sub(from_a, scale(direction, t));
            (t > 0.0 && t < length && dot(off, off).sqrt() <= ON_PLANE_FEET)
                .then_some((t, points[p]))
        })
        .collect();
    found.sort_by(|p, q| p.0.total_cmp(&q.0));
    Some(found.into_iter().map(|(_, p)| p).collect())
}

/// The texture coordinates at `p`, on triangle `t` of `mesh`.
fn texture_at(mesh: &Mesh, t: usize, p: [f64; 3]) -> [f64; 2] {
    let [ia, ib, ic] = mesh.triangles[t].map(|v| v as usize);
    let (a, b, c) = (mesh.vertices[ia], mesh.vertices[ib], mesh.vertices[ic]);
    let normal = cross(sub(b, a), sub(c, a));
    let whole = dot(normal, normal);
    if whole <= 0.0 {
        return mesh.uvs[ia];
    }
    let share = |q: [f64; 3], r: [f64; 3]| dot(normal, cross(sub(q, p), sub(r, p))) / whole;
    let (wa, wb, wc) = (share(b, c), share(c, a), share(a, b));
    std::array::from_fn(|k| wa * mesh.uvs[ia][k] + wb * mesh.uvs[ib][k] + wc * mesh.uvs[ic][k])
}

/// What cutting its openings out of a body gave.
#[derive(Debug)]
pub(crate) enum Cut {
    /// The body, cut.
    Body(Mesh),
    /// No opening takes anything from the body.
    Untouched,
    /// The body has more openings than are compared ([`MAX_BODY_OPENINGS`]), or
    /// cutting them takes more than its steps ([`MAX_BODY_STEPS`]).
    Stopped,
}

/// Cut `openings` out of `mesh`.
pub(crate) fn subtract(mesh: &Mesh, openings: &Openings, steps: &Steps) -> Cut {
    let Openings::Kept { prisms, .. } = openings else {
        return Cut::Stopped;
    };
    match cut(mesh, prisms, steps) {
        Some(Some(mesh)) => Cut::Body(mesh),
        Some(None) => Cut::Untouched,
        None => Cut::Stopped,
    }
}

/// [`subtract`]: `None` where the steps run out, `Some(None)` where nothing is
/// taken.
fn cut(mesh: &Mesh, openings: &[OpeningPrism], steps: &Steps) -> Option<Option<Mesh>> {
    let (mesh_min, mesh_max) = bounds(&mesh.vertices);
    let reaching: Vec<&OpeningPrism> = openings
        .iter()
        .filter(|o| {
            o.cells
                .iter()
                .any(|cell| overlaps(cell, (mesh_min, mesh_max)))
        })
        .collect();
    if reaching.is_empty() {
        return Some(None);
    }
    let cells: usize = reaching.iter().map(|o| o.cells.len()).sum();
    let mut kept: Vec<Piece> = Vec::new();
    let mut removed = 0.0;
    for (source, &[a, b, c]) in mesh.triangles.iter().enumerate() {
        let (Some(&a), Some(&b), Some(&c)) = (
            mesh.vertices.get(a as usize),
            mesh.vertices.get(b as usize),
            mesh.vertices.get(c as usize),
        ) else {
            continue;
        };
        let triangle = vec![a, b, c];
        steps.take(cells)?;
        let reached = reaching
            .iter()
            .flat_map(|o| &o.cells)
            .any(|cell| overlaps(cell, bounds(&triangle)));
        if !reached {
            kept.push((triangle, Some(source)));
            continue;
        }
        let before = area(&triangle);
        let pieces = outside_cells(triangle, reaching.iter().flat_map(|o| &o.cells), steps)?;
        let after: f64 = pieces.iter().map(|p| area(p)).sum();
        removed += before - after;
        kept.extend(pieces.into_iter().map(|piece| (piece, Some(source))));
    }
    // An opening that removes nothing (a hole the body's own profile
    // already has) leaves the body as it was drawn.
    // One buried in the body reaches none of its triangles, yet takes a
    // cavity out of it.
    if removed <= REMOVED_SQUARE_FEET && !buried(mesh, &reaching, steps)? {
        return Some(None);
    }
    // The openings' faces inside the body, facing into the void, less what
    // lies inside another opening. A face two openings share, their voids on
    // one side of it, is the first one's.
    let planes = mesh_planes(mesh, steps)?;
    for (i, opening) in reaching.iter().enumerate() {
        for mut face in opening.faces() {
            let outward = newell(&face);
            steps.take(cells.saturating_mul(face.len()))?;
            let others = reaching
                .iter()
                .enumerate()
                .filter(|&(j, _)| j != i)
                .flat_map(|(j, o)| o.cells.iter().map(move |cell| (j, cell)))
                .filter(|&(j, cell)| j < i || !cell.has_face(&face, outward))
                .map(|(_, cell)| cell)
                .collect::<Vec<_>>();
            face.reverse();
            for part in outside_cells(face, others.into_iter(), steps)? {
                let reveals = inside_mesh(part, mesh, &planes, steps)?;
                kept.extend(reveals.into_iter().map(|piece| (piece, None)));
            }
        }
    }
    let out = joined(mesh, &kept, steps)?;
    // An opening the body's own profile already holds takes the sides of
    // that hole away and puts its own back in their place: the same body.
    // The volumes are taken about a point of the body, so that their rounding
    // does not grow with its distance from the origin, and compared to within
    // a volume: that area times the body's size.
    let about = mesh.vertices.first().copied().unwrap_or_default();
    let unchanged = (signed_volume(&out, about) - signed_volume(mesh, about)).abs()
        <= REMOVED_SQUARE_FEET * surface(mesh).max(1.0).sqrt()
        && (surface(&out) - surface(mesh)).abs() <= REMOVED_SQUARE_FEET * surface(mesh).max(1.0);
    Some((!unchanged).then_some(out))
}

/// Whether the body has material at the middle of any piece of `openings`; a
/// hole the body already has holds none. `None` where the steps run out.
fn buried(mesh: &Mesh, openings: &[&OpeningPrism], steps: &Steps) -> Option<bool> {
    for opening in openings {
        for t in &opening.triangles {
            steps.take(mesh.triangles.len())?;
            let base = t.map(|i| opening.outline[i]);
            let centre = add(polygon_centre(&base), scale(opening.sweep, 0.5));
            if winding_number(mesh, centre) > 0.5 {
                return Some(true);
            }
        }
    }
    Some(false)
}

fn triangles_of(mesh: &Mesh) -> impl Iterator<Item = [[f64; 3]; 3]> + '_ {
    mesh.triangles.iter().filter_map(|&[a, b, c]| {
        Some([
            *mesh.vertices.get(a as usize)?,
            *mesh.vertices.get(b as usize)?,
            *mesh.vertices.get(c as usize)?,
        ])
    })
}

fn signed_volume(mesh: &Mesh, about: [f64; 3]) -> f64 {
    triangles_of(mesh)
        .map(|t| t.map(|p| sub(p, about)))
        .map(|[a, b, c]| dot(a, cross(b, c)) / 6.0)
        .sum()
}

fn surface(mesh: &Mesh) -> f64 {
    triangles_of(mesh).map(|t| area(&t)).sum()
}

/// The openings of one body.
#[derive(Debug)]
pub(crate) enum Openings {
    Kept {
        prisms: Vec<OpeningPrism>,
        /// What preparing them leaves of the host's [`MAX_BODY_STEPS`].
        left: u64,
    },
    /// More than [`MAX_BODY_OPENINGS`], an outline with more points than are
    /// triangulated ([`MAX_TRIANGULATED_POINTS`]), or preparing them takes
    /// more than the steps there are.
    Stopped,
}

/// An opening's outline, plane and holes, before it is triangulated.
struct Sketch {
    outline: Vec<Point2>,
    holes: Vec<Vec<Point2>>,
    frame: OutlineFrame,
    sweep: [f64; 3],
}

impl Sketch {
    /// Whether the outline encloses an area and is swept out of its plane.
    fn has_volume(&self) -> bool {
        let n = self.outline.len();
        let area: f64 = (0..n)
            .map(|i| {
                let (a, b) = (self.outline[i], self.outline[(i + 1) % n]);
                a.0 * b.1 - b.0 * a.1
            })
            .sum::<f64>()
            / 2.0;
        let depth = dot(cross(self.frame.u, self.frame.v), self.sweep);
        self.sweep.iter().all(|v| v.is_finite())
            && area.abs() > SLIVER_SQUARE_FEET
            && depth.abs() > ON_PLANE_FEET
    }
}

/// The element the opening `entity` voids.
fn voided(entity: &IfcEntity) -> Option<usize> {
    match entity {
        IfcEntity::BuildingElement {
            host_element_index: Some(host),
            extrusion: Some(_),
            ..
        }
        | IfcEntity::VoidOpening { host, .. }
        | IfcEntity::HostedCutOpening { host, .. }
        | IfcEntity::WallProfileOpening { host, .. }
        | IfcEntity::WallCutOpening { host, .. } => Some(*host),
        _ => None,
    }
}

/// The opening `model.entities[index]` makes, in its host's frame or, where
/// the flag is set, its own.
fn sketch(model: &IfcModel, index: usize) -> Option<(Sketch, bool)> {
    match &model.entities[index] {
        IfcEntity::BuildingElement {
            ifc_type,
            extrusion: Some(extrusion),
            ..
        } => {
            let cut = model.opening_cuts.get(&index);
            let sketch = if ifc_type == "IFCOPENINGELEMENT" {
                standing_opening(extrusion, cut)
            } else {
                Some(filled_opening(extrusion, cut))
            };
            sketch.map(|sketch| (sketch, true))
        }
        IfcEntity::VoidOpening {
            outline_feet,
            depth_feet,
            ..
        }
        | IfcEntity::HostedCutOpening {
            outline_feet,
            depth_feet,
            ..
        } => Some((
            Sketch {
                outline: outline_feet.clone(),
                holes: Vec::new(),
                frame: plan_frame(0.0),
                sweep: [0.0, 0.0, *depth_feet],
            },
            false,
        )),
        IfcEntity::WallProfileOpening {
            outline_feet,
            axis_turn_radians,
            plane_offset_feet,
            thickness_feet,
            ..
        }
        | IfcEntity::WallCutOpening {
            outline_feet,
            axis_turn_radians,
            plane_offset_feet,
            thickness_feet,
            ..
        } => wall_plane_opening(
            outline_feet,
            *axis_turn_radians,
            *plane_offset_feet,
            *thickness_feet,
        )
        .map(|sketch| (sketch, false)),
        _ => None,
    }
}

/// The openings that void each building element, by the element's index in
/// `model.entities`, in that element's own frame: every opening the STEP
/// writer writes, where it writes it. A host whose openings coincide keeps
/// one of each. One whose drawn body has them cut already ([`drawn_as_saved`])
/// is left out. With them, the steps the model has left to cut them.
pub(crate) fn openings_by_host(model: &IfcModel) -> (BTreeMap<usize, Openings>, Steps) {
    let mut by_host: BTreeMap<usize, Openings> = BTreeMap::new();
    let hosts: BTreeSet<usize> = model
        .entities
        .iter()
        .filter_map(voided)
        .filter(|&host| !drawn_as_saved(model, host))
        .collect();
    let steps = Steps::new(hosts.len());
    let placement_of = |index: usize| match model.entities.get(index) {
        Some(IfcEntity::BuildingElement {
            location_feet,
            rotation_radians,
            ..
        }) => Some(Placement::new(*location_feet, *rotation_radians)),
        _ => None,
    };
    for (index, entity) in model.entities.iter().enumerate() {
        let Some(host) = voided(entity).filter(|host| hosts.contains(host)) else {
            continue;
        };
        let openings = by_host.entry(host).or_insert_with(|| Openings::Kept {
            prisms: Vec::new(),
            left: MAX_BODY_STEPS,
        });
        let Openings::Kept { prisms, left } = openings else {
            continue;
        };
        let Some((sketch, own_frame)) = sketch(model, index) else {
            continue;
        };
        steps.start_body(*left);
        // Triangulating sets each point of the outline against the others.
        let points = sketch.outline.len() + sketch.holes.iter().map(Vec::len).sum::<usize>();
        let mut add = || {
            steps.take(points.saturating_mul(points.min(MAX_TRIANGULATED_POINTS)))?;
            let prism = OpeningPrism::new(&sketch);
            let prism = if own_frame {
                // From the element's frame to the host's.
                match (prism, placement_of(index), placement_of(host)) {
                    (Some(prism), Some(own), Some(host)) => {
                        prism.mapped(|p| to_local(&host, own.apply(p)))
                    }
                    _ => None,
                }
            } else {
                prism
            };
            let Some(prism) = prism else {
                // An outline past the triangulation cap is refused, not
                // empty: the host is drawn whole and counted. A hole is
                // bridged to the outline by two more points. One with no
                // volume takes nothing, however long.
                return Some(
                    points + 2 * sketch.holes.len() <= MAX_TRIANGULATED_POINTS
                        || !sketch.has_volume(),
                );
            };
            for known in prisms.iter() {
                if known.same_as(&prism, &steps)? {
                    return Some(true);
                }
            }
            if prisms.len() == MAX_BODY_OPENINGS {
                return Some(false);
            }
            prisms.push(prism);
            Some(true)
        };
        if add() == Some(true) {
            *left = steps.body.get();
        } else {
            *openings = Openings::Stopped;
        }
    }
    (by_host, steps)
}

/// Whether the element at `index` is drawn from Revit's saved graphics, which
/// hold its openings cut: by a display body, or as its own body. Cutting it
/// again would take a second opening out wherever the one written differs from
/// the one Revit drew.
fn drawn_as_saved(model: &IfcModel, index: usize) -> bool {
    model.display_bodies.contains_key(&index)
        || matches!(
            model.entities.get(index),
            Some(IfcEntity::BuildingElement { property_set: Some(set), .. })
                if super::saved_meshes::body_is_saved_mesh(set)
        )
}

/// A point in model feet in `placement`'s frame.
fn to_local(placement: &Placement, p: [f64; 3]) -> [f64; 3] {
    let d = sub(p, placement.origin);
    [
        placement.cos * d[0] + placement.sin * d[1],
        -placement.sin * d[0] + placement.cos * d[1],
        d[2],
    ]
}

/// The heights an opening of `cut` takes, else `0..height`.
fn z_span(cut: Option<&OpeningCut>, height: f64) -> (f64, f64) {
    match cut.and_then(|cut| cut.z_range_feet) {
        Some([z, h]) => (z, h),
        None => (0.0, height),
    }
}

fn rectangle_at(cx: f64, cy: f64, x: f64, y: f64) -> Vec<Point2> {
    let (hx, hy) = (x / 2.0, y / 2.0);
    vec![
        (cx - hx, cy - hy),
        (cx + hx, cy - hy),
        (cx + hx, cy + hy),
        (cx - hx, cy + hy),
    ]
}

fn plan_frame(z: f64) -> OutlineFrame {
    OutlineFrame {
        origin: [0.0, 0.0, z],
        u: [1.0, 0.0, 0.0],
        v: [0.0, 1.0, 0.0],
    }
}

/// The opening a door or window fills, in its own frame: its cut where one
/// is known, else its body's rectangle, up its body's height.
fn filled_opening(extrusion: &Extrusion, cut: Option<&OpeningCut>) -> Sketch {
    let x = cut.map_or(extrusion.width_feet, |c| c.x_dim_feet);
    let y = cut.map_or(extrusion.depth_feet, |c| c.y_dim_feet);
    let [cx, cy] = cut.map_or([0.0, 0.0], |c| c.centre_feet);
    let (z, height) = z_span(cut, extrusion.height_feet);
    Sketch {
        outline: rectangle_at(cx, cy, x, y),
        holes: Vec::new(),
        frame: plan_frame(z),
        sweep: [0.0, 0.0, height],
    }
}

/// An opening element of its own, in its own frame: its cut's
/// rectangle where one is known, else its body's profile, holes and all.
fn standing_opening(extrusion: &Extrusion, cut: Option<&OpeningCut>) -> Option<Sketch> {
    let (z, height) = z_span(cut, extrusion.height_feet);
    let (outline, holes) = match cut {
        Some(cut) => (
            rectangle_at(
                cut.centre_feet[0],
                cut.centre_feet[1],
                cut.x_dim_feet,
                cut.y_dim_feet,
            ),
            Vec::new(),
        ),
        None => match &extrusion.profile_override {
            None => (
                rectangle_at(0.0, 0.0, extrusion.width_feet, extrusion.depth_feet),
                Vec::new(),
            ),
            Some(ProfileDef::ArbitraryClosed { points }) => (points.clone(), Vec::new()),
            Some(profile) => super::body_geometry::profile_rings(profile)?,
        },
    };
    Some(Sketch {
        outline,
        holes,
        frame: plan_frame(z),
        sweep: [0.0, 0.0, height],
    })
}

/// An opening drawn in a wall's vertical plane (a profile's or a cut's): the
/// outline runs along the axis turned `turn` from the wall's X and up, and is
/// swept `thickness` through the wall from the plane's far face, the plane
/// lying `offset` to the axis's left.
fn wall_plane_opening(
    outline: &[Point2],
    turn: f64,
    offset: f64,
    thickness: f64,
) -> Option<Sketch> {
    if outline.len() < 3 {
        return None;
    }
    let (sin, cos) = turn.sin_cos();
    let start = offset + thickness / 2.0;
    let frame = OutlineFrame {
        origin: [-sin * start, cos * start, 0.0],
        u: [cos, sin, 0.0],
        v: [0.0, 0.0, 1.0],
    };
    Some(Sketch {
        outline: outline.to_vec(),
        holes: Vec::new(),
        frame,
        sweep: [sin * thickness, -cos * thickness, 0.0],
    })
}
