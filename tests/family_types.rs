//! A family file's own types and their parameter values, read from its
//! records, equal the type table Revit wrote in its PartAtom stream at save:
//! on Autodesk's sample family of every release 2016 to 2027
//! (`RVT_SAMPLES_DIR`) and on the Revit 2020 families of
//! `RVT_FAMILY_BLEND_DIR`.
//!
//! The family's `FamilyTypeTable` names the types PartAtom lists, in its
//! order, and each length, material and text PartAtom prints of a parameter
//! the family defines equals the record's value at PartAtom's precision. A
//! built-in parameter has no definition in the file; only known lengths are
//! read.
//!
//! The hand-made tables hold what no real file does: a table whose shape is
//! wrong is refused, one whose text would grow far past what the file holds
//! is refused, and a family's increment table, which opens with its
//! template's increments, is accepted only where the order of its rows
//! routes nothing.
//!
//! `RVT_REQUIRE_CORPUS=1` turns a missing release into a failure.

mod common;

use rvt::RevitFile;
use rvt::elements::parameters::{family_types_lossy, saved_parameters_lossy};
use rvt::research::graph_value::Fv;
use rvt::research::native_family_types::{FamilyType, Target, own_family, types};
use rvt::research::native_index::{route_episode, storage_increments};
use rvt::research::native_parameter_definitions::Definition;
use rvt::walker;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// The digits PartAtom prints after the point.
fn decimals(text: &str) -> i32 {
    text.split_once('.').map_or(0, |(_, d)| d.len() as i32)
}

/// Checks the types read from the records of the family at `path` against
/// its PartAtom table, and gives the values compared.
fn compare_with_partatom(path: &Path) -> usize {
    let at = path.display();
    let mut rf = RevitFile::open(path).expect("open family");
    let atom = rf.part_atom().expect("PartAtom");
    let atom = atom.family_types().expect("PartAtom types");
    let read = family_types_lossy(&mut rf);
    let warnings = &read.diagnostics.warnings;
    assert!(warnings.is_empty(), "{at}: {warnings:?}");
    let records = read.value.expect("the family's own types");
    assert_eq!(records.len(), atom.len(), "{at}: types");
    let current = records.iter().filter(|t| t["current"] == true).count();
    assert_eq!(current, 1, "{at}: one current type");

    let mut compared = 0;
    for (record, atom) in records.iter().zip(&atom) {
        // PartAtom names a family's one unnamed type after the family.
        let unnamed = records.len() == 1 && record["name"].is_null();
        assert!(unnamed || record["name"] == atom.name.as_str(), "{at}");
        for parameter in &atom.parameters {
            let name = parameter.display_name.as_deref().unwrap_or(&parameter.name);
            let at = format!("{at} {}: {name}", atom.name);
            let values = record["parameters"].as_array().expect("parameters");
            let Some(value) = values.iter().find(|p| p["name"] == name) else {
                let kind = parameter.kind.as_deref();
                assert_eq!(kind, Some("system"), "{at} not read");
                continue;
            };
            match parameter.type_of_parameter.as_deref() {
                Some("Length") => {
                    let per_metre = match parameter.units.as_deref() {
                        Some("mm") => 1000.0,
                        Some("'") => 1.0 / 0.3048,
                        Some("\"") => 12.0 / 0.3048,
                        _ => continue,
                    };
                    let length = value["si_value"].as_f64().expect("SI length") * per_metre;
                    let printed: f64 = parameter.value.parse().expect("a decimal length");
                    let half = 0.5 * 10f64.powi(-decimals(&parameter.value));
                    let near = (length - printed).abs() <= half + 1e-9;
                    assert!(near, "{at} {length}, PartAtom {printed}");
                }
                // The material -1 is the category's.
                Some("Material") if value["value"] == -1 => {
                    assert_eq!(parameter.value, "<By Category>", "{at}");
                }
                Some("Material") => {
                    assert_eq!(value["target_name"], parameter.value.as_str(), "{at}");
                }
                Some("Text") => assert_eq!(value["value"], parameter.value.as_str(), "{at}"),
                _ => continue,
            }
            compared += 1;
        }
    }
    compared
}

#[test]
fn family_types_from_records_equal_partatom_on_every_release() {
    let mut missing = Vec::new();
    for year in common::ALL_YEARS {
        let path = common::sample_for_year(year);
        if !path.exists() {
            missing.push(year);
            continue;
        }
        // Height, Length, Width and the two materials, on each of three types.
        assert_eq!(compare_with_partatom(&path), 15, "{year}: values compared");

        let mut rf = RevitFile::open(&path).expect("open family");
        let elements = walker::iter_elements(&mut rf).expect("elements");
        let elements: Vec<_> = elements.collect();
        let saved = saved_parameters_lossy(&mut rf, &elements);
        let warnings = saved.diagnostics.warnings;
        assert!(warnings.is_empty(), "{year}: {warnings:?}");
        let with_values = elements.iter().filter(|e| {
            let entries = saved.value.entries_for(e);
            !entries.is_empty()
        });
        assert_ne!(with_values.count(), 0, "{year}: saved parameters");
    }
    let required = std::env::var("RVT_REQUIRE_CORPUS").is_ok_and(|v| v == "1" || v == "true");
    assert!(
        missing.is_empty() || !required,
        "family corpus incomplete, missing {missing:?}, and RVT_REQUIRE_CORPUS is set"
    );
    if missing.len() == common::ALL_YEARS.len() {
        eprintln!("skipping: no family file under RVT_SAMPLES_DIR");
    }
}

/// `rvt-info --json` lists the types read from the records under
/// `family_type_records`, meets `docs/schemas/summary.schema.json`, and each
/// value meets the saved parameter of `decoded-elements.schema.json`.
#[test]
fn rvt_info_lists_the_family_types_read_from_records() {
    let paths = common::ALL_YEARS.map(common::sample_for_year);
    let paths: Vec<_> = paths.into_iter().filter(|p| p.exists()).collect();
    if paths.is_empty() {
        eprintln!("skipping: no family file under RVT_SAMPLES_DIR");
    }
    for path in &paths {
        let run = |arguments: &[&str]| {
            let mut command = std::process::Command::new(env!("CARGO_BIN_EXE_rvt-info"));
            let output = command.arg(path).args(arguments).output().expect("run");
            let errors = String::from_utf8_lossy(&output.stderr).into_owned();
            assert!(output.status.success(), "{}: {errors}", path.display());
            assert_eq!(errors, "", "{}", path.display());
            String::from_utf8(output.stdout).expect("UTF-8")
        };
        let info: Value = serde_json::from_str(&run(&["--json"])).expect("JSON");
        meets_the_schemas(&info);
        let names = |key: &str| -> Vec<Value> {
            let types = info[key].as_array().expect("types");
            types.iter().map(|t| t["name"].clone()).collect()
        };
        assert_eq!(names("family_type_records"), names("family_types"));
        assert!(run(&[]).contains("Family types (from the family's records)"));
    }
}

fn meets_the_schemas(info: &Value) {
    use crate::json_schema_contracts::{load_schema, validate};
    validate(&load_schema("summary.schema.json"), info).expect("summary schema");
    let mut saved = load_schema("decoded-elements.schema.json");
    saved["$ref"] = json!("#/$defs/savedParameter");
    for family_type in info["family_type_records"].as_array().expect("types") {
        for value in family_type["parameters"].as_array().expect("parameters") {
            validate(&saved, value).unwrap_or_else(|e| panic!("saved parameter schema: {e}"));
        }
    }
}

#[test]
fn revit_2020_families_equal_partatom() {
    let Some(dir) = std::env::var_os("RVT_FAMILY_BLEND_DIR") else {
        eprintln!("skip: RVT_FAMILY_BLEND_DIR unset");
        return;
    };
    let dir = Path::new(&dir);
    for (name, values) in BLEND_FAMILIES {
        let path = dir.join(name);
        if !path.exists() {
            eprintln!("skip: {name} absent");
            continue;
        }
        assert_eq!(compare_with_partatom(&path), values, "{name}");
    }
}

fn definition(parameter_id: i64, storage_type: &str, caption: &str, unit_type: i64) -> Definition {
    Definition {
        parameter_id,
        source_object: 0,
        definition_class: "ParamDefValue".into(),
        owner_class: "ParamElemFamily".into(),
        caption: caption.into(),
        type_id: None,
        spec_type_id: None,
        group_type_id: None,
        spec_evidence: "",
        unit_type_id: None,
        unit_format_fields: None,
        unit_resolution: String::new(),
        shared_guid: None,
        is_shared: None,
        storage_type: Some(storage_type.into()),
        storage_evidence: "",
        definition_fields: Fv::from_value(&json!({ "m_unitType": unit_type })),
        owner_fields: BTreeMap::new(),
    }
}

fn read_table(
    table: &Value,
    definitions: Vec<Definition>,
    targets: &BTreeMap<i64, Target>,
) -> anyhow::Result<Vec<FamilyType>> {
    let definitions = definitions.into_iter().map(|d| (d.parameter_id, d));
    types(
        7,
        &Fv::from_value(table),
        table.get("own").map(Fv::from_value).as_ref(),
        &definitions.collect(),
        targets,
    )
}

#[test]
fn a_type_table_is_read_by_name_and_a_malformed_one_is_refused() {
    let none = BTreeMap::new();
    let slot = |id: i64, value: f64| json!({ "m_paramId": { "m_id": id }, "m_value": value });
    let entry =
        |name: &str, slots: &[Value]| json!({ "name": name, "params": { "m_params": slots } });
    let defined = || {
        vec![
            definition(20, "Double", "Width", 0),
            definition(21, "Double", "Load", 5),
        ]
    };
    let slots = [slot(20, 10.0), slot(21, 2.0), slot(-1_001_300, 1.0)];
    let table = |index: i64, names: &[&str]| {
        let pairs: Vec<_> = names.iter().map(|name| entry(name, &slots)).collect();
        json!({ "m_idx": index, "m_pairs": pairs })
    };

    // The blank entry is a copy of the saved type where there are named ones.
    let read = read_table(&table(1, &["A", "B", " "]), defined(), &none).unwrap();
    let named: Vec<_> = read
        .iter()
        .map(|t| (t.name.as_deref(), t.current))
        .collect();
    assert_eq!(named, [(Some("A"), false), (Some("B"), true)]);
    let [width, load] = &read[0].parameters[..] else {
        panic!("{:?}", read[0].parameters);
    };
    assert_eq!(width.name.as_deref(), Some("Width"));
    assert!((width.si_value.unwrap() - 3.048).abs() < 1e-12);
    assert_eq!(width.display_value.as_deref(), Some("3.048 m"));
    // Only unit type 0 is known to be a length.
    assert_eq!((load.si_value, load.si_unit), (None, None));
    assert_eq!(read[0].unresolved_parameter_ids, [-1_001_300]);
    // Alone, it is the family's one type.
    let read = read_table(&table(0, &[" "]), defined(), &none).unwrap();
    assert_eq!((read[0].name.as_deref(), read[0].current), (None, true));
    // With no entry at all, the family's own slots are its one type's.
    let own = json!({ "m_idx": -1, "m_pairs": [], "own": { "m_params": slots } });
    let read = read_table(&own, defined(), &none).unwrap();
    assert_eq!((read[0].name.as_deref(), read[0].current), (None, true));
    assert_eq!(read[0].parameters.len(), 2);
    let read = read_table(&json!({ "m_pairs": [] }), defined(), &none).unwrap();
    assert!(read.is_empty());
    // An index outside the table names no type.
    for index in [-1, 9, i64::MAX] {
        let read = read_table(&table(index, &["A", "B"]), defined(), &none).unwrap();
        assert!(read.iter().all(|t| !t.current), "index {index}");
    }

    for malformed in [
        json!({}),
        json!({ "m_pairs": 3 }),
        json!({ "m_pairs": [{ "params": { "m_params": [] } }] }),
        json!({ "m_pairs": [{ "name": "A" }] }),
        json!({ "m_pairs": [entry("A", &[json!({ "m_value": 1.0 })])] }),
    ] {
        let read = read_table(&malformed, defined(), &none);
        assert!(read.is_err(), "{malformed}");
    }
}

/// One long name saved once and taken by many slots would grow a small file
/// to gigabytes of text.
#[test]
fn a_name_repeated_past_the_text_budget_is_refused() {
    let targets = |length: usize| {
        let name = "x".repeat(length);
        BTreeMap::from([(5, Target { name, family: None })])
    };
    let slot = json!({ "m_paramId": { "m_id": 20 }, "m_elemId": { "m_id": 5 } });
    let table = json!({
        "m_idx": 0,
        "m_pairs": [{ "name": "A", "params": { "m_params": vec![slot; 1_000] } }],
    });
    let read = |length: usize| {
        let defined = vec![definition(20, "ElementId", "Finish", 0)];
        read_table(&table, defined, &targets(length))
    };
    let types = read(40).unwrap();
    assert_eq!(types[0].parameters.len(), 1_000);
    assert_eq!(
        types[0].parameters[0].target_name.as_ref().unwrap().len(),
        40
    );
    let error = read(1_000_000).unwrap_err().to_string();
    assert!(error.contains("text budget"), "{error}");
}

/// Where one record is read as the family's own, another that did not decode
/// is told and the one read is kept.
#[test]
fn an_unread_family_record_beside_the_one_read_is_a_warning() {
    let nested = BTreeSet::from([2, 4]);
    let unread = BTreeMap::from([(3, "bad".to_string()), (4, "nested".to_string())]);
    let read = own_family(vec![(1, "own"), (2, "nested")], &nested, &unread);
    let (family, warnings) = read.unwrap().expect("the one record");
    assert_eq!(family, "own");
    assert_eq!(warnings, ["Family record 3 not read: bad"]);

    let none = BTreeMap::new();
    for candidates in [vec![], vec![(1, "a"), (5, "b")]] {
        let error = own_family(candidates.clone(), &nested, &unread).unwrap_err();
        assert_eq!(error.to_string(), "Family record 3 not read: bad");
        assert!(own_family(candidates, &nested, &none).unwrap().is_none());
    }
}

/// Type names count toward the text budget, with or without parameters.
#[test]
fn type_names_past_the_text_budget_are_refused() {
    let table = |count: usize| {
        let name = "x".repeat(1 << 20);
        let pair = || {
            let slots = Fv::from_value(&json!({ "m_params": [] }));
            Fv::from_pairs([("name", Fv::from(name.as_str())), ("params", slots)])
        };
        let pairs = Fv::Array((0..count).map(|_| pair()).collect());
        Fv::from_pairs([("m_idx", Fv::from_value(&json!(0))), ("m_pairs", pairs)])
    };
    let read = |count| types(7, &table(count), None, &BTreeMap::new(), &BTreeMap::new());
    assert_eq!(read(2).unwrap().len(), 2);
    let error = read(257).unwrap_err().to_string();
    assert!(error.contains("text budget"), "{error}");
}

/// A family's increment table opens with its template's increments: they
/// store nothing, count no episode and forward to the first stored one, and
/// one's greatest episode can be below the row before it.
#[test]
fn template_increments_are_accepted_only_where_they_forward_alike() {
    let schema = crate::increment_routing::increment_schema();
    // Each row: greatest episode, total episodes, stored elements, versions.
    let read = |rows: &[&[i32]]| {
        let mut table = vec![rows.len() as i32];
        table.extend(rows.iter().copied().flatten());
        let mut bytes = 15_u16.to_le_bytes().to_vec();
        for word in table.iter().chain(&table) {
            bytes.extend(word.to_le_bytes());
        }
        bytes.extend([0; 8]); // Empty permutation and stream terminator.
        storage_increments(&bytes, &schema)
    };
    let stored: &[i32] = &[9, 10, 6, 0];
    let rows = read(&[
        &[4, 0, 0, 1, 3, 0],
        &[7, 0, 0, 1, 3, 0],
        &[6, 0, 0, 1, 3, 0],
        stored,
    ])
    .unwrap();
    for episode in 0..=9 {
        let routed = route_episode(episode, &rows, &BTreeSet::from([3]));
        assert_eq!(routed.unwrap(), 3, "episode {episode}");
    }
    let refused: [&[&[i32]]; 4] = [
        // The row below its predecessor forwards elsewhere.
        &[&[7, 0, 0, 1, 3, 0], &[6, 0, 0, 1, 2, 0], stored, stored],
        // It stores elements of its own.
        &[&[7, 0, 0, 1, 2, 0], &[6, 7, 5, 0], stored],
        // Its predecessor does.
        &[&[7, 8, 5, 0], &[6, 0, 0, 1, 2, 0], stored],
        // A greatest episode below -1.
        &[&[-2, 0, 0, 1, 1, 0], stored],
    ];
    for rows in refused {
        let error = read(rows).unwrap_err().to_string();
        assert!(error.contains("invalid increment episode range"), "{error}");
    }
}

/// The values compared on each public Revit 2020 family. The second prints its
/// lengths in feet and inches, so only its types are compared.
const BLEND_FAMILIES: [(&str, usize); 2] = [
    ("test__System__FamilyDocument__familyDocumentTests.rfa", 21),
    ("Column_Square_Tollerance.rfa", 0),
];
