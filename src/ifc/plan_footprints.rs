//! The model lines in a site element's saved graphics, as an IFC `FootPrint`
//! representation: what Revit's exporter writes with `Export2DElements`
//! ("Export 2D plan view elements") on. Only Site-category elements are read.
//!
//! The curves are the element's `GLine` and `GArc` saved-graphics leaves
//! (`crate::native_graphics_traversal::plan_markings`). Each names a style,
//! whose `GStyleElem` record gives the colour. The lines are IFC geometry
//! only; no property is written for them.
use super::IfcModel;
use super::entities::{CurveSegment, IfcEntity, PlanFootprint, PlanFootprintCurve};
use std::collections::{BTreeMap, BTreeSet};

/// `OST_Site`, the one category whose lines are read.
pub(crate) const OST_SITE: i64 = -2_001_260;
/// The most points one file's lines hold.
const FILE_POINTS: usize = 500_000;
/// A `GArc` is sampled 24 steps of 4 points; a `GLine` has 2 points.
const ARC_SAMPLES: usize = 24 * 4 + 1;

/// The lines of one element in its own frame, feet: each style id
/// (`GStyleElem.m_id`) with its sampled points.
pub type PlanPaths = Vec<(i64, Vec<[f64; 3]>)>;

/// The lines read so far, by element index, within the file's point limit.
#[doc(hidden)]
#[derive(Debug)]
pub struct PlanLines {
    pub paths: BTreeMap<usize, PlanPaths>,
    remaining_points: usize,
}

impl Default for PlanLines {
    fn default() -> Self {
        Self {
            paths: BTreeMap::new(),
            remaining_points: FILE_POINTS,
        }
    }
}

impl PlanLines {
    /// Turns `markings` (each a style id and its points, document frame) into the frame of the element at
    /// `origin`, turned `rotation_radians` about Z, and keeps those inside
    /// the box of its own saved mesh (`mesh`, document frame), 0.01 ft more
    /// on each side. A path past the file's point limit is left out.
    pub fn keep(
        &mut self,
        index: usize,
        markings: &[(i64, Vec<[f64; 3]>)],
        origin: [f64; 3],
        rotation_radians: f64,
        mesh: &[[f64; 3]],
    ) {
        if mesh.is_empty() {
            return;
        }
        let (sin, cos) = (-rotation_radians).sin_cos();
        let local = |p: &[f64; 3]| {
            let (dx, dy) = (p[0] - origin[0], p[1] - origin[1]);
            [dx * cos - dy * sin, dx * sin + dy * cos, p[2] - origin[2]]
        };
        let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
        for v in mesh.iter().map(local) {
            for k in 0..3 {
                lo[k] = lo[k].min(v[k] - 0.01);
                hi[k] = hi[k].max(v[k] + 0.01);
            }
        }
        for (style, points) in markings {
            let path: Vec<[f64; 3]> = points.iter().map(local).collect();
            if path.len() < 2
                || path.len() > self.remaining_points
                || !path
                    .iter()
                    .all(|p| (0..3).all(|k| p[k].is_finite() && p[k] >= lo[k] && p[k] <= hi[k]))
            {
                continue;
            }
            self.remaining_points -= path.len();
            self.paths.entry(index).or_default().push((*style, path));
        }
    }
}

/// Attaches the lines read from each element's saved graphics to the model,
/// replacing any footprints these elements had.
pub(crate) fn attach(rf: &mut crate::RevitFile, model: &mut IfcModel, lines: PlanLines) {
    if lines.paths.is_empty() {
        return;
    }
    let ids: BTreeSet<u64> = lines
        .paths
        .values()
        .flatten()
        .filter_map(|(style, _)| u64::try_from(*style).ok())
        .collect();
    let Some(colours) = style_colours(rf, ids) else {
        return;
    };
    for (index, paths) in lines.paths {
        let mut by_colour: BTreeMap<[u8; 3], Vec<PlanFootprintCurve>> = BTreeMap::new();
        for (style, points) in paths {
            let Some(Some(rgb)) = colours.get(&style) else {
                continue;
            };
            let Some(curve) = footprint_curve(&points) else {
                continue;
            };
            by_colour.entry(*rgb).or_default().push(curve);
        }
        if by_colour.is_empty()
            || !matches!(
                model.entities.get(index),
                Some(IfcEntity::BuildingElement { .. })
            )
        {
            continue;
        }
        model.plan_footprints.insert(
            index,
            by_colour
                .into_iter()
                .map(|(rgb, curves)| PlanFootprint { rgb, curves })
                .collect(),
        );
    }
}

/// The colour of each style id a line names. A style whose colour is
/// ambiguous (a repeated id, or none read) maps to `None`.
fn style_colours(
    rf: &mut crate::RevitFile,
    ids: BTreeSet<u64>,
) -> Option<BTreeMap<i64, Option<[u8; 3]>>> {
    use crate::native_document as doc;
    use crate::native_metadata::identifier;
    // No ids would select every record.
    if ids.is_empty() {
        return None;
    }
    let opts = doc::Options {
        selected_ids: ids,
        releases: doc::FRAMED_RELEASES,
        ..Default::default()
    };
    let mut colours: BTreeMap<i64, Option<[u8; 3]>> = BTreeMap::new();
    doc::extract_graphs(rf, &opts, |record| {
        let Ok(id) = i64::try_from(record.identity.element_id) else {
            return Ok(());
        };
        let Some(graph) = &record.graph else {
            return Ok(());
        };
        let Some(root) = graph.objects.first() else {
            return Ok(());
        };
        if root.class_name != "GStyleElem"
            || identifier(&root.fields["m_id"]).ok() != Some(id)
            || identifier(&root.fields["m_categoryId"]).ok() != Some(OST_SITE)
            || root.fields["m_gstyleType"].as_i64() != Some(1)
        {
            return Ok(());
        }
        let mut styles = graph.objects.iter().filter(|o| o.class_name == "GStyle");
        let colour = styles
            .next()
            .filter(|_| styles.next().is_none())
            .and_then(|style| style.fields["m_color"].as_u64())
            .filter(|v| *v <= 0xff_ffff)
            // `GStyle.m_color` is packed as `0x00BBGGRR`, as the material
            // colours are.
            .map(|v| {
                let [r, g, b, ..] = v.to_le_bytes();
                [r, g, b]
            });
        colours
            .entry(id)
            .and_modify(|entry| *entry = None)
            .or_insert(colour);
        Ok(())
    })
    .ok()?;
    Some(colours)
}

/// One sampled path as the `IfcIndexedPolyCurve` points and segments that
/// draw the same curve: a line as one `IfcLineIndex`, an arc as one
/// `IfcArcIndex` through its middle sample, and a full circle (sampled back
/// onto its first point) as two half-circle arcs. The points are samples of
/// the analytic curve, so an arc's three points lie on its circle.
#[doc(hidden)]
pub fn footprint_curve(points: &[[f64; 3]]) -> Option<PlanFootprintCurve> {
    let xy = |p: &[f64; 3]| (p[0], p[1]);
    let distance = |a: (f64, f64), b: (f64, f64)| (a.0 - b.0).hypot(a.1 - b.1);
    let n = points.len();
    if n < 2 {
        return None;
    }
    let (first, last) = (xy(&points[0]), xy(&points[n - 1]));
    if n == 2 {
        return (distance(first, last) > 1e-9).then(|| PlanFootprintCurve {
            points: vec![first, last],
            segments: vec![CurveSegment::Line([0, 1])],
        });
    }
    if distance(first, last) >= 1e-6 {
        return Some(PlanFootprintCurve {
            points: vec![first, xy(&points[(n - 1) / 2]), last],
            segments: vec![CurveSegment::Arc([0, 1, 2])],
        });
    }
    if n != ARC_SAMPLES {
        return None;
    }
    let at = |step: usize| xy(&points[step * 4]);
    Some(PlanFootprintCurve {
        points: vec![at(0), at(6), at(12), at(18), at(24)],
        segments: vec![CurveSegment::Arc([0, 1, 2]), CurveSegment::Arc([2, 3, 4])],
    })
}
