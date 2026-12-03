//! Example: the cross-release tag-drift table.
//!
//! Reads every class of each file's `Formats/Latest` with the schema grammar
//! ([`rvt::RevitFile::schema_classes`]), where a class's serialization tag is
//! its definition ordinal, and pivots the releases into one table: one row
//! per class name, one column per Revit release, each cell that release's tag
//! (`0x%04x`) or blank where its schema does not define the class.
//!
//! ```text
//! cargo run --release --example tag_drift -- FILE... > docs/data/tag-drift-2016-2026.csv
//! cargo run --release --example tag_drift -- --svg docs/data/tag-drift-heatmap.svg FILE... > /dev/null
//! ```
//!
//! Give one file per release. A release whose schema does not parse to its
//! end is refused (exit 1) rather than written as a partial column. A name
//! defined more than once keeps its first tag. A name holding a comma or a
//! quote (a C++ template) is quoted as RFC 4180 says. With `--svg OUT`, the
//! [`SVG_ROWS`] classes defined earliest are also drawn as a heatmap, each cell
//! coloured by how far its tag moved from the class's first release.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

/// Rows the heatmap draws.
const SVG_ROWS: usize = 150;

fn main() -> rvt::Result<()> {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let svg = match args.iter().position(|a| a == "--svg") {
        Some(i) if i + 1 < args.len() => {
            let out = args.remove(i + 1);
            args.remove(i);
            Some(out)
        }
        _ => None,
    };
    if args.is_empty() {
        eprintln!("usage: tag_drift [--svg OUT.svg] FILE...");
        std::process::exit(2);
    }
    let mut columns: BTreeMap<u32, BTreeMap<String, u16>> = BTreeMap::new();
    let mut refused = false;
    for path in &args {
        let mut rf = rvt::RevitFile::open(path)?;
        let version = rf.basic_file_info()?.version;
        let schema = rf.schema_classes()?;
        let mut tags = BTreeMap::new();
        for class in &schema.classes {
            tags.entry(class.name.clone()).or_insert(class.tag);
        }
        eprintln!(
            "Revit {version}: {} classes, {} names, stopped {:?}",
            schema.classes.len(),
            tags.len(),
            schema.stopped
        );
        if schema.stopped.is_some() {
            refused = true;
        } else if columns.insert(version, tags).is_some() {
            eprintln!("Revit {version} given twice; the later file is kept");
        }
    }
    if refused {
        eprintln!("refused: a schema did not parse to its end");
        std::process::exit(1);
    }
    let names: Vec<&String> = columns
        .values()
        .flat_map(BTreeMap::keys)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let years: Vec<String> = columns.keys().map(u32::to_string).collect();
    println!("class_name,{}", years.join(","));
    for name in &names {
        let cells: Vec<String> = columns
            .values()
            .map(|tags| {
                tags.get(*name)
                    .map_or_else(String::new, |t| format!("0x{t:04x}"))
            })
            .collect();
        let quoted = if name.contains([',', '"']) {
            format!("\"{}\"", name.replace('"', "\"\""))
        } else {
            (*name).clone()
        };
        println!("{quoted},{}", cells.join(","));
    }
    if let Some(out) = svg {
        let rows: Vec<Vec<Option<u16>>> = names
            .iter()
            .map(|n| columns.values().map(|t| t.get(*n).copied()).collect())
            .collect();
        let mut order: Vec<usize> = (0..rows.len()).collect();
        order.sort_by_key(|&i| (rows[i].iter().flatten().min().copied(), i));
        order.truncate(SVG_ROWS);
        let picked: Vec<(&str, &[Option<u16>])> = order
            .iter()
            .map(|&i| (names[i].as_str(), rows[i].as_slice()))
            .collect();
        std::fs::write(&out, heatmap(&years, &picked, names.len()))?;
    }
    Ok(())
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// Draws `rows` (name, tag per release) as an SVG heatmap.
fn heatmap(years: &[String], rows: &[(&str, &[Option<u16>])], total: usize) -> String {
    const LABEL_W: usize = 300;
    const CELL_W: usize = 34;
    const ROW_H: usize = 12;
    const TOP: usize = 48;
    let width = LABEL_W + CELL_W * years.len() + 12;
    let legend_y = TOP + ROW_H * rows.len() + 14;
    let legend = [
        ("#2d8040", "tag unchanged from the class's first release"),
        ("#8c7a38", "moved fewer than 10 positions"),
        ("#b05b32", "moved 10 to 24 positions"),
        ("#b83030", "moved 25 positions or more"),
        ("#3a3a3a", "class not in that release's schema"),
    ];
    let height = legend_y + 16 * legend.len() + 8;
    let mut s = String::new();
    let _ = writeln!(
        s,
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {width} {height}" font-family="-apple-system,Segoe UI,sans-serif" font-size="10">"#
    );
    let _ = writeln!(s, r##"<rect width="100%" height="100%" fill="#121212"/>"##);
    let _ = writeln!(
        s,
        r##"<text x="12" y="18" font-size="13" font-weight="600" fill="#e8e8e8">Revit class tags across releases ({}-{})</text>"##,
        years.first().map_or("", String::as_str),
        years.last().map_or("", String::as_str)
    );
    let _ = writeln!(
        s,
        r##"<text x="12" y="32" fill="#9a9a9a">the {} classes defined earliest, of {total}; a tag is the class's definition ordinal</text>"##,
        rows.len()
    );
    for (c, y) in years.iter().enumerate() {
        let _ = writeln!(
            s,
            r##"<text x="{}" y="44" text-anchor="middle" fill="#a8a8a8">{y}</text>"##,
            LABEL_W + c * CELL_W + CELL_W / 2
        );
    }
    for (r, (name, tags)) in rows.iter().enumerate() {
        let y = TOP + r * ROW_H;
        let _ = writeln!(
            s,
            r##"<text x="12" y="{}" fill="#d0d0d0" font-size="9">{}</text>"##,
            y + 9,
            escape(name)
        );
        let first = tags.iter().flatten().next().copied();
        for (c, tag) in tags.iter().enumerate() {
            let fill = match (tag, first) {
                (Some(t), Some(f)) => match t.abs_diff(f) {
                    0 => "#2d8040",
                    1..=9 => "#8c7a38",
                    10..=24 => "#b05b32",
                    _ => "#b83030",
                },
                _ => "#3a3a3a",
            };
            let _ = writeln!(
                s,
                r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{fill}"/>"#,
                LABEL_W + c * CELL_W + 1,
                y + 1,
                CELL_W - 2,
                ROW_H - 2
            );
        }
    }
    for (i, (fill, text)) in legend.iter().enumerate() {
        let y = legend_y + i * 16;
        let _ = writeln!(
            s,
            r#"<rect x="12" y="{y}" width="10" height="10" fill="{fill}"/>"#
        );
        let _ = writeln!(
            s,
            r##"<text x="28" y="{}" fill="#c0c0c0" font-size="9">{text}</text>"##,
            y + 9
        );
    }
    s.push_str("</svg>\n");
    s
}
