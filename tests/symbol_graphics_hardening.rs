//! `symbol_graphics::decode` on hand-made symbol graphs no real file holds:
//! a curve whose parameter range would need billions of points, a tree that
//! names one branch from many places, and a filter placed in two frames.

use rvt::research::native_parameters::ObjectGraph;
use rvt::research::symbol_graphics::{self, PrimitiveKind};
use serde_json::{Value, json};

/// A hand-made graph: objects (class, fields) and pointers (source object,
/// offset, target object).
fn graph(objects: &[(&str, Value)], edges: &[(usize, usize, usize)]) -> ObjectGraph {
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

fn ptr(offset: usize) -> Value {
    json!({"class_tag": null, "offset": offset, "pointer_token": 1})
}

fn line() -> (&'static str, Value) {
    (
        "GLine",
        json!({"m_GInfo": {"m_flags": 0}, "m_endParams": [0.0, 1.0],
            "m_origin": [0.0, 0.0, 0.0], "m_dirVec": [1.0, 0.0, 0.0]}),
    )
}

fn bounded_arc(end: f64) -> (&'static str, Value) {
    (
        "GArc",
        json!({"m_GInfo": {"m_flags": symbol_graphics::BOUNDED_CURVE}, "m_endParams": [0.0, end],
            "m_center": [0.0, 0.0, 0.0], "m_xVec": [1.0, 0.0, 0.0], "m_yVec": [0.0, 1.0, 0.0],
            "m_radius": 1.0}),
    )
}

#[test]
fn an_arc_needing_too_many_samples_is_not_read() {
    let g = graph(
        &[
            (
                "GElement",
                json!({"m_GInfo": {"m_flags": 0}, "m_subNodes": [ptr(10), ptr(20)]}),
            ),
            bounded_arc(1e9),
            bounded_arc(std::f64::consts::PI),
        ],
        &[(0, 10, 1), (0, 20, 2)],
    );
    let symbol = symbol_graphics::decode(&g);
    assert_eq!(symbol.primitives.len(), 1, "only the half turn is read");
    let arc = &symbol.primitives[0];
    assert_eq!((arc.kind, arc.object_index), (PrimitiveKind::Arc, 2));
    assert_eq!(arc.points, [0, 33], "a half turn at pi/32");
    assert!(
        symbol
            .diagnostics
            .iter()
            .any(|d| d == "object 1: GArc not read"),
        "{:?}",
        symbol.diagnostics
    );
}

#[test]
fn a_branch_named_from_many_places_stops_at_the_traversal_limit() {
    // 40 groups, each naming the next twice: 2^40 paths to one line.
    let mut objects = vec![
        (
            "GGroup",
            json!({"m_GInfo": {"m_flags": 0}, "m_subNodes": [ptr(10), ptr(20)]})
        );
        40
    ];
    objects.push(line());
    let edges: Vec<_> = (0..40)
        .flat_map(|i| [(i, 10, i + 1), (i, 20, i + 1)])
        .collect();
    let symbol = symbol_graphics::decode(&graph(&objects, &edges));
    assert!(
        symbol
            .diagnostics
            .iter()
            .any(|d| d.ends_with("traversal limit")),
        "{:?}",
        symbol.diagnostics
    );
    assert_eq!(symbol.diagnostics.len(), 1, "one diagnostic");
    assert!(symbol.primitives.len() <= 1_000_000);
}

#[test]
fn fan_out_past_the_nesting_limit_counts_against_the_traversal_limit() {
    // 64 groups, each naming the next twice, reach a group at the nesting
    // limit by 2^64 paths; it names 16 children, each past the limit.
    let mut objects = vec![
        (
            "GGroup",
            json!({"m_GInfo": {"m_flags": 0}, "m_subNodes": [ptr(10), ptr(20)]})
        );
        64
    ];
    let fan: Vec<Value> = (1..=16).map(|k| ptr(10 * k)).collect();
    objects.push((
        "GGroup",
        json!({"m_GInfo": {"m_flags": 0}, "m_subNodes": fan}),
    ));
    objects.push(line());
    let mut edges: Vec<_> = (0..64)
        .flat_map(|i| [(i, 10, i + 1), (i, 20, i + 1)])
        .collect();
    edges.extend((1..=16).map(|k| (64, 10 * k, 65)));
    let symbol = symbol_graphics::decode(&graph(&objects, &edges));
    let limits = symbol
        .diagnostics
        .iter()
        .filter(|d| d.ends_with("traversal limit"))
        .count();
    assert_eq!(limits, 1, "the walk stops once");
    assert!(
        symbol.diagnostics.len() <= 1_000_001,
        "every nesting-limit visit is charged: {} diagnostics",
        symbol.diagnostics.len()
    );
    assert!(symbol.primitives.is_empty(), "the line is past the limit");
}

#[test]
fn a_solid_under_two_filters_is_a_primitive_under_each() {
    // The root names filter A, filter B and filter A again; both filters
    // name one Geometry, whose one face is not read.
    let filter = (
        "GFilter",
        json!({"m_GInfo": {"m_flags": 0}, "m_oConditions": [ptr(10)], "m_subNodes": [ptr(20)]}),
    );
    let condition = |param: i64| {
        (
            "GConditionInt",
            json!({"m_comp": 0, "m_param": param, "m_value": 1}),
        )
    };
    let g = graph(
        &[
            (
                "GElement",
                json!({"m_GInfo": {"m_flags": 0}, "m_subNodes": [ptr(10), ptr(20), ptr(30)]}),
            ),
            filter.clone(),
            condition(3),
            filter,
            condition(4),
            (
                "Geometry",
                json!({"m_GInfo": {"m_flags": 0}, "m_pFaces": [ptr(10)]}),
            ),
            (
                "Face",
                json!({"m_pFirstLoop": {"class_tag": null, "offset": 0, "pointer_token": 0}}),
            ),
        ],
        &[
            (0, 10, 1),
            (0, 20, 3),
            (0, 30, 1),
            (1, 10, 2),
            (1, 20, 5),
            (3, 10, 4),
            (3, 20, 5),
            (5, 10, 6),
        ],
    );
    let symbol = symbol_graphics::decode(&g);
    let solids: Vec<_> = symbol
        .primitives
        .iter()
        .map(|p| {
            (
                p.kind,
                p.object_index,
                symbol.chains[p.chain as usize].clone(),
                p.faces_unread,
            )
        })
        .collect();
    assert_eq!(
        solids,
        [
            (PrimitiveKind::Solid, 5, vec![0], 1),
            (PrimitiveKind::Solid, 5, vec![1], 1),
        ],
        "one primitive per condition chain, the repeat under filter A read once"
    );
}

#[test]
fn a_filter_placed_in_two_frames_keeps_each_frames_direction() {
    // The root holds a filter and an embedded symbol that places the same
    // filter turned a quarter about Z (+X to +Y).
    let filter = (
        "GFilter",
        json!({"m_GInfo": {"m_flags": 0}, "m_oConditions": [ptr(10)], "m_subNodes": [ptr(20)]}),
    );
    let condition = (
        "GConditionDir",
        json!({"m_comp": 10, "m_negateDirCondition": false, "m_dir": [1.0, 0.0, 0.0]}),
    );
    let instance = (
        "GInstance",
        json!({"m_GInfo": {"m_flags": 0}, "m_instanceInfo": ptr(10), "m_oEmbeddedSymbolGRep": ptr(20)}),
    );
    let info = (
        "InstanceInfo",
        json!({"m_symbolId": {"m_id": {"m_id64": 7}},
            "m_Trf": {"m_3x3": [[0.0, -1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]], "m_or": [0.0, 0.0, 0.0]}}),
    );
    let g = graph(
        &[
            (
                "GElement",
                json!({"m_GInfo": {"m_flags": 0}, "m_subNodes": [ptr(10), ptr(20)]}),
            ),
            filter,
            condition,
            instance,
            info,
            line(),
        ],
        &[
            (0, 10, 1),
            (0, 20, 3),
            (1, 10, 2),
            (1, 20, 5),
            (3, 10, 4),
            (3, 20, 1),
        ],
    );
    let symbol = symbol_graphics::decode(&g);
    let directions: Vec<_> = symbol.conditions.iter().map(|c| c.direction).collect();
    assert_eq!(directions, [Some([1.0, 0.0, 0.0]), Some([0.0, 1.0, 0.0])]);
    let lines: Vec<_> = symbol
        .primitives
        .iter()
        .map(|p| {
            (
                p.embedded,
                symbol.chains[p.chain as usize].clone(),
                symbol.points[p.points[1] as usize - 1],
            )
        })
        .collect();
    assert_eq!(
        lines,
        [
            (false, vec![0], [1.0, 0.0, 0.0]),
            (true, vec![1], [0.0, 1.0, 0.0])
        ],
        "each line on its own frame's condition"
    );
}
