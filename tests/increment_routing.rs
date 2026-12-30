//! The increment routing table that places each element's current record
//! (`native_index::route_episode`), given hand-made tables. Each compaction of
//! a project leaves an empty increment that redirects to a later one, so a
//! much-edited project routes some elements through a long chain of them; real
//! files drive the same walk through the exporter. Here: a chain longer than
//! any hop budget still routes, and tables that point backwards or past their
//! end, which no real file holds, are refused, so the walk always ends.

use rvt::research::native_index::{Increment, route_episode};
use std::collections::BTreeSet;

/// `empty` compacted increments, each redirecting to the next, then one that
/// stores `stored` elements. Row `i` holds episodes up to `i`.
fn chain(empty: usize, stored: u64) -> Vec<Increment> {
    let mut rows: Vec<Increment> = (0..empty)
        .map(|i| Increment {
            greatest_episode: i as i64,
            total_episodes: i as u64 + 1,
            stored_elements: 0,
            redirects: vec![(i as i64 + 1, 0)],
            episode_permutation: Vec::new(),
        })
        .collect();
    rows.push(Increment {
        greatest_episode: empty as i64,
        total_episodes: empty as u64 + 1,
        stored_elements: stored,
        redirects: Vec::new(),
        episode_permutation: Vec::new(),
    });
    rows
}

#[test]
fn a_long_compaction_chain_routes_to_its_stored_increment() {
    for empty in [0, 1, 128, 129, 130, 1_000] {
        let rows = chain(empty, 7);
        let present = BTreeSet::from([empty as u32]);
        for episode in [0, empty as u32 / 2, empty as u32] {
            assert_eq!(
                route_episode(episode, &rows, &present).unwrap(),
                empty as u32,
                "episode {episode} through {empty} empty increments"
            );
        }
    }
}

#[test]
fn a_table_that_points_backwards_or_past_its_end_is_refused() {
    // A redirect to itself, to an earlier row and past the table.
    for target in [5, 2, 11] {
        let mut rows = chain(10, 7);
        rows[5].redirects = vec![(target, 0)];
        let present = BTreeSet::from([10]);
        assert!(
            route_episode(5, &rows, &present).is_err(),
            "target {target}"
        );
    }
    // The increment the chain ends at is not in the file.
    let rows = chain(200, 7);
    assert!(route_episode(0, &rows, &BTreeSet::new()).is_err());
    // An episode past every increment's range.
    assert!(route_episode(201, &rows, &BTreeSet::from([200])).is_err());
}

/// Minimal Formats/Latest definitions for the two tables and their rows.
/// Read the binary fields through the same decoder as a saved project.
pub(crate) fn increment_schema() -> rvt::research::schema_registry::Registry {
    let mut bytes = Vec::new();
    let mut class = |name: &str, fields: &[(&str, u32, Option<u16>)]| {
        bytes.extend([0; 2]);
        bytes.extend((name.len() as u16).to_le_bytes());
        bytes.extend(name.as_bytes());
        bytes.extend([0; 6]); // No parent, version zero.
        bytes.extend((fields.len() as u32).to_le_bytes());
        for (name, descriptor, tag) in fields {
            bytes.extend((name.len() as u32).to_le_bytes());
            bytes.extend(name.as_bytes());
            bytes.extend(descriptor.to_le_bytes());
            if let Some(tag) = tag {
                bytes.extend(tag.to_le_bytes());
            }
        }
        bytes.extend([0; 4]);
    };
    class("Episode", &[("m_id", 4, None)]);
    class(
        "Version",
        &[
            ("m_causedByIncrementNumber", 4, None),
            ("m_totalElements", 4, None),
        ],
    );
    class(
        "Increment",
        &[
            ("m_greatest", 14, Some(12)),
            ("m_totalEpisodes", 4, None),
            ("m_totalElements", 4, None),
            ("m_incrementVersions", 0x500e, Some(13)),
        ],
    );
    class(
        "DocumentIncrementTable",
        &[
            ("m_increments", 0x500e, Some(14)),
            ("m_localIncrements", 0x500e, Some(14)),
            ("m_permutation", 0x5004, None),
        ],
    );
    bytes.extend([0; 8]);
    rvt::research::schema_registry::parse(&bytes).unwrap()
}

#[test]
fn a_compacted_local_save_routes_only_matching_stored_rows_to_partition_zero() {
    use rvt::research::native_index::{storage_increments, storage_increments_for_partitions};

    let schema = increment_schema();
    // Two central rows, each with greatest episode, total episodes,
    // stored elements and a count of zero versions.
    let central = [2, 1, 2, 3, 0, 4, 5, 2, 0];
    let table = |local: &[i32]| {
        let mut bytes = 15_u16.to_le_bytes().to_vec();
        for word in central.iter().chain(local) {
            bytes.extend(word.to_le_bytes());
        }
        bytes.extend([0; 8]); // Empty permutation and stream terminator.
        bytes
    };
    let zero = String::from("Partitions/0");
    let other = String::from("Partitions/1");
    let read = |local: &[i32], names: &[String]| {
        storage_increments_for_partitions(&table(local), &schema, names)
    };
    let both = [zero.clone(), other.clone()];
    assert_eq!(read(&central, &both).unwrap().len(), 2);
    let matching = storage_increments(&table(&central), &schema).unwrap();
    assert_eq!(matching.len(), 2);
    for local in [&[1, 4, 5, 5, 0][..], &[1, 4, 5, 5, 1, -1, 5]] {
        // The row alone cannot establish which copy is current.
        assert!(storage_increments(&table(local), &schema).is_err());
        assert!(read(local, &both).is_err());
        assert!(read(local, std::slice::from_ref(&other)).is_err());
        let rows = read(local, std::slice::from_ref(&zero)).unwrap();
        assert_eq!(rows.len(), 1);
        for episode in 0..=4 {
            assert_eq!(
                route_episode(episode, &rows, &BTreeSet::from([0])).unwrap(),
                0
            );
        }
    }
    for local in [
        &[1, 3, 5, 5, 0][..],         // Different greatest episode.
        &[1, 4, 6, 5, 0],             // Different episode count.
        &[1, 4, 5, 0, 0],             // Nothing stored.
        &[1, 4, 5, 5, 1, 1, 5],       // Redirect.
        &[1, 4, 5, 5, 1, -1, 3],      // Inconsistent version count.
        &[2, 1, 2, 1, 0, 4, 5, 4, 0], // Two different local rows.
    ] {
        let error = read(local, std::slice::from_ref(&zero)).unwrap_err();
        assert_eq!(
            error.to_string(),
            "global/local increment routing tables differ"
        );
    }
}
