//! Views, sheets and the viewports placed on them are read from the native
//! records, and every placed viewport names a sheet and a view the catalog
//! holds.
//!
//! Runs against `RVT_NORDIC_LCA_DIR`'s as-built office, which has 21 placed
//! viewports on 18 sheets: three on one sheet, two on another. The same
//! viewports, with the same sheets, views and offsets, are the ones
//! `plan_views::read` (what `rvt-sheet` draws) reads. Skips when the model is
//! absent. What is checked is the catalog's own consistency and those counts,
//! not a comparison with Revit.

use rvt::RevitFile;
use rvt::research::views::{ViewCatalog, ViewKind};
use std::path::PathBuf;

fn office() -> Option<PathBuf> {
    let Some(dir) = std::env::var_os("RVT_NORDIC_LCA_DIR").map(PathBuf::from) else {
        eprintln!("skipping: RVT_NORDIC_LCA_DIR is not set");
        return None;
    };
    let path = dir.join("ARK_NordicLCA_Office_Concrete_As-Built.rvt");
    if !path.exists() {
        eprintln!("skipping: {} is absent", path.display());
        return None;
    }
    Some(path)
}

#[test]
fn office_views_sheets_and_viewports_are_read() {
    let Some(path) = office() else {
        return;
    };
    let mut file = RevitFile::open(&path).expect("open the office");
    let catalog = ViewCatalog::read(&mut file).expect("read views");
    eprintln!(
        "views {} sheets {} viewports {}",
        catalog.views.len(),
        catalog.sheets.len(),
        catalog.viewports.len()
    );

    let placed: Vec<_> = catalog
        .viewports
        .iter()
        .filter(|viewport| viewport.sheet_id.is_some())
        .collect();
    assert_eq!(placed.len(), 21, "the office's 21 placed viewports");
    // The sheets those viewports are on, not every sheet record: a sheet
    // with no viewport is still a sheet.
    let sheets_with_viewports = catalog
        .sheets
        .iter()
        .filter(|sheet| catalog.viewports_on(sheet.id).next().is_some())
        .count();
    assert_eq!(
        sheets_with_viewports, 18,
        "the office's 18 sheets with placed viewports"
    );
    assert!(catalog.sheets.len() >= sheets_with_viewports);
    assert!(
        catalog
            .views
            .iter()
            .any(|view| view.kind == ViewKind::ThreeD),
        "the office has 3D views"
    );
    for viewport in placed {
        let sheet = viewport.sheet_id.expect("placed");
        let view = viewport.view_id.expect("a placed viewport names its view");
        assert!(catalog.sheet(sheet).is_some(), "sheet {sheet} is read");
        assert!(catalog.view(view).is_some(), "view {view} is read");
        assert!(
            catalog
                .viewports_on(sheet)
                .any(|candidate| candidate.id == viewport.id),
            "the sheet lists its viewport"
        );
        assert_eq!(
            viewport.center,
            viewport
                .crop
                .and_then(|crop| viewport.on_sheet(crop.center())),
            "viewport {} centre is where its crop's middle lands",
            viewport.id
        );
        if let Some(center) = viewport.center {
            assert!(
                center.iter().all(|coordinate| coordinate.is_finite()),
                "viewport {} centre is finite",
                viewport.id
            );
        }
    }
    // A sheet lists exactly the viewports placed on it, not its own internal one.
    for sheet in &catalog.sheets {
        let mut ids: Vec<u64> = catalog.viewports_on(sheet.id).map(|v| v.id).collect();
        ids.sort_unstable();
        assert_eq!(sheet.viewport_ids, ids, "sheet {}", sheet.id);
    }
    // Every sheet has a number. Not every one has a name: the office's sheet
    // O-00 (1336117) reads with no name on all six of its files, and whether
    // Revit shows a name there is not checked.
    for sheet in &catalog.sheets {
        assert!(!sheet.number.is_empty(), "sheet {} has a number", sheet.id);
    }
    let cameras = catalog
        .views
        .iter()
        .filter(|view| {
            view.viewer
                .as_ref()
                .and_then(|viewer| viewer.camera)
                .is_some()
        })
        .count();
    let targets = catalog
        .views
        .iter()
        .filter(|view| {
            view.viewer
                .as_ref()
                .and_then(|viewer| viewer.camera)
                .is_some_and(|camera| camera.target.is_some())
        })
        .count();
    eprintln!("3D cameras {cameras}, targets on the looking axis {targets}");
    assert!(cameras > 0, "the office has a 3D camera");

    // What a sheet printer reads: every placed view has its viewer's frame,
    // every placed viewport's type names its title family, and each of the
    // 51 sheets carries the office's project parameters (138 values). The
    // office sets no revision on a sheet.
    let placed: Vec<_> = catalog
        .viewports
        .iter()
        .filter(|viewport| viewport.sheet_id.is_some())
        .collect();
    let framed = placed
        .iter()
        .filter(|viewport| {
            viewport
                .view_id
                .and_then(|id| catalog.view(id))
                .and_then(|view| view.viewer.as_ref())
                .is_some_and(|viewer| viewer.frame.is_some())
        })
        .count();
    assert_eq!(framed, 21, "every placed view's frame");
    assert_eq!(
        placed
            .iter()
            .filter(|viewport| viewport.title_family.is_some())
            .count(),
        21,
        "every placed viewport's title family"
    );
    assert_eq!(
        catalog
            .sheets
            .iter()
            .map(|sheet| sheet.parameters.len())
            .sum::<usize>(),
        138,
        "the sheets' project parameters"
    );
    assert!(
        catalog
            .sheets
            .iter()
            .all(|sheet| !sheet.parameters.is_empty())
    );
    assert!(
        catalog
            .sheets
            .iter()
            .all(|sheet| sheet.revision_ids.is_empty())
    );
    // A crop box keeps each side's own flag: on the office 23 crop boxes have
    // a side that does not bound the view. Twelve are sections with no near
    // bound (three of them bounded only at the far clip), and eleven plans
    // and 3D views are bounded in neither depth.
    let partial = catalog
        .views
        .iter()
        .filter_map(|view| view.viewer.as_ref()?.crop)
        .filter(|crop| {
            let a = crop.active;
            !(a.x_min && a.x_max && a.y_min && a.y_max && a.z_min && a.z_max)
        })
        .count();
    assert_eq!(partial, 23, "crop boxes with an inactive side");
}

#[test]
fn the_same_file_gives_the_same_catalog_twice() {
    let Some(path) = office() else {
        return;
    };
    let read = || {
        let mut file = RevitFile::open(&path).expect("open the office");
        ViewCatalog::read(&mut file).expect("read views")
    };
    let first = read();
    let second = read();
    assert_eq!(first.views.len(), second.views.len());
    assert_eq!(first.sheets.len(), second.sheets.len());
    assert_eq!(first.viewports.len(), second.viewports.len());
    for (a, b) in first.viewports.iter().zip(&second.viewports) {
        assert_eq!(a.id, b.id);
        assert_eq!(a.center, b.center);
    }
}

#[test]
fn placed_viewports_match_what_the_sheet_drawing_reads() {
    let Some(path) = office() else {
        return;
    };
    let mut file = RevitFile::open(&path).expect("open the office");
    let catalog = ViewCatalog::read(&mut file).expect("read views");
    let mut file = RevitFile::open(&path).expect("open the office");
    let facts = rvt::plan_views::read(&mut file).expect("read plan views");
    let placed: Vec<_> = catalog
        .viewports
        .iter()
        .filter(|viewport| viewport.sheet_id.is_some())
        .collect();
    assert_eq!(placed.len(), facts.viewports.len());
    for viewport in placed {
        let drawn = facts
            .viewports
            .iter()
            .find(|drawn| drawn.id == viewport.id as i64)
            .unwrap_or_else(|| panic!("viewport {} is drawn", viewport.id));
        assert_eq!(Some(drawn.sheet as u64), viewport.sheet_id);
        assert_eq!(Some(drawn.view as u64), viewport.view_id);
        let offset = viewport.offset.expect("a placed viewport's offset");
        assert_eq!([offset[0], offset[1]], drawn.offset);
    }
    // Every sheet the catalog reads is one the sheet drawing reads, with the
    // same number and name (the drawing also reads three the catalog does not).
    for sheet in &catalog.sheets {
        let drawn = facts
            .sheets
            .iter()
            .find(|drawn| drawn.id == sheet.id as i64)
            .unwrap_or_else(|| panic!("sheet {} is drawn", sheet.id));
        assert_eq!((&drawn.number, &drawn.name), (&sheet.number, &sheet.name));
    }
}
