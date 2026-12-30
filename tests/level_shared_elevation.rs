//! a Level that is not a building storey may share a storey's
//! elevation without losing every Level.
//!
//! BIM4LCA / Nordic LCA `ARK_NordicLCA_Housing_Timber_BuildingPermit.rvt`
//! (Revit 2024; VTT, Granlund, Gravicon, Insinööritoimisto Kallinen; CC BY-SA
//! 4.0, <https://cris.vtt.fi/en/publications/bim-files-to-download/>) holds the
//! reference level `Bet 1-lattia` at `Level_01`'s 170.6037 ft. Revit's own IFC4
//! export of the file has eight storeys; the elevations below are its, in
//! metres.
//!
//! Runs against `RVT_NORDIC_LCA_DIR`, a folder holding the `.rvt`. Skips when
//! absent.
//!
//! Two building stories may share an elevation as well, and both stay storeys;
//! that check makes its own Levels and reads no file.

use rvt::RevitFile;
use rvt::ifc::{BuilderOptions, Storey, build_ifc_model, write_step};
use rvt::research::partition_element_records::{CONTAINER_NONE, PLACEMENT_KIND_INSTANCE};
use rvt::research::partition_level_records::{
    NameElevationBlock, PartitionLevelRecord, is_building_storey, levels_from_records_and_blocks,
    recovered_levels_are_a_storey_set,
};
use std::path::PathBuf;

const REVIT_STOREYS_M: [(&str, f64); 8] = [
    ("Sea level", 0.0),
    ("Foundations", 47.3),
    ("Basement", 49.07),
    ("Level_01", 52.0),
    ("Level_02", 55.144),
    ("Level_03", 58.458),
    ("Level_04", 61.772),
    ("Roof", 64.677),
];

#[test]
fn nordic_housing_timber_keeps_its_storeys() {
    const NAME: &str = "ARK_NordicLCA_Housing_Timber_BuildingPermit.rvt";
    let Some(dir) = std::env::var_os("RVT_NORDIC_LCA_DIR").map(PathBuf::from) else {
        eprintln!("skipping: RVT_NORDIC_LCA_DIR is not set");
        return;
    };
    let rvt = dir.join(NAME);
    if !rvt.exists() {
        eprintln!("skipping: {NAME} absent");
        return;
    }
    let mut rf = RevitFile::open(&rvt).expect("open");
    let storeys: Vec<(String, f64)> =
        rvt::research::partition_level_records::recover_partition_levels(&mut rf, 2024)
            .expect("levels")
            .into_iter()
            .filter(|level| level.building_story != Some(false))
            .map(|level| (level.name, level.elevation_feet * 0.3048))
            .collect();
    assert_eq!(
        storeys.len(),
        REVIT_STOREYS_M.len(),
        "storeys recovered: {storeys:?}"
    );
    for (name, metres) in REVIT_STOREYS_M {
        assert!(
            storeys
                .iter()
                .any(|(n, m)| n == name && (m - metres).abs() < 1e-3),
            "{name} at {metres} m not recovered: {storeys:?}"
        );
    }
}

#[test]
fn two_building_stories_at_one_elevation_are_both_storeys() {
    const LEVELS: [(u32, &str); 2] = [(311, "Level 1"), (694, "Level 1 Furniture")];
    let records = LEVELS.map(|(element_id, _)| PartitionLevelRecord {
        stream: "Partitions/0".into(),
        offset: 0,
        element_id,
        flags: 0,
        container: CONTAINER_NONE,
        placement_kind: PLACEMENT_KIND_INSTANCE,
    });
    let blocks = LEVELS.map(|(element_id, name)| NameElevationBlock {
        element_id,
        name: name.into(),
        elevation_feet: 0.0,
        building_story: Some(true),
        offset: 0,
    });

    let levels = levels_from_records_and_blocks(&records, blocks);
    assert!(
        recovered_levels_are_a_storey_set(&records, &levels),
        "two building stories at one elevation were refused: {levels:?}"
    );
    assert!(levels.iter().all(is_building_storey), "{levels:?}");

    let storeys = levels
        .into_iter()
        .map(|level| Storey {
            name: level.name,
            elevation_feet: level.elevation_feet,
        })
        .collect();
    let step = write_step(&build_ifc_model(
        &[],
        BuilderOptions {
            storeys,
            ..Default::default()
        },
    ));
    let written: Vec<&str> = step
        .lines()
        .filter(|line| line.contains("IFCBUILDINGSTOREY("))
        .collect();
    assert_eq!(written.len(), LEVELS.len(), "{written:?}");
    for (_, name) in LEVELS {
        assert!(
            written
                .iter()
                .any(|line| line.contains(&format!("'{name}'"))),
            "{name} not written: {written:?}"
        );
    }
}
