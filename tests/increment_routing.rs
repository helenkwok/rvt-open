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
