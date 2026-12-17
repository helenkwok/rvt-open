//! Each stair run record of a Revit file: the stair it names, the class of
//! the run cell its graph holds and, for a sketched run, its path, as text
//! lines for the stair scorers in `tools/re` (`stair_shapes_vs_ifc.py`,
//! `stair_runs_vs_ifc.py`, `sketched_paths_vs_ifc.py`).
//!
//! ```text
//! cargo run --example stair_runs -- model.rvt > runs.txt
//! ```
//!
//! Lines:
//!
//! ```text
//! run <id> stair <m_stairsId|-> cells <class,...|none> segments <n|->
//! sketched-path <run id> <i> GLine from <x,y,z> to <x,y,z>   (feet)
//! sketched-path <run id> <i> <class>                          (any other curve)
//! sketched-path <run id> <i> unresolved
//! refused-run <id> <diagnostic>                              (graph not decoded)
//! runs <n> decoded <n> refused <n>
//! ```
//!
//! A run's cell class is its style (`StairsStraightRunCell`,
//! `StairsSpiralRunCell`, `StairsSketchedRunCell`, `StairsWinderRunCell`); a
//! sketched run's path is its cell's `m_oPathSegments`, each resolved to its
//! graph object, and a `GLine`'s end points come from its origin, direction
//! and parameter range. Nothing is interpreted here.

use rvt::RevitFile;
use rvt::research::graph_value::Fv;
use rvt::research::native_document::{Options, extract_graphs};
use rvt::research::native_saved_mesh::pointer;

fn triple(fields: &Fv, name: &str) -> Option<[f64; 3]> {
    let values: Vec<f64> = fields
        .get(name)?
        .as_array()?
        .iter()
        .filter_map(Fv::as_f64)
        .collect();
    <[f64; 3]>::try_from(values).ok()
}

fn main() -> anyhow::Result<()> {
    let path = std::env::args()
        .nth(1)
        .ok_or_else(|| anyhow::anyhow!("usage: stair_runs MODEL.rvt"))?;
    let mut rf = RevitFile::open(&path)?;
    let options = Options {
        selected_classes: ["StairsRun".to_string()].into(),
        ..Options::default()
    };
    let (mut count, mut refused) = (0usize, 0usize);
    extract_graphs(&mut rf, &options, |record| {
        if record.class_name.as_deref() != Some("StairsRun") {
            return Ok(());
        }
        count += 1;
        let id = record.identity.element_id;
        let Some(graph) = record.graph.as_ref() else {
            refused += 1;
            println!(
                "refused-run {id} {}",
                record.diagnostic.as_deref().unwrap_or("no graph")
            );
            return Ok(());
        };
        let stair = graph
            .objects
            .first()
            .and_then(|root| root.fields.get("m_stairsId"))
            .and_then(|v| v.get("m_id")?.get("m_id64")?.as_i64())
            .map_or_else(|| "-".to_string(), |s| s.to_string());
        let cells: Vec<(usize, &str)> = graph
            .objects
            .iter()
            .enumerate()
            .filter(|(_, o)| o.class_name.ends_with("RunCell"))
            .map(|(i, o)| (i, o.class_name.as_str()))
            .collect();
        let sketched = match cells.as_slice() {
            [(index, "StairsSketchedRunCell")] => Some(*index),
            _ => None,
        };
        let segments = sketched
            .and_then(|index| graph.objects[index].fields.get("m_oPathSegments"))
            .and_then(Fv::as_array)
            .unwrap_or(&[]);
        let names: Vec<&str> = cells.iter().map(|(_, c)| *c).collect();
        println!(
            "run {id} stair {stair} cells {} segments {}",
            if names.is_empty() {
                "none".to_string()
            } else {
                names.join(",")
            },
            sketched.map_or_else(|| "-".to_string(), |_| segments.len().to_string())
        );
        let Some(cell) = sketched else {
            return Ok(());
        };
        for (i, segment) in segments.iter().enumerate() {
            let Ok(Some(target)) = pointer(graph, cell, segment) else {
                println!("sketched-path {id} {i} unresolved");
                continue;
            };
            let curve = &graph.objects[target];
            let range = curve
                .fields
                .get("m_endParams")
                .and_then(Fv::as_array)
                .map(|values| values.iter().filter_map(Fv::as_f64).collect::<Vec<_>>());
            match (
                triple(&curve.fields, "m_origin"),
                triple(&curve.fields, "m_dirVec"),
                range.as_deref(),
            ) {
                (Some(o), Some(d), Some(&[t0, t1])) if curve.class_name == "GLine" => {
                    let at = |t: f64| {
                        format!(
                            "{:.4},{:.4},{:.4}",
                            o[0] + d[0] * t,
                            o[1] + d[1] * t,
                            o[2] + d[2] * t
                        )
                    };
                    println!("sketched-path {id} {i} GLine from {} to {}", at(t0), at(t1));
                }
                _ => println!("sketched-path {id} {i} {}", curve.class_name),
            }
        }
        Ok(())
    })?;
    println!("runs {count} decoded {} refused {refused}", count - refused);
    Ok(())
}
