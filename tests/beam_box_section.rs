//! A beam drawn along its line is drawn from its saved mesh where its record
//! box is more than five times as wide or deep as the mesh, or where its body
//! is a plain `SectionWidth` by `SectionDepth` rectangle that the mesh fills
//! less than 0.9 of, section for section (a joist, a hollow section, a channel
//! or an angle). No beam of Autodesk's public structural samples is that far
//! from its mesh (the Snowdon Towers structural model's beams reach 2.37 times
//! its width), so the beams the saved graphics move off their line are those
//! whose sections are not their rectangles: 197 of the 320 on the 2023 basic
//! structural sample and 546 of the 923 on Snowdon Towers' structural model.
//! Ten of the 546 are sloped beams whose record box is over twice as wide as
//! their closed mesh; drawn from it, all ten have the extents of Revit's own
//! export, which none had along its line.
//! Reads `RVT_REVIT_2023_DIR` and `RVT_REVIT_2024_DIR` (from the download
//! host, see `research/autodesk-sample-projects.tsv`); skips what is absent.

use rvt::RevitFile;
use rvt::ifc::{ExportOptions, SavedMeshChoice, run_export};
use std::path::PathBuf;

fn sample(variable: &str, name: &str) -> Option<PathBuf> {
    let Some(directory) = std::env::var_os(variable) else {
        eprintln!("skipping: {variable} is not set");
        return None;
    };
    let path = PathBuf::from(directory).join(name);
    if !path.is_file() {
        eprintln!("skipping: public sample {name} is unavailable");
        return None;
    }
    Some(path)
}

/// Beams drawn along their line, by the export's body sources.
fn beams_along_their_line(path: &PathBuf, saved_meshes: SavedMeshChoice) -> u64 {
    let mut file = RevitFile::open(path).expect("open public sample");
    let run = run_export(
        &mut file,
        &ExportOptions::default().with_saved_meshes(saved_meshes),
    )
    .expect("export public sample");
    assert!(run.unread.is_empty(), "public sample export is incomplete");
    serde_json::to_value(&run.diagnostics)
        .unwrap()
        .pointer("/exported/body_sources/partition_beam_axis")
        .and_then(serde_json::Value::as_u64)
        .unwrap_or(0)
}

fn assert_beams_leave_their_line(variable: &str, name: &str, without: u64, moved: u64) {
    let Some(path) = sample(variable, name) else {
        return;
    };
    assert_eq!(
        beams_along_their_line(&path, SavedMeshChoice::Off),
        without,
        "{name}: beams drawn along their line without the saved graphics"
    );
    assert_eq!(
        beams_along_their_line(&path, SavedMeshChoice::Default),
        without - moved,
        "{name}: beams whose sections are not their rectangles leave their line body, and no other"
    );
}

#[test]
fn structural_basic_2023_beams_leave_their_line_for_their_sections() {
    assert_beams_leave_their_line("RVT_REVIT_2023_DIR", "rstbasicsampleproject.rvt", 320, 197);
}

#[test]
fn snowdon_structural_beams_leave_their_line_for_their_sections() {
    assert_beams_leave_their_line(
        "RVT_REVIT_2024_DIR",
        "snowdon_towers_sample_structural.rvt",
        923,
        546,
    );
}
