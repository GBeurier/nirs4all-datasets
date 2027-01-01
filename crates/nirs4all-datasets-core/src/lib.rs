// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Dataset-acquisition core for the **nirs4all-datasets** reference bank.
//!
//! Acquisition, identity-preserving table projection and verified local delivery.
//! Formats owns instrument decoders. IO owns materialization. The CLI delegates
//! scientific execution to Preflight and Core.
//!
//! Native operations include the following.
//!
//! 1. [`resolve`] reads the distributable `catalog/index.json` (the cross-language
//!    download contract) and returns a [`Resolved`] dataset — tier, the Dataverse
//!    instance / DOI / pinned `dataset_version`, the per-file list
//!    (`name`, `relpath`, `sha256`, `size`, `file_id`, `directory_label`), and the
//!    origin sources, plus the tier-sanitized descriptor that non-Python hosts use
//!    to inspect sources, variables, ids, splits, and retrieval policy.
//! 2. [`fetch`] downloads each canonical file from its pinned origin (the personal
//!    Dataverse by `file_id`, else an OPEN canonical origin on Zenodo / figshare /
//!    Dataverse), streaming with an **incremental SHA-256** and an atomic write into
//!    a pooch-style OS cache. A Dataverse token travels only in the
//!    `X-Dataverse-key` header and is **never replayed onto a signed-storage
//!    redirect** (the redirect is followed without it).
//! 3. [`verify_cached`] re-checks an already-cached directory offline.
//!
//! All network I/O goes through the [`HttpClient`] trait, so the resolvers and the
//! fetch orchestration are unit-tested against an injected fake client exactly as the
//! Python tests inject a fake `requests.Session` — no network in the test suite.
//!
//! The C ABI (`crates/nirs4all-datasets-capi`) and every language binding are thin
//! JSON-on-the-wire wrappers over [`resolve`], [`fetch`], and [`verify_cached`].

// Always available (pure, portable — these compile on wasm32-unknown-unknown too).
#[cfg(feature = "browser")]
pub mod browser;
#[cfg(feature = "browser")]
mod csv_origin;
#[cfg(feature = "browser")]
mod curated_sources;
#[cfg(feature = "browser")]
mod delegates;
#[cfg(feature = "browser")]
mod dryad_origin;
pub mod error;
#[cfg(feature = "browser")]
mod group_origin;
pub mod hash;
pub mod http;
#[cfg(feature = "browser")]
mod mat_public;
#[cfg(feature = "browser")]
mod measured_agronomy;
#[cfg(feature = "browser")]
mod measured_biff;
#[cfg(feature = "browser")]
mod measured_crops;
#[cfg(feature = "browser")]
mod measured_dairy;
#[cfg(feature = "browser")]
mod measured_ecology;
#[cfg(feature = "browser")]
mod measured_enoki;
#[cfg(feature = "browser")]
mod measured_environment;
#[cfg(feature = "browser")]
mod measured_field;
#[cfg(feature = "browser")]
mod measured_figshare;
#[cfg(feature = "browser")]
mod measured_food;
#[cfg(feature = "browser")]
mod measured_grains;
#[cfg(feature = "browser")]
mod measured_growth;
#[cfg(feature = "browser")]
mod measured_harvest;
#[cfg(feature = "browser")]
mod measured_imaging;
#[cfg(feature = "browser")]
mod measured_instruments;
#[cfg(feature = "browser")]
mod measured_lab;
#[cfg(feature = "browser")]
mod measured_lab_extra;
#[cfg(feature = "browser")]
mod measured_laser;
#[cfg(feature = "browser")]
mod measured_materials;
#[cfg(feature = "browser")]
mod measured_minerals;
#[cfg(feature = "browser")]
mod measured_mixtures;
#[cfg(feature = "browser")]
mod measured_optics;
#[cfg(feature = "browser")]
mod measured_opus;
#[cfg(feature = "browser")]
mod measured_postharvest;
#[cfg(feature = "browser")]
mod measured_produce;
#[cfg(feature = "browser")]
mod measured_products;
#[cfg(feature = "browser")]
mod measured_raman;
#[cfg(feature = "browser")]
mod measured_recovery;
#[cfg(feature = "browser")]
mod measured_scans;
#[cfg(feature = "browser")]
mod measured_scene;
#[cfg(feature = "browser")]
mod measured_series;
#[cfg(feature = "browser")]
mod measured_simple;
#[cfg(feature = "browser")]
mod measured_tomato;
#[cfg(feature = "browser")]
mod measured_wave4;
#[cfg(feature = "browser")]
mod measured_wave5;
#[cfg(feature = "browser")]
mod mendeley_origin;
pub mod model;
#[cfg(feature = "browser")]
mod other_origin;
#[cfg(feature = "browser")]
pub use other_origin::{project_ftir_plastics, project_potato_manitoba_v3};
pub mod resolve;
#[cfg(feature = "browser")]
mod rod_origin;
#[cfg(feature = "browser")]
pub mod selection;
#[cfg(feature = "browser")]
pub mod standard;

// The native surface: filesystem cache + downloading + offline verify. Gated behind
// `net` (default) so `--no-default-features` yields a pure resolve core for WASM.
#[cfg(feature = "net")]
pub mod cache;
#[cfg(feature = "net")]
mod download;
#[cfg(feature = "net")]
pub mod fetch;
#[cfg(feature = "net")]
pub mod origins;
#[cfg(feature = "prepare")]
pub mod prepare;
#[cfg(feature = "net")]
pub mod retrieve;
#[cfg(feature = "net")]
pub mod verify;

pub use error::{Error, Result};
pub use http::{HttpClient, HttpResponse};
pub use model::{DataverseRef, FileContract, Index, IndexEntry, Origin, Resolved, Tier};
pub use resolve::{resolve, resolve_json};

/// The catalog index-schema version this core reads (`catalog/index.json` `"schema"`).
pub const INDEX_SCHEMA: &str = "1.0";

#[cfg(feature = "net")]
pub use fetch::{fetch, FetchOptions, FetchResult, FileStatus};
#[cfg(feature = "net")]
pub use http::UreqClient;
#[cfg(feature = "prepare")]
pub use prepare::{prepare_raw, PrepareOptions, PrepareResult, PreparedDataset, PreparedResource};
#[cfg(feature = "net")]
pub use retrieve::{
    retrieve_raw, ResourceStatus, RetrievalResource, RetrievalRoute, RetrievalSelector,
    RetrievalUnpack, RetrieveOptions, RetrieveRequest, RetrieveResult,
};
#[cfg(feature = "net")]
pub use verify::{verify_cached, VerifyEntry, VerifyResult};

#[cfg(all(feature = "browser", feature = "net"))]
pub mod table;

#[cfg(feature = "browser")]
mod workbook;

#[cfg(all(feature = "browser", feature = "net"))]
pub mod originals;
