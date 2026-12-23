//! A monolithic stair landing's underside follows the soffits of the two
//! straight flights that meet it, as Revit's own does.
//!
//! BIM4LCA / Nordic LCA `ARK_NordicLCA_Office_Concrete_As-Built.rvt`
//! (Revit 2024; CC BY-SA 4.0, <https://cris.vtt.fi/en/publications/bim-files-to-download/>)
//! has 21 monolithic landings. Drawn as flat slabs they held 100.4% to 104.7% of
//! Revit's volume. The volumes below, in cubic feet, and the heights, in feet,
//! are read from the bodies of Revit's own IFC4 export.
//!
//! That test runs against `RVT_NORDIC_LCA_DIR`, a folder holding that `.rvt`,
//! and skips when absent. The others build a stair by hand, whose joined volume
//! is known, to hold what keeps a landing flat.

use rvt::RevitFile;
use rvt::ifc::body_geometry::{Placement, body_mesh, element_body};
use rvt::ifc::entities::{IfcEntity, PropertySet, PropertyValue, RepresentationMap};
use rvt::ifc::export_content::{
    ExportContentPolicy, JOINED_LANDING_BODY_SOURCE, LANDING_SLAB_BODY_SOURCE,
    append_typed_production_elements,
};
use rvt::ifc::{ExportOptions, ExportQualityMode, SavedMeshChoice, run_export};
use rvt::research::element_record_plan_profiles::{
    PLAN_PROFILE_OUTER_FIELD, PLAN_PROFILE_SOURCE_FIELD,
};
use rvt::research::partition_schema_mvp::{
    AGGREGATE_WHOLE_FIELD, LANDING_BODY_BOTTOM_FIELD, LANDING_BODY_TOP_FIELD,
    LANDING_OUTLINE_SOURCE, STAIR_RUN_ACROSS_FIELDS, STAIR_RUN_CLIMB_FIELDS,
    STAIR_RUN_ORIGIN_FIELDS, STAIR_RUN_PROFILE_FIELD, STAIR_RUN_WIDTH_FIELD,
};
use rvt::walker::{DecodedElement, InstanceField};
use std::collections::BTreeMap;
use std::path::PathBuf;

/// (ElementId, volume, lowest and highest point) of Revit's landings.
const REVIT_LANDINGS: [(&str, f64, [f64; 2]); 21] = [
    ("2859208", 18.037807, [185.10474, 186.16944]),
    ("2859212", 17.897345, [190.71862, 191.78332]),
    ("2861138", 17.896666, [172.30807, 173.31341]),
    ("2861142", 17.756388, [177.38729, 178.39263]),
    ("2862243", 17.949162, [198.67844, 199.70594]),
    ("2862247", 17.808838, [203.95816, 204.98566]),
    ("2863245", 18.080861, [224.90157, 225.98425]),
    ("2863249", 17.940509, [230.67585, 231.75853]),
    ("2867926", 17.900049, [172.30807, 173.31341]),
    ("2867930", 17.756388, [177.38729, 178.39263]),
    ("2869613", 18.041195, [185.10474, 186.16944]),
    ("2869617", 17.897345, [190.71862, 191.78332]),
    ("2870922", 17.952543, [198.67844, 199.70594]),
    ("2870926", 17.808838, [203.95816, 204.98566]),
    ("2871738", 17.952545, [211.63776, 212.66526]),
    ("2871742", 17.808838, [216.91748, 217.94498]),
    ("2872558", 18.084241, [224.90157, 225.98425]),
    ("2872562", 17.940509, [230.67585, 231.75853]),
    ("2897997", 17.949165, [211.63776, 212.66526]),
    ("2898001", 17.808838, [216.91748, 217.94498]),
    ("3202702", 39.160123, [174.91250, 176.18110]),
];

fn body_source(set: &PropertySet) -> Option<&str> {
    set.properties
        .iter()
        .find_map(|property| match &property.value {
            PropertyValue::Text(text) if property.name == "BodySource" => Some(text.as_str()),
            _ => None,
        })
}

/// The volume of an element's drawn body, and its lowest and highest point.
fn measured(entity: &IfcEntity, maps: &[RepresentationMap]) -> (f64, [f64; 2]) {
    let IfcEntity::BuildingElement {
        location_feet,
        rotation_radians,
        ..
    } = entity
    else {
        panic!("a building element");
    };
    let placement = Placement::new(*location_feet, *rotation_radians);
    let mesh = element_body(entity, maps)
        .and_then(body_mesh)
        .expect("the element has a body");
    let at: Vec<[f64; 3]> = mesh.vertices.iter().map(|p| placement.apply(*p)).collect();
    // From a point of the body, so that the sum keeps its precision. The
    // mesh may draw a brep's faces from both sides: only one side counts.
    let origin = at[0];
    let from =
        |i: u32| -> [f64; 3] { std::array::from_fn(|axis| at[i as usize][axis] - origin[axis]) };
    let signed: Vec<f64> = mesh
        .triangles
        .iter()
        .map(|&[a, b, c]| {
            let (a, b, c) = (from(a), from(b), from(c));
            (a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0])
                + a[2] * (b[0] * c[1] - b[1] * c[0]))
                / 6.0
        })
        .collect();
    let whole: f64 = signed.iter().sum();
    let one_side: f64 = signed[..signed.len() / 2].iter().sum();
    let heights = at
        .iter()
        .fold([f64::INFINITY, f64::NEG_INFINITY], |[low, high], p| {
            [low.min(p[2]), high.max(p[2])]
        });
    (whole.abs().max(one_side.abs()), heights)
}

#[test]
fn nordic_office_monolithic_landings_are_revits() {
    let Some(dir) = std::env::var_os("RVT_NORDIC_LCA_DIR").map(PathBuf::from) else {
        eprintln!("skipping: RVT_NORDIC_LCA_DIR is not set");
        return;
    };
    let path = dir.join("ARK_NordicLCA_Office_Concrete_As-Built.rvt");
    if !path.exists() {
        eprintln!("skipping: model absent");
        return;
    }
    let mut rf = RevitFile::open(&path).expect("open");
    let options = ExportOptions::default().with_saved_meshes(SavedMeshChoice::Off);
    let model = run_export(&mut rf, &options).expect("export").model;
    let mut drawn = BTreeMap::new();
    for entity in &model.entities {
        let IfcEntity::BuildingElement {
            type_guid: Some(tag),
            property_set: Some(set),
            ..
        } = entity
        else {
            continue;
        };
        if body_source(set) != Some(JOINED_LANDING_BODY_SOURCE) {
            continue;
        }
        let (volume, heights) = measured(entity, &model.representation_maps);
        drawn.insert(tag.clone(), (volume, heights));
    }
    assert_eq!(drawn.len(), REVIT_LANDINGS.len(), "{:?}", drawn.keys());
    for (id, volume, heights) in REVIT_LANDINGS {
        let (ours, span) = drawn[id];
        assert!(
            (ours / volume - 1.0).abs() < 1e-5,
            "landing {id}: {ours:.6} ft3, Revit's {volume:.6}"
        );
        for (at, revit) in span.iter().zip(heights) {
            assert!(
                (at - revit).abs() < 1e-4,
                "landing {id}: {span:?}, Revit's {heights:?}"
            );
        }
    }
}

fn float(value: f64) -> InstanceField {
    InstanceField::Float { value, size: 8 }
}

fn points(list: &[[f64; 2]]) -> InstanceField {
    let pair = |p: &[f64; 2]| InstanceField::Vector(p.map(float).to_vec());
    InstanceField::Vector(list.iter().map(pair).collect())
}

/// An element with its record box, in stair 1 unless it is that stair.
fn element(
    id: u32,
    class: &str,
    [low, high]: [[f64; 3]; 2],
    own: Vec<(&str, InstanceField)>,
) -> DecodedElement {
    let mut fields: Vec<(String, InstanceField)> = [
        ("m_locationX", (low[0] + high[0]) / 2.0),
        ("m_locationY", (low[1] + high[1]) / 2.0),
        ("m_locationZ", low[2]),
        ("m_bboxWidth", high[0] - low[0]),
        ("m_bboxDepth", high[1] - low[1]),
        ("m_bboxHeight", high[2] - low[2]),
    ]
    .map(|(name, value)| (name.to_string(), float(value)))
    .into();
    let source = InstanceField::String("partition_element_record".into());
    fields.push(("m_source".into(), source));
    if id != 1 {
        let whole = InstanceField::ElementId { tag: 0, id: 1 };
        fields.push((AGGREGATE_WHOLE_FIELD.into(), whole));
    }
    fields.extend(own.into_iter().map(|(name, value)| (name.into(), value)));
    DecodedElement {
        id: Some(id),
        class: class.into(),
        fields,
        byte_range: 0..0,
        provenance: Default::default(),
    }
}

/// A flight 3.5 ft wide from `start`, climbing along Y with `climb` (1 or -1),
/// its side view `[along, up]` from its start.
fn flight(id: u32, start: [f64; 3], climb: f64, profile: &[[f64; 2]]) -> DecodedElement {
    let [x, y, z] = start;
    let far = profile.iter().fold(0.0, |far: f64, p| far.max(p[0]));
    let (low, high) = profile.iter().fold((0.0, 0.0), |(low, high), p| {
        (f64::min(low, p[1]), f64::max(high, p[1]))
    });
    let end = y + climb * far;
    let mut own = vec![
        (STAIR_RUN_WIDTH_FIELD, float(3.5)),
        (STAIR_RUN_PROFILE_FIELD, points(profile)),
    ];
    own.extend(STAIR_RUN_ORIGIN_FIELDS.into_iter().zip(start.map(float)));
    let climbs = [0.0, climb].map(float);
    own.extend(STAIR_RUN_CLIMB_FIELDS.into_iter().zip(climbs));
    let across = [1.0, 0.0].map(float);
    own.extend(STAIR_RUN_ACROSS_FIELDS.into_iter().zip(across));
    let bounds = [[x, y.min(end), z + low], [x + 3.5, y.max(end), z + high]];
    element(id, "StairsRun", bounds, own)
}

/// A flight that rises half a foot in each and arrives at the landing's edge,
/// `drop` ft lower than it should.
fn arriving(drop: f64) -> DecodedElement {
    let side = [[0.0, -1.2], [10.0, 3.8], [10.0, 5.0], [0.0, 0.0]];
    flight(10, [0.0, 14.0, -drop], -1.0, &side)
}

/// A flight that leaves the landing's edge at the same slope, `aside` ft along
/// it from its place.
fn leaving(aside: f64) -> DecodedElement {
    let side = [[0.0, -0.7], [10.0, 4.3], [10.0, 5.0], [0.0, 0.0]];
    flight(11, [4.5 + aside, 4.0, 5.0], 1.0, &side)
}

/// The `BodySource`, volume and heights of a landing 8 ft by 4 and 1 thick,
/// its top at 5 ft, in a stair with `flights`.
fn landing_beside(flights: Vec<DecodedElement>) -> (String, f64, [f64; 2]) {
    let outline = [[0.0, 0.0], [8.0, 0.0], [8.0, 4.0], [0.0, 4.0]];
    let own = vec![
        (
            PLAN_PROFILE_SOURCE_FIELD,
            InstanceField::String(LANDING_OUTLINE_SOURCE.into()),
        ),
        (PLAN_PROFILE_OUTER_FIELD, points(&outline)),
        (LANDING_BODY_BOTTOM_FIELD, float(4.0)),
        (LANDING_BODY_TOP_FIELD, float(5.0)),
    ];
    let stair = element(1, "Stair", [[0.0; 3], [8.0, 14.0, 10.0]], Vec::new());
    let landing = element(2, "StairsLanding", [[0.0; 3], [8.0, 4.0, 5.0]], own);
    let mut entities = Vec::new();
    let appended = append_typed_production_elements(
        [stair, landing].into_iter().chain(flights),
        &mut entities,
        &mut Vec::new(),
        ExportContentPolicy::for_quality_mode(ExportQualityMode::Scaffold),
    );
    let entity = &entities[appended.id_to_entity[&2]];
    let IfcEntity::BuildingElement {
        property_set: Some(set),
        ..
    } = entity
    else {
        panic!("the landing is written");
    };
    let (volume, heights) = measured(entity, &[]);
    (body_source(set).unwrap_or("").into(), volume, heights)
}

fn assert_flat(flights: Vec<DecodedElement>, why: &str) {
    let (source, volume, heights) = landing_beside(flights);
    assert_eq!(source, LANDING_SLAB_BODY_SOURCE, "{why}");
    assert!((volume - 32.0).abs() < 1e-9, "{why}: {volume}");
    assert_eq!(heights, [4.0, 5.0], "{why}");
}

/// The arriving flight's soffit is 0.2 ft under the landing's at its edge and
/// meets it 0.4 ft in; the leaving one's is 0.3 ft over it and meets it 0.6 ft in.
#[test]
fn two_flights_run_their_soffits_into_a_landing() {
    let (source, volume, heights) = landing_beside(vec![arriving(0.0), leaving(0.0)]);
    assert_eq!(source, JOINED_LANDING_BODY_SOURCE);
    let joined = 32.0 + 3.5 * (0.4 * 0.2 - 0.6 * 0.3) / 2.0;
    assert!((volume - joined).abs() < 1e-6, "{volume}, not {joined}");
    assert!((heights[0] - 3.8).abs() < 1e-6, "{heights:?}");
    assert!((heights[1] - 5.0).abs() < 1e-6, "{heights:?}");
}

#[test]
fn a_landing_its_flights_do_not_settle_stays_flat() {
    assert_flat(vec![arriving(0.0)], "one flight");
    assert_flat(
        vec![arriving(0.0), leaving(0.1)],
        "a flight that runs past the edge it meets",
    );
    assert_flat(
        vec![arriving(3.0), leaving(0.0)],
        "a flight that ends below the landing",
    );
    // A soffit close to vertical, 5,000,000 ft under the landing at its edge.
    let steep = [[0.0, -1.5e7], [10.0, -5e6], [10.0, 5.0], [0.0, 0.0]];
    assert_flat(
        vec![flight(10, [0.0, 14.0, 0.0], -1.0, &steep), leaving(0.0)],
        "a soffit close to vertical",
    );
    let flat = [[0.0, 0.0], [10.0, 0.0], [5.0, 0.0]];
    assert_flat(
        vec![flight(10, [0.0, 14.0, 5.0], -1.0, &flat), leaving(0.0)],
        "a flight with no volume",
    );
    let broken = [[0.0, f64::NAN], [10.0, 3.8], [10.0, 5.0], [0.0, 0.0]];
    assert_flat(
        vec![flight(10, [0.0, 14.0, 0.0], -1.0, &broken), leaving(0.0)],
        "a flight with a point that is not a number",
    );
}
