//! `Export2DElements`: the model lines in an element's saved graphics are
//! written as an IFC `FootPrint` representation beside its Body, one
//! `IfcGeometricSet` per colour, its `IfcIndexedPolyCurve` items carrying true
//! arcs and its `IfcStyledItem` an `IfcCurveStyle` of the line colour.

use rvt::convert::ConvertOptions;
use rvt::ifc::entities::{Extrusion, IfcEntity, PlanFootprint};
use rvt::ifc::plan_footprints::{PlanLines, footprint_curve};
use rvt::ifc::step_writer::write_step;
use rvt::ifc::{ExportOptions, IfcModel};
use rvt::research::native_graphics_traversal::{PlanMarking, plan_markings};
use rvt::research::native_parameters::ObjectGraph;
use serde_json::{Value, json};
use std::collections::BTreeMap;

/// A `GElement` whose one child is a filter holding `leaves`, as a site
/// family's model lines are saved: a branch of curves alone.
fn graph(leaves: &[(&str, Value)]) -> ObjectGraph {
    let ptr = |offset: usize| json!({"class_tag": null, "offset": offset, "pointer_token": 1});
    let children: Vec<Value> = (0..leaves.len()).map(|i| ptr(100 + i)).collect();
    let mut objects = vec![
        (
            "GElement",
            json!({"m_GInfo": {"m_flags": 0}, "m_subNodes": [ptr(10)]}),
        ),
        (
            "GFilter",
            json!({"m_GInfo": {"m_flags": 0}, "m_subNodes": children, "m_oConditions": []}),
        ),
    ];
    objects.extend(leaves.iter().cloned());
    let mut edges = vec![(0, 10, 1)];
    edges.extend((0..leaves.len()).map(|i| (1, 100 + i, 2 + i)));
    serde_json::from_value(json!({
        "consumed_bytes": 0,
        "objects": objects.iter().map(|(c, f)| json!({
            "class_tag": 0, "class_name": c, "token": 0, "start": 0, "fields_end": 0, "fields": f,
        })).collect::<Vec<_>>(),
        "edges": edges.iter().map(|(s, o, t)| json!({
            "source_object_index": s, "pointer_offset": o, "pointer_token": 1,
            "target_object_index": t, "target_class_tag": 0,
        })).collect::<Vec<_>>(),
    }))
    .expect("a graph")
}

fn info(tag: i64, flags: u64) -> Value {
    json!({"m_tag": tag, "m_flags": flags, "m_categoryId": 77})
}

fn line_with(info: Value, z_step: f64) -> (&'static str, Value) {
    (
        "GLine",
        json!({"m_GInfo": info, "m_endParams": [0.0, 10.0],
            "m_origin": [0.0, 0.0, 0.0], "m_dirVec": [1.0, 0.0, z_step]}),
    )
}

fn line() -> (&'static str, Value) {
    line_with(info(1, 0x200), 0.0)
}

fn arc(end: f64) -> (&'static str, Value) {
    (
        "GArc",
        json!({"m_GInfo": info(2, 0x200), "m_endParams": [0.0, end],
            "m_center": [0.0, 0.0, 0.0], "m_xVec": [1.0, 0.0, 0.0], "m_yVec": [0.0, 1.0, 0.0],
            "m_radius": 1.0}),
    )
}

fn read(graph: &ObjectGraph) -> Vec<PlanMarking> {
    plan_markings(graph, &|_| None, 3)
}

fn paths(markings: &[PlanMarking]) -> Vec<(i64, Vec<[f64; 3]>)> {
    markings
        .iter()
        .map(|m| (m.style, m.points.clone()))
        .collect()
}

fn element() -> IfcEntity {
    IfcEntity::BuildingElement {
        ifc_type: "IFCBUILDINGELEMENTPROXY".into(),
        name: "Site line work".into(),
        type_guid: Some("1".into()),
        predefined_type: None,
        storey_index: None,
        material_index: None,
        property_set: None,
        location_feet: Some([0.0, 0.0, 0.0]),
        rotation_radians: Some(0.0),
        extrusion: Some(Extrusion::rectangle(100.0, 100.0, 1.0)),
        host_element_index: None,
        material_layer_set_index: None,
        material_profile_set_index: None,
        solid_shape: None,
        representation_map_index: None,
    }
}

/// `markings` as the export writes them, all in black (the types are
/// `#[non_exhaustive]`, so the footprint is built through its serialized
/// form).
fn footprint(markings: &[PlanMarking]) -> PlanFootprint {
    let curves: Vec<_> = markings
        .iter()
        .map(|m| footprint_curve(&m.points).expect("a curve"))
        .collect();
    serde_json::from_value(json!({"rgb": [0, 0, 0], "curves": curves})).expect("a footprint")
}

fn model(plan_footprints: BTreeMap<usize, Vec<PlanFootprint>>) -> IfcModel {
    IfcModel {
        entities: vec![element()],
        plan_footprints,
        ..Default::default()
    }
}

#[test]
fn two_dimensional_elements_are_off_by_default() {
    assert!(!ExportOptions::default().export_2d_elements);
    assert!(
        ExportOptions::default()
            .with_export_2d_elements(true)
            .export_2d_elements
    );
    assert!(!ConvertOptions::default().export_2d_elements);
    assert!(!ConvertOptions::rvt_ifc_defaults().export_2d_elements);
}

#[test]
fn model_lines_become_a_footprint_of_lines_and_true_arcs() {
    let markings = read(&graph(&[
        line(),
        arc(std::f64::consts::PI),
        arc(0.0), // an empty range is a full turn
    ]));
    assert_eq!(markings.len(), 3);
    assert!(markings.iter().all(|m| m.style == 77));
    let step = write_step(&model(BTreeMap::from([(0, vec![footprint(&markings)])])));

    let count = |needle: &str| step.matches(needle).count();
    assert_eq!(count("=IFCGEOMETRICSET("), 1);
    assert_eq!(count("=IFCINDEXEDPOLYCURVE("), 3);
    assert_eq!(count("IFCLINEINDEX((1,2))"), 1);
    assert_eq!(count("IFCARCINDEX((1,2,3))"), 2);
    assert_eq!(count("IFCARCINDEX((3,4,5))"), 1);
    // Ten feet is 3.048 m.
    assert!(step.contains("((0.000000,0.000000),(3.048000,0.000000))"));
    assert!(step.contains("IFCCOLOURRGB($,0.000000,0.000000,0.000000)"));
    assert_eq!(count("=IFCCURVESTYLE("), 1);
    assert_eq!(count("=IFCSTYLEDITEM("), 1);
    // The FootPrint and the Body share the product's definition shape.
    let footprint = step
        .lines()
        .find(|line| line.contains("'FootPrint','GeometricSet'"))
        .expect("a FootPrint representation");
    let id = footprint.split('=').next().expect("its id");
    let product = step
        .lines()
        .find(|line| line.contains("=IFCPRODUCTDEFINITIONSHAPE("))
        .expect("a product definition shape");
    assert!(product.contains(&format!(",{id}")), "{product}");
}

#[test]
fn only_tagged_visible_level_lines_are_read() {
    let markings = read(&graph(&[
        line_with(info(-1, 0x200), 0.0), // untagged
        line_with(info(1, 0), 0.0),      // flag 0x200 not set
        line_with(info(1, 0x220), 0.0),  // hidden
        line_with(info(1, 0x200), 0.5),  // not level
    ]));
    assert!(markings.is_empty(), "{markings:?}");
}

#[test]
fn an_element_without_lines_has_no_footprint() {
    assert!(read(&graph(&[])).is_empty());
    let step = write_step(&model(BTreeMap::new()));
    assert!(!step.contains("'FootPrint'"));
    assert!(!step.contains("=IFCGEOMETRICSET("));
}

#[test]
fn an_element_past_4096_curves_has_none() {
    let lines = |n: usize| read(&graph(&vec![line(); n]));
    assert_eq!(lines(4_096).len(), 4_096);
    assert!(lines(4_097).is_empty());
}

#[test]
fn a_file_holds_at_most_500_000_points() {
    let marking = read(&graph(&[line()])).remove(0);
    let many = paths(&vec![marking.clone(); 249_999]);
    let mesh = [[0.0, 0.0, 0.0], [10.0, 0.0, 0.0]];
    let mut lines = PlanLines::default();
    lines.keep(0, &many, [0.0; 3], 0.0, &mesh);
    lines.keep(1, &paths(&[marking.clone(), marking]), [0.0; 3], 0.0, &mesh);
    assert_eq!(lines.paths[&0].len(), 249_999);
    assert_eq!(lines.paths[&1].len(), 1, "one more line fits, not two");
}

#[test]
fn lines_are_kept_in_the_element_frame_inside_its_mesh() {
    let markings = paths(&read(&graph(&[line()])));
    let mut lines = PlanLines::default();
    // A quarter turn about an element at (0, 0): the document's +X is its -Y.
    let turn = std::f64::consts::FRAC_PI_2;
    let mesh = [[0.0, 0.0, 0.0], [10.0, 0.005, 0.0]];
    lines.keep(0, &markings, [0.0; 3], turn, &mesh);
    let end = lines.paths[&0][0].1[1];
    assert!(
        end[0].abs() < 1e-9 && (end[1] + 10.0).abs() < 1e-9,
        "{end:?}"
    );
    // A mesh that stops short of the line leaves it out.
    lines.keep(1, &markings, [0.0; 3], 0.0, &[[0.0; 3], [9.0, 0.0, 0.0]]);
    assert!(!lines.paths.contains_key(&1));
}

#[test]
fn the_footprint_survives_the_graph_rvt_ifc_writes_from() {
    let markings = read(&graph(&[line(), arc(std::f64::consts::PI)]));
    let model = model(BTreeMap::from([(0, vec![footprint(&markings)])]));
    for meshes in [false, true] {
        let ifcx = rvt::convert::graph(&model, &ConvertOptions::default(), meshes);
        assert_eq!(ifcx.to_model().plan_footprints, model.plan_footprints);
        let step = rvt::convert::ifc4_step(&ifcx, Some(0));
        assert!(step.contains("'FootPrint','GeometricSet'"));
        assert_eq!(step.matches("=IFCINDEXEDPOLYCURVE(").count(), 2);
    }
}

#[test]
fn an_arc_too_flat_to_write_is_a_line() {
    // Radius 1,000 ft over 1e-4 rad: the three points round onto one line.
    let points: Vec<[f64; 3]> = (0..97)
        .map(|s| {
            let a = -0.00005 + 0.0001 * f64::from(s) / 96.0;
            [1000.0 * a.cos(), 1000.0 * a.sin(), 0.0]
        })
        .collect();
    let curve = serde_json::to_value(footprint_curve(&points).expect("a curve")).unwrap();
    assert_eq!(curve["segments"], json!([{"Line": [0, 1]}]));
}

#[test]
fn a_walk_cut_short_reads_no_lines() {
    let mut leaves = vec![line(); 100];
    leaves.extend(vec![("GPoint", json!({})); 100_000]);
    assert!(read(&graph(&leaves)).is_empty());
}

#[test]
fn a_walk_cut_at_its_depth_reads_no_lines() {
    // A line beside 130 nested groups, past the walk's depth of 128.
    let ptr = |offset: usize| json!({"class_tag": null, "offset": offset, "pointer_token": 1});
    let group = |children: Vec<Value>| {
        (
            "GGroup",
            json!({"m_GInfo": {"m_flags": 0}, "m_subNodes": children}),
        )
    };
    let mut objects = vec![("GElement", group(vec![ptr(10), ptr(20)]).1), line()];
    let mut edges = vec![(0, 10, 1), (0, 20, 2)];
    for i in 2..132 {
        objects.push(group(vec![ptr(10)]));
        edges.push((i, 10, i + 1));
    }
    objects.push(group(Vec::new()));
    let graph: ObjectGraph = serde_json::from_value(json!({
        "consumed_bytes": 0,
        "objects": objects.iter().map(|(c, f)| json!({
            "class_tag": 0, "class_name": c, "token": 0, "start": 0, "fields_end": 0, "fields": f,
        })).collect::<Vec<_>>(),
        "edges": edges.iter().map(|(s, o, t)| json!({
            "source_object_index": s, "pointer_offset": o, "pointer_token": 1,
            "target_object_index": t, "target_class_tag": 0,
        })).collect::<Vec<_>>(),
    }))
    .expect("a graph");
    assert!(read(&graph).is_empty());
}
