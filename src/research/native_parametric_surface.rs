//! Typed evaluators for the non-planar surfaces observed in saved graphs.

use crate::graph_value::Fv;
use crate::native_parameters::ObjectGraph;
use crate::vector_math::{cross, dot, sub};
use anyhow::{Context, Result, bail, ensure};

pub type Point = [f64; 3];
fn p(v: &Fv, n: &str) -> Result<Point> {
    let a = v
        .as_array()
        .with_context(|| format!("{n} must be an array"))?;
    ensure!(a.len() == 3, "{n} must have three coordinates");
    let r = [
        a[0].as_f64().context("coordinate")?,
        a[1].as_f64().context("coordinate")?,
        a[2].as_f64().context("coordinate")?,
    ];
    ensure!(
        r.iter().all(|x| x.is_finite()),
        "{n} has nonfinite coordinate"
    );
    Ok(r)
}
fn add(a: Point, b: Point) -> Point {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn mul(a: Point, s: f64) -> Point {
    [a[0] * s, a[1] * s, a[2] * s]
}
fn len(a: Point) -> f64 {
    dot(a, a).sqrt()
}
fn range(v: &Fv, n: &str) -> Result<[f64; 2]> {
    let a = v
        .as_array()
        .with_context(|| format!("{n} must be an array"))?;
    ensure!(a.len() == 2, "{n} must have two values");
    let r = [
        a[0].as_f64().context("range")?,
        a[1].as_f64().context("range")?,
    ];
    ensure!(
        r.iter().all(|x| x.is_finite()) && r[1] > r[0],
        "invalid {n}"
    );
    Ok(r)
}
fn corner(v: &Fv) -> Result<[f64; 2]> {
    let a = v.as_array().context("envelope corner")?;
    ensure!(a.len() == 2, "envelope corner must have two coordinates");
    let r = [
        a[0].as_f64().context("envelope coordinate")?,
        a[1].as_f64().context("envelope coordinate")?,
    ];
    ensure!(
        r.iter().all(|x| x.is_finite()),
        "nonfinite envelope coordinate"
    );
    Ok(r)
}

fn target(g: &ObjectGraph, source: usize, v: &Fv) -> Result<usize> {
    crate::native_saved_mesh::pointer(g, source, v)?.context("missing surface pointer target")
}

fn basis(f: &Fv) -> Result<(Point, Point, Point)> {
    let x = p(&f["m_xVec"], "surface x basis")?;
    let y = p(&f["m_yVec"], "surface y basis")?;
    let z = p(&f["m_zVec"], "surface z basis")?;
    ensure!(
        (len(x) - 1.).abs() <= 1e-6 && (len(y) - 1.).abs() <= 1e-6 && (len(z) - 1.).abs() <= 1e-6,
        "surface basis is not unit"
    );
    ensure!(
        dot(x, y).abs() <= 1e-6 && dot(x, z).abs() <= 1e-6 && dot(y, z).abs() <= 1e-6,
        "surface basis is not orthogonal"
    );
    Ok((x, y, z))
}

pub fn surface_of_revolution_point(g: &ObjectGraph, si: usize, u: f64, v: f64) -> Result<Point> {
    let surface = ParametricSurface::read(g, si)?;
    ensure!(
        matches!(surface, ParametricSurface::SurfRev { .. }),
        "not SurfRev"
    );
    surface.evaluate(u, v)
}

pub fn ruled_surface_point(g: &ObjectGraph, si: usize, u: f64, v: f64) -> Result<Point> {
    let surface = ParametricSurface::read(g, si)?;
    ensure!(
        matches!(surface, ParametricSurface::RuledSurf { .. }),
        "not RuledSurf"
    );
    surface.evaluate(u, v)
}

#[derive(Debug, Clone)]
pub enum Curve {
    /// a null ruled-profile pointer's separately saved point.
    Point(Point),
    Line {
        origin: Point,
        direction: Point,
        range: [f64; 2],
    },
    Arc {
        center: Point,
        x: Point,
        y: Point,
        radius: f64,
        range: [f64; 2],
    },
    /// `GHermiteSpline`: cubic Hermite segments through `(parameter, point,
    /// tangent)` nodes (`SplineNode` `m_iParametr`, `m_iPoint`, `m_iTangent`),
    /// the tangent taken per unit parameter (rac_basic's wind
    /// turbine blades are revolutions of one).
    Hermite {
        nodes: Vec<(f64, Point, Point)>,
        range: [f64; 2],
    },
    /// `center + x_len cos t x + y_len sin t y`: Revit's `GEllipse`, seen as
    /// the meridian of a revolved dome (a pendant light's shade).
    Ellipse {
        center: Point,
        x: Point,
        y: Point,
        x_len: f64,
        y_len: f64,
        range: [f64; 2],
    },
}

impl Curve {
    pub fn line(origin: Point, direction: Point, range: [f64; 2]) -> Self {
        Self::Line {
            origin,
            direction,
            range,
        }
    }
    pub fn read(g: &ObjectGraph, i: usize) -> Result<Self> {
        let o = g.objects.get(i).context("profile object")?;
        match o.class_name.as_str() {
            "GLine" => {
                let direction = p(&o.fields["m_dirVec"], "line direction")?;
                ensure!(len(direction) > 1e-12, "singular line direction");
                Ok(Self::Line {
                    origin: p(&o.fields["m_origin"], "line origin")?,
                    direction,
                    range: range(&o.fields["m_endParams"], "line range")?,
                })
            }
            "GArc" => {
                let x = p(&o.fields["m_xVec"], "arc x basis")?;
                let y = p(&o.fields["m_yVec"], "arc y basis")?;
                let radius = o.fields["m_radius"].as_f64().context("arc radius")?;
                ensure!(
                    radius.is_finite()
                        && radius > 0.
                        && (len(x) - 1.).abs() <= 1e-6
                        && (len(y) - 1.).abs() <= 1e-6
                        && dot(x, y).abs() <= 1e-6,
                    "invalid arc basis"
                );
                Ok(Self::Arc {
                    center: p(&o.fields["m_center"], "arc center")?,
                    x,
                    y,
                    radius,
                    range: range(&o.fields["m_endParams"], "arc range")?,
                })
            }
            "GHermiteSpline" => {
                let nodes = o.fields["m_NodeArray"]
                    .as_array()
                    .context("spline nodes")?
                    .iter()
                    .map(|n| -> Result<(f64, Point, Point)> {
                        Ok((
                            n["m_iParametr"].as_f64().context("spline node parameter")?,
                            p(&n["m_iPoint"], "spline node point")?,
                            p(&n["m_iTangent"], "spline node tangent")?,
                        ))
                    })
                    .collect::<Result<Vec<_>>>()?;
                ensure!(
                    nodes.len() >= 2 && nodes.windows(2).all(|w| w[1].0 > w[0].0),
                    "spline nodes not increasing"
                );
                ensure!(
                    o.fields["m_Periodic"].as_bool() != Some(true),
                    "periodic spline profile"
                );
                let range = [nodes[0].0, nodes[nodes.len() - 1].0];
                Ok(Self::Hermite { nodes, range })
            }
            "GEllipse" => {
                let x = p(&o.fields["m_xVec"], "ellipse x basis")?;
                let y = p(&o.fields["m_yVec"], "ellipse y basis")?;
                let x_len = o.fields["m_xLen"].as_f64().context("ellipse x length")?;
                let y_len = o.fields["m_yLen"].as_f64().context("ellipse y length")?;
                ensure!(
                    x_len.is_finite()
                        && y_len.is_finite()
                        && x_len > 0.
                        && y_len > 0.
                        && (len(x) - 1.).abs() <= 1e-6
                        && (len(y) - 1.).abs() <= 1e-6
                        && dot(x, y).abs() <= 1e-6,
                    "invalid ellipse basis"
                );
                Ok(Self::Ellipse {
                    center: p(&o.fields["m_center"], "ellipse center")?,
                    x,
                    y,
                    x_len,
                    y_len,
                    range: range(&o.fields["m_endParams"], "ellipse range")?,
                })
            }
            name => bail!("unsupported parametric profile curve {name}"),
        }
    }
    /// The point at `t`.
    pub fn eval(&self, t: f64) -> Point {
        match self {
            Self::Point(point) => *point,
            Self::Line {
                origin, direction, ..
            } => add(*origin, mul(*direction, t)),
            Self::Arc {
                center,
                x,
                y,
                radius,
                ..
            } => add(
                *center,
                mul(add(mul(*x, t.cos()), mul(*y, t.sin())), *radius),
            ),
            Self::Hermite { nodes, .. } => {
                let (h, s, a, b) = hermite_segment(nodes, t);
                let (s2, s3) = (s * s, s * s * s);
                add(
                    add(
                        mul(a.1, 2. * s3 - 3. * s2 + 1.),
                        mul(a.2, h * (s3 - 2. * s2 + s)),
                    ),
                    add(mul(b.1, -2. * s3 + 3. * s2), mul(b.2, h * (s3 - s2))),
                )
            }
            Self::Ellipse {
                center,
                x,
                y,
                x_len,
                y_len,
                ..
            } => add(
                *center,
                add(mul(*x, x_len * t.cos()), mul(*y, y_len * t.sin())),
            ),
        }
    }
    /// The parameter range.
    pub fn range(&self) -> [f64; 2] {
        match self {
            Self::Point(_) => [0., 1.],
            Self::Line { range, .. }
            | Self::Arc { range, .. }
            | Self::Ellipse { range, .. }
            | Self::Hermite { range, .. } => *range,
        }
    }
    pub(crate) fn derivative(&self, t: f64) -> Point {
        match self {
            Self::Point(_) => [0.; 3],
            Self::Line { direction, .. } => *direction,
            Self::Arc { x, y, radius, .. } => {
                mul(add(mul(*x, -t.sin()), mul(*y, t.cos())), *radius)
            }
            Self::Hermite { nodes, .. } => {
                let (h, s, a, b) = hermite_segment(nodes, t);
                let s2 = s * s;
                // d/dt = (1/h) d/ds.
                add(
                    add(
                        mul(a.1, (6. * s2 - 6. * s) / h),
                        mul(a.2, 3. * s2 - 4. * s + 1.),
                    ),
                    add(
                        mul(b.1, (-6. * s2 + 6. * s) / h),
                        mul(b.2, 3. * s2 - 2. * s),
                    ),
                )
            }
            Self::Ellipse {
                x, y, x_len, y_len, ..
            } => add(mul(*x, -x_len * t.sin()), mul(*y, y_len * t.cos())),
        }
    }
    /// How many equal parameter steps between `lo` and `hi` aim to hold a
    /// spline's chord error to `chord` feet (one for any other curve), at most
    /// [`SPLINE_STEP_CAP`]: a spline too curved for the cap is cut into the cap
    /// and holds the error only as far as that many steps do. The bound is the
    /// greatest second derivative over every segment the range crosses (it is
    /// linear within a segment, so greatest at a segment's ends), so a node
    /// that bends the curve between two samples is not missed.
    pub fn spline_steps(&self, lo: f64, hi: f64, chord: f64) -> usize {
        let Self::Hermite { nodes, .. } = self else {
            return 1;
        };
        let mut second = 0.0_f64;
        for w in nodes.windows(2) {
            let (a, b) = (w[0], w[1]);
            let (from, to) = (lo.max(a.0), hi.min(b.0));
            if to < from {
                continue;
            }
            let h = b.0 - a.0;
            for t in [from, to] {
                let s = (t - a.0) / h;
                let p2: Point = std::array::from_fn(|k| {
                    ((12. * s - 6.) * a.1[k]
                        + (6. * s - 4.) * h * a.2[k]
                        + (-12. * s + 6.) * b.1[k]
                        + (6. * s - 2.) * h * b.2[k])
                        / (h * h)
                });
                second = second.max(len(p2));
            }
        }
        if !second.is_finite() {
            return SPLINE_STEP_CAP;
        }
        let steps = ((hi - lo).abs() * (second / (8. * chord)).sqrt()).ceil();
        (steps as usize).clamp(1, SPLINE_STEP_CAP)
    }
    /// The greatest length of the derivative at 65 equal steps from `lo` to
    /// `hi`.
    pub fn speed(&self, lo: f64, hi: f64) -> f64 {
        (0..=64)
            .map(|i| len(self.derivative(lo + (hi - lo) * f64::from(i) / 64.)))
            .fold(0., f64::max)
    }
}

/// The most equal steps a spline profile is cut into to hold a chord error.
const SPLINE_STEP_CAP: usize = 128;

type HermiteNode = (f64, Point, Point);

/// The Hermite segment holding `t`: its length, the local parameter and its
/// two nodes.
fn hermite_segment(nodes: &[HermiteNode], t: f64) -> (f64, f64, HermiteNode, HermiteNode) {
    let i = nodes
        .windows(2)
        .position(|w| t <= w[1].0)
        .unwrap_or(nodes.len() - 2);
    let (a, b) = (nodes[i], nodes[i + 1]);
    let h = b.0 - a.0;
    (h, ((t - a.0) / h).clamp(0., 1.), a, b)
}

#[derive(Debug, Clone)]
pub enum ParametricSurface {
    SurfRev {
        center: Point,
        x: Point,
        y: Point,
        z: Point,
        envelope: [[f64; 2]; 2],
        orient: bool,
        profile: Curve,
    },
    RuledSurf {
        envelope: [[f64; 2]; 2],
        orient: bool,
        profile1: Curve,
        profile2: Curve,
    },
    /// A cone `apex + v (cos α z + sin α (cos u x + sin u y))`: `v` is the
    /// distance from the apex along the generator, and the radius at `v` is
    /// `v sin α`.
    ConeSurf {
        apex: Point,
        x: Point,
        y: Point,
        z: Point,
        half_angle: f64,
        envelope: [[f64; 2]; 2],
        orient: bool,
    },
    /// Revit's `HermiteSurf`: a grid of bicubic Hermite cells over the
    /// increasing `u` and `v` parameters, node `(i, j)` (`SplineSrfNode`) at
    /// `j * u.len() + i`. Each node holds the point there, its tangents along
    /// `u` and `v` and its mixed derivative, all per unit parameter.
    HermiteSurf {
        u: Vec<f64>,
        v: Vec<f64>,
        nodes: Vec<SurfaceNode>,
        envelope: [[f64; 2]; 2],
        orient: bool,
    },
}

/// One node of a [`ParametricSurface::HermiteSurf`]: the point, the tangents
/// along `u` and along `v`, and the mixed derivative.
#[derive(Debug, Clone, Copy)]
pub struct SurfaceNode {
    pub point: Point,
    pub du: Point,
    pub dv: Point,
    pub twist: Point,
}

/// The cubic Hermite basis at `s` in a cell `h` long, for the first and
/// second end: the weights of the end's value and of its tangent, then their
/// first and second derivatives with respect to the parameter.
fn hermite_basis(s: f64, h: f64) -> [[[f64; 2]; 2]; 3] {
    let (s2, s3) = (s * s, s * s * s);
    [
        [
            [2. * s3 - 3. * s2 + 1., h * (s3 - 2. * s2 + s)],
            [-2. * s3 + 3. * s2, h * (s3 - s2)],
        ],
        [
            [(6. * s2 - 6. * s) / h, 3. * s2 - 4. * s + 1.],
            [(-6. * s2 + 6. * s) / h, 3. * s2 - 2. * s],
        ],
        [
            [(12. * s - 6.) / (h * h), (6. * s - 4.) / h],
            [(-12. * s + 6.) / (h * h), (6. * s - 2.) / h],
        ],
    ]
}

/// The cell of the increasing `knots` holding `t`: its first index, its length
/// and the local parameter. Before the first knot or past the last, the end
/// cell continues (its local parameter below 0 or above 1): a surface's
/// envelope may reach past its node lines.
fn cell(knots: &[f64], t: f64) -> (usize, f64, f64) {
    let i = knots
        .windows(2)
        .position(|w| t <= w[1])
        .unwrap_or(knots.len() - 2);
    let h = knots[i + 1] - knots[i];
    (i, h, (t - knots[i]) / h)
}

/// A Hermite surface's derivative of order `order` along `(u, v)` at the point `at`:
/// `(0, 0)` is the point.
fn hermite_surface_at(
    knots: (&[f64], &[f64]),
    nodes: &[SurfaceNode],
    at: (f64, f64),
    order: (usize, usize),
) -> Point {
    let cells = (cell(knots.0, at.0).0, cell(knots.1, at.1).0);
    hermite_patch_at(knots, nodes, cells, at, order)
}

/// As [`hermite_surface_at`], on the patch of the cells `(iu, iv)` whatever cell `at` lies
/// in: at a node line, either neighbour's own cubic.
fn hermite_patch_at(
    knots: (&[f64], &[f64]),
    nodes: &[SurfaceNode],
    (iu, iv): (usize, usize),
    at: (f64, f64),
    order: (usize, usize),
) -> Point {
    let (hu, hv) = (knots.0[iu + 1] - knots.0[iu], knots.1[iv + 1] - knots.1[iv]);
    let (s, t) = ((at.0 - knots.0[iu]) / hu, (at.1 - knots.1[iv]) / hv);
    let (bu, bv) = (hermite_basis(s, hu)[order.0], hermite_basis(t, hv)[order.1]);
    let mut out = [0.; 3];
    for (a, wu) in bu.iter().enumerate() {
        for (b, wv) in bv.iter().enumerate() {
            let n = nodes[(iv + b) * knots.0.len() + iu + a];
            for (k, o) in out.iter_mut().enumerate() {
                *o += wu[0] * wv[0] * n.point[k]
                    + wu[1] * wv[0] * n.du[k]
                    + wu[0] * wv[1] * n.dv[k]
                    + wu[1] * wv[1] * n.twist[k];
            }
        }
    }
    out
}

/// A strictly increasing list of at least two parameters.
fn knots(v: &Fv, n: &str) -> Result<Vec<f64>> {
    let k = v
        .as_array()
        .with_context(|| format!("{n} must be an array"))?
        .iter()
        .map(|x| x.as_f64().filter(|x| x.is_finite()).context("parameter"))
        .collect::<Result<Vec<_>>>()?;
    ensure!(
        k.len() >= 2 && k.windows(2).all(|w| w[1] > w[0]),
        "{n} not increasing"
    );
    Ok(k)
}

/// A node tangent, saved as a point or as a one-point array.
fn tangent(v: &Fv, n: &str) -> Result<Point> {
    match v.as_array() {
        Some(a) if a.len() == 1 => p(&a[0], n),
        _ => p(v, n),
    }
}

impl ParametricSurface {
    pub fn read(g: &ObjectGraph, si: usize) -> Result<Self> {
        let s = g.objects.get(si).context("surface index")?;
        let corners = s.fields["m_Envelope"]["m_corners"]
            .as_array()
            .context("surface envelope")?;
        ensure!(corners.len() == 2, "surface envelope corners");
        let a = corner(&corners[0])?;
        let b = corner(&corners[1])?;
        ensure!(
            b[0] > a[0] && b[1] > a[1],
            "surface envelope is not ordered"
        );
        let envelope = [a, b];
        match s.class_name.as_str() {
            "SurfRev" => {
                let profile = Curve::read(g, target(g, si, &s.fields["m_pProfileCurve"])?)?;
                let (x, y, z) = basis(&s.fields)?;
                Ok(Self::SurfRev {
                    center: p(&s.fields["m_center"], "surface center")?,
                    x,
                    y,
                    z,
                    envelope,
                    orient: s.fields["m_orientFlag"]
                        .as_bool()
                        .context("surface orientation")?,
                    profile,
                })
            }
            "RuledSurf" => {
                let profile = |name: &str, point_name: &str| -> Result<Curve> {
                    match crate::native_saved_mesh::pointer(g, si, &s.fields[name])? {
                        Some(index) => Curve::read(g, index),
                        None => Ok(Curve::Point(p(&s.fields[point_name], point_name)?)),
                    }
                };
                let profile1 = profile("m_pProfileCurve1", "m_Point1")?;
                let profile2 = profile("m_pProfileCurve2", "m_Point2")?;
                if matches!(profile1, Curve::Point(_)) || matches!(profile2, Curve::Point(_)) {
                    ensure!(
                        matches!(
                            (&profile1, &profile2),
                            (Curve::Point(_), Curve::Arc { .. })
                                | (Curve::Arc { .. }, Curve::Point(_))
                        ) && envelope == [[0., 0.], [1., 1.]],
                        "unqualified collapsed ruled profiles"
                    );
                }
                Ok(Self::RuledSurf {
                    envelope,
                    orient: s.fields["m_orientFlag"]
                        .as_bool()
                        .context("surface orientation")?,
                    profile1,
                    profile2,
                })
            }
            "ConeSurf" => {
                let (x, y, z) = basis(&s.fields)?;
                let half_angle = s.fields["m_halfAngle"]
                    .as_f64()
                    .context("cone half angle")?;
                ensure!(
                    half_angle.is_finite()
                        && half_angle > 1e-6
                        && half_angle < std::f64::consts::FRAC_PI_2 - 1e-6,
                    "invalid cone half angle"
                );
                // Only `v` above the apex is measured (0.81 to 0.93):
                // a face across the apex or on the far nappe is refused.
                ensure!(envelope[0][1] > 0., "cone face not above its apex");
                Ok(Self::ConeSurf {
                    apex: p(&s.fields["m_center"], "cone apex")?,
                    x,
                    y,
                    z,
                    half_angle,
                    envelope,
                    orient: s.fields["m_orientFlag"]
                        .as_bool()
                        .context("surface orientation")?,
                })
            }
            "HermiteSurf" => {
                let f = &s.fields;
                ensure!(
                    f["m_periodic"].as_array().is_some_and(
                        |a| a.len() == 2 && a.iter().all(|x| x.as_bool() == Some(false))
                    ),
                    "periodic or unflagged Hermite surface"
                );
                let (u, v) = (
                    knots(&f["m_uParams"], "u parameters")?,
                    knots(&f["m_vParams"], "v parameters")?,
                );
                let array = f["m_NodeArray"]
                    .as_array()
                    .context("Hermite surface nodes")?;
                ensure!(
                    array.len() == u.len() * v.len(),
                    "Hermite surface node count"
                );
                let nodes = array
                    .iter()
                    .map(|n| -> Result<SurfaceNode> {
                        let t = n["m_iTangent"].as_array().context("node tangents")?;
                        ensure!(t.len() == 2, "node tangent count");
                        Ok(SurfaceNode {
                            point: p(&n["m_iPoint"], "node point")?,
                            du: tangent(&t[0], "node u tangent")?,
                            dv: tangent(&t[1], "node v tangent")?,
                            twist: p(&n["m_iMixedDer"], "node mixed derivative")?,
                        })
                    })
                    .collect::<Result<Vec<_>>>()?;
                Ok(Self::HermiteSurf {
                    u,
                    v,
                    nodes,
                    envelope,
                    orient: f["m_orientFlag"].as_bool().context("surface orientation")?,
                })
            }
            name => bail!("unsupported parametric surface {name}"),
        }
    }
    pub fn bounds(&self) -> [[f64; 2]; 2] {
        match self {
            Self::SurfRev { envelope, .. }
            | Self::RuledSurf { envelope, .. }
            | Self::ConeSurf { envelope, .. }
            | Self::HermiteSurf { envelope, .. } => *envelope,
        }
    }
    pub fn orientation(&self) -> bool {
        match self {
            Self::SurfRev { orient, .. }
            | Self::RuledSurf { orient, .. }
            | Self::ConeSurf { orient, .. }
            | Self::HermiteSurf { orient, .. } => *orient,
        }
    }
    pub fn evaluate(&self, u: f64, v: f64) -> Result<Point> {
        let e = self.bounds();
        ensure!(
            u >= e[0][0] - 1e-9
                && u <= e[1][0] + 1e-9
                && v >= e[0][1] - 1e-9
                && v <= e[1][1] + 1e-9,
            "surface coordinates outside envelope"
        );
        Ok(match self {
            Self::SurfRev {
                center,
                x,
                y,
                z,
                profile,
                ..
            } => {
                let q = profile.eval(v);
                let local = [
                    q[0] * u.cos() - q[1] * u.sin(),
                    q[0] * u.sin() + q[1] * u.cos(),
                    q[2],
                ];
                add(
                    *center,
                    add(add(mul(*x, local[0]), mul(*y, local[1])), mul(*z, local[2])),
                )
            }
            Self::RuledSurf {
                envelope: _,
                profile1,
                profile2,
                ..
            } => {
                let t = |c: &Curve| c_range(c)[0] + u * (c_range(c)[1] - c_range(c)[0]);
                add(
                    mul(profile1.eval(t(profile1)), 1. - v),
                    mul(profile2.eval(t(profile2)), v),
                )
            }
            Self::ConeSurf {
                apex,
                x,
                y,
                z,
                half_angle,
                ..
            } => {
                let (sa, ca) = half_angle.sin_cos();
                let (su, cu) = u.sin_cos();
                let radial = add(mul(*x, cu), mul(*y, su));
                add(*apex, mul(add(mul(*z, ca), mul(radial, sa)), v))
            }
            Self::HermiteSurf {
                u: ku,
                v: kv,
                nodes,
                ..
            } => hermite_surface_at((ku, kv), nodes, (u, v), (0, 0)),
        })
    }
    pub fn normal(&self, u: f64, v: f64) -> Result<Point> {
        let e = self.bounds();
        ensure!(
            u.is_finite()
                && v.is_finite()
                && u >= e[0][0] - 1e-9
                && u <= e[1][0] + 1e-9
                && v >= e[0][1] - 1e-9
                && v <= e[1][1] + 1e-9,
            "coordinates outside envelope"
        );
        if let Self::SurfRev {
            x,
            y,
            z,
            profile,
            orient,
            ..
        } = self
        {
            let q = profile.eval(v);
            let dq = profile.derivative(v);
            let cu = u.cos();
            let su = u.sin();
            let ru = [-q[0] * su - q[1] * cu, q[0] * cu - q[1] * su, 0.];
            let rv = [dq[0] * cu - dq[1] * su, dq[0] * su + dq[1] * cu, dq[2]];
            let transform = |q: Point| add(add(mul(*x, q[0]), mul(*y, q[1])), mul(*z, q[2]));
            let tu = transform(ru);
            let tv = transform(rv);
            let mut n = cross(tu, tv);
            ensure!(
                n.iter().all(|value| value.is_finite()),
                "nonfinite surface normal"
            );
            if len(n) <= 1e-12 {
                // At a revolution pole, the U derivative collapses.  Use the
                // limiting radial/axial profile tangent instead.
                ensure!(
                    q[0].abs() <= 1e-9 && q[1].abs() <= 1e-9 && dq[1].abs() <= 1e-9,
                    "unsupported nonmeridional parametric singularity"
                );
                // Serialized meridian profiles have their radial tangent in
                // local X.  At the rotation axis the limiting normal is
                // continuous in U; projecting dq onto the current radial
                // direction would spuriously change the pole sign.
                let pole_du = transform([-su, cu, 0.]);
                let pole_dv = transform([dq[0] * cu, dq[0] * su, dq[2]]);
                n = cross(pole_du, pole_dv);
                ensure!(len(n) > 1e-12, "surface normal is singular");
            }
            return Ok(mul(n, if *orient { 1. / len(n) } else { -1. / len(n) }));
        }
        if let Self::ConeSurf {
            x,
            y,
            z,
            half_angle,
            orient,
            ..
        } = self
        {
            let (sa, ca) = half_angle.sin_cos();
            let (su, cu) = u.sin_cos();
            let tu = mul(add(mul(*x, -su), mul(*y, cu)), v * sa);
            let tv = add(mul(*z, ca), mul(add(mul(*x, cu), mul(*y, su)), sa));
            let n = cross(tu, tv);
            ensure!(
                n.iter().all(|value| value.is_finite()),
                "nonfinite surface normal"
            );
            let l = len(n);
            ensure!(l > 1e-12, "surface normal is singular");
            return Ok(mul(n, if *orient { 1. / l } else { -1. / l }));
        }
        if let Self::HermiteSurf {
            u: ku,
            v: kv,
            nodes,
            orient,
            ..
        } = self
        {
            let at = |order| hermite_surface_at((ku, kv), nodes, (u, v), order);
            let n = cross(at((1, 0)), at((0, 1)));
            ensure!(
                n.iter().all(|value| value.is_finite()),
                "nonfinite surface normal"
            );
            let l = len(n);
            ensure!(l > 1e-12, "surface normal is singular");
            return Ok(mul(n, if *orient { 1. / l } else { -1. / l }));
        }
        let Self::RuledSurf {
            profile1,
            profile2,
            orient,
            ..
        } = self
        else {
            unreachable!()
        };
        let r1 = c_range(profile1);
        let r2 = c_range(profile2);
        let t1 = r1[0] + u * (r1[1] - r1[0]);
        let t2 = r2[0] + u * (r2[1] - r2[0]);
        let p1 = profile1.eval(t1);
        let p2 = profile2.eval(t2);
        let mut du = add(
            mul(profile1.derivative(t1), (1. - v) * (r1[1] - r1[0])),
            mul(profile2.derivative(t2), v * (r2[1] - r2[0])),
        );
        // Remove the vanishing positive factor at the collapsed end. The
        // one-sided limiting normal still depends on the arc parameter u.
        if matches!(profile1, Curve::Point(_)) {
            du = mul(profile2.derivative(t2), r2[1] - r2[0]);
        } else if matches!(profile2, Curve::Point(_)) {
            du = mul(profile1.derivative(t1), r1[1] - r1[0]);
        }
        let dv = sub(p2, p1);
        let n = cross(du, dv);
        ensure!(
            n.iter().all(|value| value.is_finite()),
            "nonfinite surface normal"
        );
        let l = len(n);
        ensure!(l > 1e-12, "surface normal is singular");
        Ok(mul(n, if *orient { 1. / l } else { -1. / l }))
    }
}

impl ParametricSurface {
    /// For a Hermite surface, the equal steps along `u` and `v` between `lo` and
    /// `hi` that aim to hold a cell of two triangles within `chord` feet of the
    /// surface, each at most [`SPLINE_STEP_CAP`]; `None` for any other surface.
    /// Along each axis the bound is the greatest second derivative over the cells
    /// the range crosses (linear along that axis within a cell, so taken at the
    /// ends of each cell's own cubic, at four places across it), and the steps are cut
    /// further while the bends of a cell's diagonal from both axes and the mixed
    /// derivative together are over `chord`.
    pub fn hermite_steps(&self, lo: [f64; 2], hi: [f64; 2], chord: f64) -> Option<[usize; 2]> {
        let Self::HermiteSurf { u, v, nodes, .. } = self else {
            return None;
        };
        let (mut uu, mut vv, mut uv) = (0.0_f64, 0.0_f64, 0.0_f64);
        let inside = |k: &[f64], axis: usize| -> Vec<f64> {
            let mut at: Vec<f64> = k
                .iter()
                .copied()
                .filter(|x| *x > lo[axis] && *x < hi[axis])
                .collect();
            at.extend([lo[axis], hi[axis]]);
            at.sort_by(f64::total_cmp);
            at
        };
        let (us, vs) = (inside(u, 0), inside(v, 1));
        for w in us.windows(2) {
            for z in vs.windows(2) {
                // each piece on its own patch: at a node line the next cell's second
                // derivative starts afresh
                let cells = (cell(u, (w[0] + w[1]) / 2.).0, cell(v, (z[0] + z[1]) / 2.).0);
                for a in 0..4 {
                    let f = f64::from(a) / 3.;
                    for b in 0..2 {
                        let e = f64::from(b);
                        let su = w[0] + (w[1] - w[0]) * e;
                        let sv = z[0] + (z[1] - z[0]) * f;
                        let tu = w[0] + (w[1] - w[0]) * f;
                        let tv = z[0] + (z[1] - z[0]) * e;
                        let at =
                            |p: (f64, f64), o| len(hermite_patch_at((u, v), nodes, cells, p, o));
                        uu = uu.max(at((su, sv), (2, 0)));
                        vv = vv.max(at((tu, tv), (0, 2)));
                        uv = uv.max(at((su, sv), (1, 1))).max(at((tu, tv), (1, 1)));
                    }
                }
            }
        }
        let cap = SPLINE_STEP_CAP as f64;
        let steps = |second: f64, span: f64| {
            if second.is_finite() {
                (span * (second / (8. * chord)).sqrt())
                    .ceil()
                    .clamp(1., cap)
            } else {
                cap
            }
        };
        let (su, sv) = (hi[0] - lo[0], hi[1] - lo[1]);
        let (mut nu, mut nv) = (steps(uu, su), steps(vv, sv));
        // one budget for a cell: the two axes and the twist all bend its diagonal
        let bends = |nu: f64, nv: f64| {
            let (hu, hv) = (su / nu, sv / nv);
            [uu * hu * hu / 8., vv * hv * hv / 8., uv * hu * hv / 4.]
        };
        loop {
            let [a, b, c] = bends(nu, nv);
            let bend = a + b + c;
            if bend.is_nan() || bend <= chord || (nu >= cap && nv >= cap) {
                break;
            }
            // halve the step that bends the cell most; the twist bends along both
            if (c >= a && c >= b) || !bend.is_finite() {
                nu = (nu * 2.).min(cap);
                nv = (nv * 2.).min(cap);
            } else if (a >= b && nu < cap) || nv >= cap {
                nu = (nu * 2.).min(cap);
            } else {
                nv = (nv * 2.).min(cap);
            }
        }
        Some([nu as usize, nv as usize])
    }
}

fn c_range(c: &Curve) -> [f64; 2] {
    c.range()
}
