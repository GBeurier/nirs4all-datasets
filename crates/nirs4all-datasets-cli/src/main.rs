// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! `n4ds` — a thin CLI over the acquisition core. It reads the distributable
//! `catalog/index.json` and resolves / fetches / verifies a dataset, printing JSON.
//! It doubles as the cross-binding parity oracle (every binding must agree with it).

mod analysis;
use nirs4all_datasets_core::browser::browser_catalog;
use nirs4all_datasets_core::originals::{originals, OriginalOptions};
use nirs4all_datasets_core::table::{export_table, TableOptions};
use nirs4all_datasets_core::RetrieveOptions;
use std::path::PathBuf;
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
    /// Inspect a source preparation plan, including required local inputs and hashes.
    OriginPlan {
        id: String,
        #[arg(long, default_value = "X")]
        source: String,
    },
    /// List the names, sizes and digests needed to open one local standardized source.
    StandardPlan {
        id: String,
        #[arg(long, default_value = "X")]
        source: String,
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
        #[arg(long, default_value = "X")]
        source: String,
        /// Use this file or directory offline. Never falls back to the network.
        #[arg(long)]
        path: Option<PathBuf>,
        /// A new output directory.
        #[arg(long)]
        out: PathBuf,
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

fn run() -> Result<String, String> {
    match Cli::parse().command {
        Command::Catalog => Ok(browser_catalog().to_string()),
        Command::OriginPlan { id, source } => {
            nirs4all_datasets_core::browser::resolve_browser_plan(&id, &source)
                .map(|value| value.to_string())
                .map_err(|error| error.to_string())
        }
        Command::StandardPlan { id, source } => {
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
            path,
            out,
            cache_dir,
            max_total_bytes,
            timeout_secs,
            ..
        } => {
            let client = UreqClient::new(timeout_secs.unwrap_or(300));
            let opts = TableOptions {
                source_id: source,
                path,
                output_dir: out,
                retrieval: RetrieveOptions {
                    cache_dir,
                    max_total_bytes,
                    timeout_secs,
                },
            };
            export_table(&id, &opts, &client)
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
            serde_json::to_string_pretty(&result).map_err(|e| e.to_string())
        }
    }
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
        Ok(out) => {
            println!("{out}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("n4ds: {e}");
            ExitCode::FAILURE
        }
    }
}
