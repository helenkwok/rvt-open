//! `rvt-elements` — dump production decoded elements / class counts.
//!
//! Mirrors the Python `RevitFile.decoded_elements()` /
//! `RevitFile.element_counts()` surfaces so CLI and Python share one
//! JSON contract (`docs/schemas/decoded-elements.schema.json`,
//! `docs/schemas/element-counts.schema.json`). With `--all` it lists every element saved in
//! the file instead (`docs/schemas/all-elements.schema.json`), also those decoded no further:
//! curtain grid lines, top rails, groups, views, types.

use clap::Parser;
use rvt::RevitFile;
use rvt::walker::WalkerLimits;
use std::collections::BTreeMap;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(
    name = "rvt-elements",
    version,
    about = "Dump production decoded elements or class counts as JSON",
    after_help = "Examples:\n  \
        rvt-elements model.rvt --counts\n  \
        rvt-elements model.rvt --all > every-element.json\n  \
        rvt-elements model.rvt --min-confidence 0.55 > elements.json"
)]
struct Cli {
    /// Path to a `.rvt` / `.rfa` / `.rte` / `.rft` file.
    file: PathBuf,

    /// Emit `{total, by_class}` instead of the full element list.
    #[arg(long)]
    counts: bool,

    /// List every element saved in the file, decoded further or not: its ElementId, `UniqueId`,
    /// class, level, phases, owner and design option. A class is the file's own name for it,
    /// such as `SWall` or `CurtainGridLine`. Revit 2015 to 2027.
    #[arg(long, conflicts_with_all = ["no_typed", "min_confidence", "progress"])]
    all: bool,

    /// Raise the stream and inflate limits for large models, as `rvt-ifc --large-model`
    /// does: streams up to 2 GiB, 8 GiB inflated.
    #[arg(long)]
    large_model: bool,

    /// Omit the `typed` projection (the typed view of the decoded classes) on each element.
    #[arg(long)]
    no_typed: bool,

    /// Hide elements whose provenance confidence is below this floor.
    /// Default keeps everything; pass `0.55` to match the
    /// viewer/export low-confidence filter.
    #[arg(long, default_value_t = 0.0)]
    min_confidence: f32,

    /// Print scan progress to stderr (`progress: <stage> <done>/<total>`).
    /// Useful on large project files where the walker runs for a while.
    #[arg(long)]
    progress: bool,
}

fn main() -> std::process::ExitCode {
    rvt::cli::exit_quietly_on_broken_pipe();
    match run(Cli::parse()) {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            std::process::ExitCode::from(1)
        }
    }
}

/// The `--all --counts` output, `docs/schemas/element-counts.schema.json`.
#[derive(serde::Serialize)]
struct ClassCounts<'a> {
    total: usize,
    by_class: BTreeMap<&'a str, usize>,
}

/// Every element saved in the file, or their counts by class.
fn list_all(rf: &mut RevitFile, cli: &Cli) -> anyhow::Result<()> {
    let read = rvt::elements::saved_elements_lossy(rf);
    let elements = read.value;
    for warning in &read.diagnostics.warnings {
        anyhow::ensure!(!elements.is_empty(), "{}", warning.message);
        eprintln!("warning: {}", warning.message);
    }
    if !read.diagnostics.failed_streams.is_empty() && !cli.large_model {
        eprintln!("  Re-run with --large-model to read them.");
    }
    let json = if cli.counts {
        let mut by_class = BTreeMap::new();
        for element in &elements {
            *by_class.entry(element.class_name.as_str()).or_insert(0) += 1;
        }
        serde_json::to_string_pretty(&ClassCounts {
            total: elements.len(),
            by_class,
        })?
    } else {
        serde_json::to_string_pretty(&elements)?
    };
    println!("{json}");
    Ok(())
}

fn run(cli: Cli) -> anyhow::Result<()> {
    let limits = rvt::cli::open_limits(None, None, cli.large_model);
    let mut rf = RevitFile::open_with_limits(&cli.file, limits)?;
    if cli.all {
        return list_all(&mut rf, &cli);
    }
    let control = if cli.progress {
        rvt::control::WalkerControl::new().with_progress(|event| {
            let total = event.total.map(|t| format!("/{t}")).unwrap_or_default();
            eprintln!("progress: {} {}{total}", event.stage.as_str(), event.done);
        })
    } else {
        rvt::control::WalkerControl::new()
    };
    // Shared with rvt-wasm's `elements_json`.
    let json = rvt::convert::elements_json(
        &mut rf,
        cli.min_confidence,
        !cli.no_typed,
        cli.counts,
        WalkerLimits::default(),
        &control,
    )?;
    println!("{json}");
    Ok(())
}
