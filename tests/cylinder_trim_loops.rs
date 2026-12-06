//! A cylinder face of two trim loops is drawn from the saved graphics.
//!
//! Real file: the BIM4LCA / Nordic LCA timber office as built,
//! `ARK_NordicLCA_Office_Timber_As-Built.rvt` (Revit 2024; VTT, Granlund, Gravicon,
//! Insinööritoimisto Kallinen; CC BY-SA 4.0,
//! <https://cris.vtt.fi/en/publications/bim-files-to-download/>), from
//! `RVT_NORDIC_LCA_DIR`. Skips when absent.
//!
//! The office holds 15 `Stay_Wall_Mounted_:VAR-1` grab bars whose round legs are cylinder
//! faces cut by two trim loops (a hole, or two regions). Each is drawn from its saved mesh
//! (about 7,700 triangles), not left as its record's box.
//!
//! The strip mesher those faces go through (`uv_strip_triangles`) is also checked on
//! synthetic loops in (u, v): several holes, cutouts that overlap (drawn as their union,
//! not by even-odd, which would fill the part they share) and crossings it cannot draw.

use crate::ramp_flight_volume::{body_volumes, parse};
use rvt::RevitFile;
use rvt::convert::{ConvertOptions, export};
use rvt::ifc::write_step;
use rvt::research::native_saved_mesh::uv_strip_triangles;
use std::path::PathBuf;

const BARS: [&str; 15] = [
    "1832498", "2633695", "2772001", "2794370", "3015342", "3073846", "3110114", "3112722",
    "3120733", "3121298", "3121314", "3481562", "3481576", "3481585", "3481600",
];

#[test]
fn office_timber_grab_bars_are_drawn_from_their_meshes() {
    const NAME: &str = "ARK_NordicLCA_Office_Timber_As-Built.rvt";
    let Some(dir) = std::env::var_os("RVT_NORDIC_LCA_DIR").map(PathBuf::from) else {
        eprintln!("skipping: RVT_NORDIC_LCA_DIR is not set");
        return;
    };
    let path = dir.join(NAME);
    if !path.exists() {
        eprintln!("skipping: {NAME} absent");
        return;
    }
    let mut rf = RevitFile::open(&path).expect("open");
    // Every body offered its saved mesh, as `rvt-ifc` does.
    let options = ConvertOptions {
        saved_meshes: true,
        ..ConvertOptions::default()
    };
    let result = export(&mut rf, &options).expect("export");
    let bars = body_volumes(
        &parse(&write_step(&result.model)),
        &["IFCFURNITURE"],
        &BARS,
        1.0,
    );
    assert_eq!(bars.len(), BARS.len(), "rvt-open's bars: {:?}", bars.keys());
    for (tag, body) in &bars {
        let mesh = body
            .mesh
            .as_ref()
            .unwrap_or_else(|| panic!("{tag}: a mesh"));
        eprintln!("{tag}: {} triangles", mesh.1.len());
        assert!(mesh.1.len() > 7_000, "{tag}: {} triangles", mesh.1.len());
    }
}

/// The area the strip mesher covers for `loops`, cut at every `step` in `u` up to `end`;
/// every triangle must be counter-clockwise in (u, v).
fn strip_area(loops: &[Vec<[f64; 2]>], step: f64, end: f64) -> anyhow::Result<f64> {
    let grid: Vec<f64> = (0..)
        .map(|i| f64::from(i) * step)
        .take_while(|u| *u <= end + 1e-12)
        .collect();
    let (uv, triangles) = uv_strip_triangles(loops, &grid, 10.)?;
    let mut area = 0.;
    for t in &triangles {
        let [a, b, c] = t.map(|i| uv[i as usize]);
        let twice = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
        assert!(twice > 0., "clockwise triangle {t:?}");
        area += twice / 2.;
    }
    Ok(area)
}

/// A rectangle in (u, v), its points in either turn.
fn rectangle([u0, v0]: [f64; 2], [u1, v1]: [f64; 2], reversed: bool) -> Vec<[f64; 2]> {
    let mut ring = vec![[u0, v0], [u1, v0], [u1, v1], [u0, v1]];
    if reversed {
        ring.reverse();
    }
    ring
}

#[test]
fn synthetic_a_boundary_with_three_separate_holes_is_covered_less_the_holes() {
    let loops = [
        rectangle([0., 0.], [4., 4.], false),
        rectangle([0.5, 0.5], [1.5, 1.], true),
        rectangle([2., 2.], [3., 2.5], false),
        rectangle([0.5, 3.], [3.5, 3.5], true),
    ];
    let area = strip_area(&loops, 0.25, 4.).unwrap();
    assert!((area - (16. - 0.5 - 0.5 - 1.5)).abs() < 1e-9, "area {area}");
}

#[test]
fn synthetic_overlapping_cutouts_are_cut_as_their_union() {
    // 5.1 less a union of 0.72 + 0.96 - 0.21; even-odd would fill the 0.21 they share
    // and leave 3.84.
    let outer = rectangle([0., 0.], [1.7, 3.], false);
    let first = rectangle([0.2, 0.3], [0.8, 1.5], true);
    let second = rectangle([0.5, 0.8], [1.3, 2.], true);
    let area = strip_area(&[outer.clone(), first.clone(), second], 0.125, 1.7).unwrap();
    assert!((area - 3.63).abs() < 1e-9, "area {area}");
    // Apart, the same first cutout and another are cut as before.
    let apart = rectangle([1., 1.6], [1.3, 2.1], true);
    let area = strip_area(&[outer, first, apart], 0.125, 1.7).unwrap();
    assert!((area - 4.23).abs() < 1e-9, "area {area}");
}

#[test]
fn synthetic_cutouts_that_overlap_where_no_single_strip_shows_it_are_cut_as_their_union() {
    // From u = 1.5 to 2.5 the second cutout lies inside the first in every strip, past
    // 2.5 beside it: 8 less a union of 2.4, where even-odd would leave 6.
    let outer = rectangle([0., 0.], [4., 2.], false);
    let first = rectangle([0.5, 0.5], [2.5, 1.5], true);
    let second = rectangle([1.5, 0.8], [3.5, 1.2], true);
    let area = strip_area(&[outer, first, second], 0.25, 4.).unwrap();
    assert!((area - 5.6).abs() < 1e-9, "area {area}");
}

#[test]
fn synthetic_crossings_with_no_union_to_draw_are_refused() {
    // A cutout across the boundary: with nothing round the two, which is the cutout is
    // not known.
    let outer = rectangle([0., 0.], [2., 2.], false);
    let across = rectangle([1.5, 0.5], [2.5, 1.5], true);
    let error = strip_area(&[outer, across], 0.25, 2.5).unwrap_err();
    assert_eq!(error.to_string(), "trim loops cross");
    // Two enclosed cutouts whose edges cross at u = 2, inside the strip from 1.8 to 2.1.
    let outer = rectangle([0., 0.], [4., 4.], false);
    let first = vec![[1., 3.], [3., 2.], [3., 1.], [1., 1.]];
    let second = vec![[1., 3.5], [3., 3.5], [3., 2.8], [1., 2.2]];
    let error = strip_area(&[outer, first, second], 0.3, 4.).unwrap_err();
    assert_eq!(error.to_string(), "trim loops cross inside a strip");
    // Two loops apart at both sides of the one strip but crossing at u = 0.5.
    let first = vec![[0., 0.], [1., 2.], [1., 3.], [0., 1.]];
    let second = vec![[0., 2.], [1., 0.], [1., 1.], [0., 3.]];
    let error = strip_area(&[first, second], 1., 1.).unwrap_err();
    assert_eq!(error.to_string(), "trim loops cross");
}

#[test]
fn synthetic_cutouts_whose_upper_edges_meet_at_a_strip_side_are_cut_as_their_union() {
    // The upper edges 2u and 3u meet at u = 0 and part after: no crossing inside the strip.
    let outer = vec![[-1., -1.], [2., -1.], [2., 4.], [-1., 4.]];
    let first = vec![[0., 0.], [1., 0.], [1., 2.]];
    let second = vec![[0., 0.], [1., 1.], [1., 3.]];
    let area = strip_area(&[outer, first, second], 1., 1.).unwrap();
    assert!((area - 13.5).abs() < 1e-9, "area {area}");
}

#[test]
fn synthetic_holes_that_share_only_a_tip_are_cut_separately() {
    // Both holes come to a point at (0, 0): no order there, and apart at u = 1.
    let outer = vec![[-1., -1.], [2., -1.], [2., 5.], [-1., 5.]];
    let first = vec![[0., 0.], [1., 1.], [1., 2.]];
    let second = vec![[0., 0.], [1., 3.], [1., 4.]];
    let area = strip_area(&[outer, first, second], 1., 1.).unwrap();
    assert!((area - 17.).abs() < 1e-9, "area {area}");
}

#[test]
fn synthetic_a_boundary_with_thousands_of_holes_in_a_row_is_within_the_crossing_budget() {
    // Strips where a hole has no span cost nothing to compare.
    let n = 2300;
    let end = f64::from(2 * n + 1);
    let mut loops = vec![rectangle([0., 0.], [end, 2.], false)];
    for k in 0..n {
        let u = f64::from(2 * k);
        loops.push(rectangle([u + 0.5, 0.5], [u + 1.5, 1.5], true));
    }
    let area = strip_area(&loops, end, end).unwrap();
    assert!(
        (area - (2. * end - f64::from(n))).abs() < 1e-6,
        "area {area}"
    );
}
