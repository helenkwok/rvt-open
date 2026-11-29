//! Every saved face on a `HermiteSurf` in Autodesk's public basic sample project meshes, on
//! each release from 2014 to 2027: 16 faces in the 2014 save and 8 in each later one, all
//! refused as an unsupported surface before. Each face's vertices are finite, and where it
//! shares an edge with another face on a `HermiteSurf`, the two surfaces put the edge's saved
//! points within 1e-9 ft of each other.
//!
//! Runs against `RVT_AUTODESK_SAMPLES_DIR` (`<year>/rac_basic_sample_project.rvt`, from the
//! download host, see `research/autodesk-sample-projects.tsv`); a release whose file is
//! absent is skipped.

use rvt::RevitFile;
use rvt::research::graph_value::Fv;
use rvt::research::native_document::{FRAMED_RELEASES, Options, extract_graphs};
use rvt::research::native_parameters::ObjectGraph;
use rvt::research::native_parametric_surface::ParametricSurface;
use rvt::research::native_saved_mesh::{face, pointer};
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

/// A saved identifier, bare or inside `m_id` / `m_id64`.
fn identifier(v: &Fv) -> Option<i64> {
    v.as_i64().or_else(|| {
        ["m_id", "m_id64"]
            .iter()
            .find_map(|k| v.get(*k).and_then(identifier))
    })
}

/// Every saved-graphics graph of the file, the symbols its instances name included.
fn saved_graphs(file: &mut RevitFile) -> Vec<ObjectGraph> {
    let mut options = Options {
        max_graph_values: 1_000_000,
        max_graph_objects: 1_000_000,
        channels: BTreeSet::from([103]),
        releases: FRAMED_RELEASES,
        ..Default::default()
    };
    let mut graphs = BTreeMap::new();
    let mut attempted = BTreeSet::new();
    extract_graphs(file, &options, |r| {
        attempted.insert(r.identity.element_id);
        if let Some(g) = r.graph {
            graphs.insert(r.identity.element_id, g);
        }
        Ok(())
    })
    .expect("saved graphics");
    loop {
        let wanted: BTreeSet<u64> = graphs
            .values()
            .flat_map(|g: &ObjectGraph| &g.objects)
            .filter(|o| o.class_name == "InstanceInfo")
            .filter_map(|o| identifier(&o.fields["m_symbolId"]))
            .filter_map(|id| u64::try_from(id).ok())
            .filter(|id| *id > 0 && !attempted.contains(id))
            .collect();
        if wanted.is_empty() {
            break;
        }
        attempted.extend(&wanted);
        options.selected_ids = wanted;
        extract_graphs(file, &options, |r| {
            if let Some(g) = r.graph {
                graphs.insert(r.identity.element_id, g);
            }
            Ok(())
        })
        .expect("symbol graphics");
    }
    graphs.into_values().collect()
}

/// The `HermiteSurf` under face `fi`, if that is its surface.
fn hermite(g: &ObjectGraph, fi: usize) -> Option<ParametricSurface> {
    let si = pointer(g, fi, g.objects[fi].fields.get("m_pSurf")?).ok()??;
    if g.objects[si].class_name != "HermiteSurf" {
        return None;
    }
    Some(ParametricSurface::read(g, si).expect("HermiteSurf reads"))
}

fn uv(v: &Fv) -> [f64; 2] {
    let a = v.as_array().expect("edge point");
    [a[0].as_f64().unwrap(), a[1].as_f64().unwrap()]
}

#[test]
fn every_hermite_face_of_the_basic_sample_meshes() {
    let Some(dir) = std::env::var_os("RVT_AUTODESK_SAMPLES_DIR").map(PathBuf::from) else {
        eprintln!("skipping: RVT_AUTODESK_SAMPLES_DIR is not set");
        return;
    };
    for year in 2014..=2027 {
        let path = dir.join(format!("{year}/rac_basic_sample_project.rvt"));
        if !path.exists() {
            eprintln!("skipping: {} absent", path.display());
            continue;
        }
        let mut file = RevitFile::open(&path).expect("open");
        let mut faces = 0;
        for g in saved_graphs(&mut file) {
            for fi in (0..g.objects.len()).filter(|&i| g.objects[i].class_name == "Face") {
                let Some(surface) = hermite(&g, fi) else {
                    continue;
                };
                faces += 1;
                let mesh = face(&g, fi)
                    .unwrap_or_else(|e| panic!("{year}: face {fi}: {e:#}"))
                    .expect("a bounded face");
                assert!(!mesh.triangles.is_empty());
                assert!(mesh.vertices.iter().flatten().all(|x| x.is_finite()));
                // edges shared with another HermiteSurf face land on the same points
                for (ei, e) in g.objects.iter().enumerate() {
                    if e.class_name != "Edge" {
                        continue;
                    }
                    let owners: Vec<_> = e.fields["m_pFace"]
                        .as_array()
                        .expect("edge faces")
                        .iter()
                        .map(|p| pointer(&g, ei, p).ok().flatten())
                        .collect();
                    let Some(side) = owners.iter().position(|o| *o == Some(fi)) else {
                        continue;
                    };
                    let Some(other) = owners[1 - side].filter(|o| *o != fi) else {
                        continue;
                    };
                    let Some(neighbour) = hermite(&g, other) else {
                        continue;
                    };
                    let mut points: Vec<&Fv> = e.fields["m_firstAndLastEdgePnts"]
                        .as_array()
                        .expect("edge ends")
                        .iter()
                        .collect();
                    points.extend(e.fields["m_interiorEdgePnts"].as_array().expect("points"));
                    for p in points {
                        let (a, b) = (uv(&p["uv"][side]), uv(&p["uv"][1 - side]));
                        let (x, y) = (
                            surface.evaluate(a[0], a[1]).expect("on the face"),
                            neighbour.evaluate(b[0], b[1]).expect("on the neighbour"),
                        );
                        let d = (0..3).map(|k| (x[k] - y[k]).powi(2)).sum::<f64>().sqrt();
                        assert!(d < 1e-9, "{year}: face {fi} leaves face {other} by {d} ft");
                    }
                }
            }
        }
        assert_eq!(faces, if year == 2014 { 16 } else { 8 }, "{year}");
        println!("{year}: {faces} HermiteSurf faces meshed");
    }
}
