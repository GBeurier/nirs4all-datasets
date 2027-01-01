// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! `n4ds` — a thin CLI over the acquisition core. It reads the distributable
//! `catalog/index.json` and resolves / fetches / verifies a dataset, printing JSON.
//! It doubles as the cross-binding parity oracle (every binding must agree with it).

mod analysis;
use nirs4all_datasets_core::browser::browser_catalog;
use nirs4all_datasets_core::originals::{originals, OriginalOptions};
use nirs4all_datasets_core::selection;
use nirs4all_datasets_core::table::TableOptions;
use nirs4all_datasets_core::RetrieveOptions;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use nirs4all_datasets_core::fetch::FetchOptions;
use nirs4all_datasets_core::model::{Index, Resolved};
use nirs4all_datasets_core::prepare::PrepareOptions;
use nirs4all_datasets_core::retrieve::{RetrievalRoute, RetrieveRequest};
use nirs4all_datasets_core::{fetch, prepare_raw, resolve, verify_cached, UreqClient};

#[derive(Parser)]
#[command(
    name = "n4ds",
    version,
    about = "Resolve / fetch / verify nirs4all-datasets from catalog/index.json"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// List public records with per-source original preparation capabilities.
    Catalog,
    /// Show a dataset's sources, views, partitions and versions.
    Info { id: String },
    /// Inspect a source preparation plan, including required local inputs and hashes.
    OriginPlan {
        id: String,
        #[arg(long, value_name = "NAME|#N")]
        source: Option<String>,
    },
    /// List the names, sizes and digests needed to open one local standardized source.
    StandardPlan {
        id: String,
        #[arg(long, value_name = "NAME|#N")]
        source: Option<String>,
    },
    /// Retrieve original files under the public access policy, without preparing them.
    Originals {
        id: String,
        #[arg(long)]
        path: Option<PathBuf>,
        #[arg(long)]
        cache_dir: Option<String>,
        #[arg(long)]
        max_total_bytes: Option<u64>,
        #[arg(long)]
        timeout_secs: Option<u64>,
    },
    /// Prepare originals or verified local tables as CSV, IO specification and provenance.
    #[command(visible_alias = "export")]
    Get {
        id: String,
        /// Source name or numbered entry from info.
        #[arg(long, value_name = "NAME|#N")]
        source: Option<String>,
        /// View name or numbered entry from info.
        #[arg(long, value_name = "NAME|#N")]
        view: Option<String>,
        /// Partition name or numbered entry from info.
        #[arg(long, value_name = "NAME|#N")]
        partition: Option<String>,
        /// Dataset version name or numbered entry from info.
        #[arg(long = "version", value_name = "NAME|#N")]
        revision: Option<String>,
        /// Use the selection recorded in an exported JSON lock.
        #[arg(long, value_name = "FILE")]
        locked: Option<PathBuf>,
        /// Use this file or directory offline. Never falls back to the network.
        #[arg(long)]
        path: Option<PathBuf>,
        /// A new output directory, defaulting to ./<id>.
        #[arg(long)]
        out: Option<PathBuf>,
        #[arg(long, default_value="csv", value_parser=["csv"])]
        format: String,
        #[arg(long)]
        cache_dir: Option<String>,
        #[arg(long)]
        max_total_bytes: Option<u64>,
        #[arg(long)]
        timeout_secs: Option<u64>,
    },
    /// Produce a local intrinsic report through nirs4all-io and Preflight.
    Qualify {
        #[arg(long)]
        spec: PathBuf,
        #[arg(long, default_value = "n4pf")]
        preflight: PathBuf,
        #[arg(long)]
        methods_library: Option<PathBuf>,
        /// Label a known synthetic fixture explicitly.
        #[arg(long)]
        synthetic: bool,
        /// Write a new qualification card retaining Preflight statuses and provenance.
        #[arg(long)]
        card_out: Option<PathBuf>,
    },
    /// Execute a user-selected JSON pipeline via Core on a prepared IO dataset.
    Run {
        #[arg(long)]
        spec: PathBuf,
        #[arg(long)]
        recipe: PathBuf,
        #[arg(long)]
        run_id: String,
        #[arg(long, default_value = "nirs4all-core-archive")]
        core: PathBuf,
        #[arg(long)]
        methods_library: Option<PathBuf>,
        #[arg(long)]
        random_state: Option<u64>,
    },
    /// Print a dataset's resolved descriptor+download contract (JSON).
    Resolve {
        /// Path to catalog/index.json.
        #[arg(long)]
        index: PathBuf,
        /// Dataset id.
        id: String,
    },
    /// Download + verify a dataset into the cache and print the fetch status (JSON).
    Fetch {
        /// Path to catalog/index.json.
        #[arg(long)]
        index: PathBuf,
        /// Dataset id.
        id: String,
        /// Cache root (defaults to the OS cache dir).
        #[arg(long)]
        cache_dir: Option<String>,
        /// Dataverse token for a private/anonymized dataset.
        #[arg(long)]
        token: Option<String>,
        /// Override the Dataverse instance.
        #[arg(long)]
        instance: Option<String>,
    },
    /// Re-verify an already-cached dataset directory offline and print the report (JSON).
    Verify {
        /// Path to catalog/index.json.
        #[arg(long)]
        index: PathBuf,
        /// Dataset id.
        id: String,
        /// The cached dataset directory (`<cache>/<id>`).
        #[arg(long)]
        dir: PathBuf,
    },
    /// Prepare already-retrieved raw resources with the Rust reader stack.
    PrepareRaw {
        /// Path to catalog/index.json.
        #[arg(long)]
        index: PathBuf,
        /// Dataset id.
        id: String,
        /// Specific retrieval route id. Defaults to the first open raw route.
        #[arg(long)]
        route_id: Option<String>,
        /// Cache root (defaults to the OS cache dir).
        #[arg(long)]
        cache_dir: Option<String>,
    },
}

fn load_index(path: &PathBuf) -> Result<Index, String> {
    let text =
        std::fs::read_to_string(path).map_err(|e| format!("read {}: {e}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("parse index: {e}"))
}

fn default_output_dir(id: &str) -> Result<PathBuf, String> {
    if id.is_empty()
        || !id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
    {
        return Err(
            "The dataset ID must be a safe directory name to use the default output path".into(),
        );
    }
    Ok(Path::new(".").join(id))
}

fn plan_source(id: &str, source: Option<String>) -> Result<String, String> {
    selection::resolve(
        id,
        &selection::Selection {
            source,
            ..Default::default()
        },
    )
    .map_err(|error| error.to_string())?
    .source
    .ok_or_else(|| "Missing source".to_owned())
}

fn run() -> Result<(String, ExitCode), String> {
    let mut exit_code = ExitCode::SUCCESS;
    let output = match Cli::parse().command {
        Command::Catalog => Ok(browser_catalog().to_string()),
        Command::Info { id } => selection::info(&id)
            .map(|value| format!("{value:#}"))
            .map_err(|error| error.to_string()),
        Command::OriginPlan { id, source } => {
            let source = plan_source(&id, source)?;
            nirs4all_datasets_core::browser::resolve_browser_plan(&id, &source)
                .map(|value| value.to_string())
                .map_err(|error| error.to_string())
        }
        Command::StandardPlan { id, source } => {
            let source = plan_source(&id, source)?;
            nirs4all_datasets_core::standard::plan(&id, &source)
                .map(|value| value.to_string())
                .map_err(|error| error.to_string())
        }
        Command::Originals {
            id,
            path,
            cache_dir,
            max_total_bytes,
            timeout_secs,
        } => {
            let client = UreqClient::new(timeout_secs.unwrap_or(300));
            let result = originals(
                &id,
                &OriginalOptions {
                    path,
                    retrieval: RetrieveOptions {
                        cache_dir,
                        max_total_bytes,
                        timeout_secs,
                    },
                },
                &client,
            )
            .map_err(|e| e.to_string())?;
            let report = serde_json::to_string(&result).map_err(|e| e.to_string())?;
            if !result.ok {
                return Err(report);
            }
            Ok(report)
        }
        Command::Get {
            id,
            source,
            view,
            partition,
            revision,
            locked,
            path,
            out,
            cache_dir,
            max_total_bytes,
            timeout_secs,
            ..
        } => {
            let output_dir = match out {
                Some(out) => out,
                None => default_output_dir(&id)?,
            };
            let client = UreqClient::new(timeout_secs.unwrap_or(300));
            let opts = TableOptions {
                source_id: source,
                version: revision,
                view,
                partition,
                locked,
                path,
                output_dir,
                retrieval: RetrieveOptions {
                    cache_dir,
                    max_total_bytes,
                    timeout_secs,
                },
            };
            nirs4all_datasets_core::table::export_table(&id, &opts, &client)
                .map(|v| v.to_string())
                .map_err(|e| e.to_string())
        }
        Command::Qualify {
            spec,
            preflight,
            methods_library,
            synthetic,
            card_out,
        } => analysis::qualify(
            &spec,
            &preflight,
            methods_library,
            synthetic,
            card_out.as_deref(),
        )
        .map_err(|e| e.to_string()),
        Command::Run {
            spec,
            recipe,
            run_id,
            core,
            methods_library,
            random_state,
        } => analysis::run(
            &spec,
            &recipe,
            &run_id,
            &core,
            methods_library,
            random_state,
        )
        .map_err(|e| e.to_string()),
        Command::Resolve { index, id } => {
            let index = load_index(&index)?;
            let resolved = resolve(&index, &id).map_err(|e| e.to_string())?;
            serde_json::to_string_pretty(&resolved).map_err(|e| e.to_string())
        }
        Command::Fetch {
            index,
            id,
            cache_dir,
            token,
            instance,
        } => {
            let index = load_index(&index)?;
            let resolved = resolve(&index, &id).map_err(|e| e.to_string())?;
            let opts = FetchOptions {
                cache_dir,
                token,
                instance,
                timeout_secs: None,
            };
            let client = UreqClient::default();
            let result = fetch(&resolved, &opts, &client).map_err(|e| e.to_string())?;
            serde_json::to_string_pretty(&result).map_err(|e| e.to_string())
        }
        Command::Verify { index, id, dir } => {
            let index = load_index(&index)?;
            let resolved: Resolved = resolve(&index, &id).map_err(|e| e.to_string())?;
            let report = verify_cached(&resolved, &dir).map_err(|e| e.to_string())?;
            if !report.ok {
                exit_code = ExitCode::FAILURE;
            }
            serde_json::to_string_pretty(&report).map_err(|e| e.to_string())
        }
        Command::PrepareRaw {
            index,
            id,
            route_id,
            cache_dir,
        } => {
            let index = load_index(&index)?;
            let resolved = resolve(&index, &id).map_err(|e| e.to_string())?;
            let route = select_route(&resolved, route_id.as_deref())?;
            let request = RetrieveRequest {
                dataset_id: id,
                route,
            };
            let result =
                prepare_raw(&request, &PrepareOptions { cache_dir }).map_err(|e| e.to_string())?;
            if !result.ok {
                exit_code = ExitCode::FAILURE;
            }
            serde_json::to_string_pretty(&result).map_err(|e| e.to_string())
        }
    }?;
    Ok((output, exit_code))
}

fn select_route(resolved: &Resolved, route_id: Option<&str>) -> Result<RetrievalRoute, String> {
    let routes = resolved
        .retrieval
        .get("routes")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(|| "resolved contract has no retrieval.routes array".to_string())?;
    let mut candidates = routes
        .iter()
        .filter_map(|value| serde_json::from_value::<RetrievalRoute>(value.clone()).ok())
        .filter(|route| {
            route.method == "raw_retrieve"
                && route.access != "manual"
                && route_id.map(|id| route.id == id).unwrap_or(true)
        })
        .collect::<Vec<_>>();
    candidates.sort_by_key(|route| {
        resolved
            .retrieval
            .get("routes")
            .and_then(serde_json::Value::as_array)
            .and_then(|arr| {
                arr.iter().position(|value| {
                    value.get("id").and_then(serde_json::Value::as_str) == Some(&route.id)
                })
            })
            .unwrap_or(usize::MAX)
    });
    candidates.into_iter().next().ok_or_else(|| match route_id {
        Some(id) => format!("raw retrieval route {id:?} is not available"),
        None => "no open raw retrieval route is available".to_string(),
    })
}

fn main() -> ExitCode {
    match run() {
        Ok((out, exit_code)) => {
            println!("{out}");
            exit_code
        }
        Err(e) => {
            eprintln!("n4ds: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn info_and_get_accept_an_id_without_explicit_selectors() {
        assert!(matches!(
            Cli::try_parse_from(["n4ds", "info", "example"]).unwrap().command,
            Command::Info { id } if id == "example"
        ));
        let command = Cli::try_parse_from(["n4ds", "get", "example"])
            .unwrap()
            .command;
        assert!(matches!(
            command,
            Command::Get {
                source: None,
                view: None,
                partition: None,
                revision: None,
                locked: None,
                out: None,
                format,
                ..
            } if format == "csv"
        ));
    }

    #[test]
    fn get_preserves_selector_spellings_and_accepts_only_csv() {
        let command = Cli::try_parse_from([
            "n4ds",
            "get",
            "example",
            "--source",
            "#1",
            "--view",
            "a named view",
            "--partition",
            "test",
            "--version",
            "#2",
            "--locked",
            "local.lock.json",
        ])
        .unwrap()
        .command;
        let Command::Get {
            source,
            view,
            partition,
            revision,
            locked,
            ..
        } = command
        else {
            panic!("expected get command");
        };
        assert_eq!(source.as_deref(), Some("#1"));
        assert_eq!(view.as_deref(), Some("a named view"));
        assert_eq!(partition.as_deref(), Some("test"));
        assert_eq!(revision.as_deref(), Some("#2"));
        assert_eq!(locked.as_deref(), Some(Path::new("local.lock.json")));
        assert!(Cli::try_parse_from(["n4ds", "get", "example", "--format", "parquet"]).is_err());
    }

    #[test]
    fn default_output_uses_one_safe_sibling_component() {
        assert_eq!(
            default_output_dir("example_2-run").unwrap(),
            Path::new("./example_2-run")
        );
        for id in [
            "",
            ".",
            "..",
            "../escape",
            "/absolute",
            "a/b",
            r"a\b",
            "C:drive",
        ] {
            assert!(default_output_dir(id).is_err(), "{id:?}");
        }
    }
}
