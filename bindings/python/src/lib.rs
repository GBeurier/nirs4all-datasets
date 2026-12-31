// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! pyo3 native module (`nirs4all_datasets._n4ds`) over the acquisition core.
//!
//! JSON-string in / JSON-string out — the idiomatic Python layer
//! (`_acquire.py` and `native.py`) parses to/from dicts. Errors map to the
//! Python exception the legacy `access.py` raised (`KeyError` for an unknown id,
//! `RuntimeError` for a missing token, `ValueError` for a not-fetchable contract).

use pyo3::exceptions::{PyKeyError, PyRuntimeError, PyValueError};
use pyo3::prelude::*;

use nirs4all_datasets_core::fetch::FetchOptions;
use nirs4all_datasets_core::model::Resolved;
use nirs4all_datasets_core::prepare::{prepare_raw as core_prepare_raw, PrepareOptions};
use nirs4all_datasets_core::retrieve::{RetrieveOptions, RetrieveRequest};
use nirs4all_datasets_core::table::{export_table as core_export_table, TableOptions};
use nirs4all_datasets_core::{
    fetch as core_fetch, resolve_json, retrieve_raw as core_retrieve_raw,
    verify_cached as core_verify, Error, UreqClient,
};

fn to_pyerr(err: Error) -> PyErr {
    match err {
        Error::UnknownDataset(_) => PyKeyError::new_err(err.to_string()),
        Error::TokenRequired(_) => PyRuntimeError::new_err(err.to_string()),
        Error::NotFetchable(_) | Error::InvalidArgument(_) | Error::Json(_) => {
            PyValueError::new_err(err.to_string())
        }
        _ => PyRuntimeError::new_err(err.to_string()),
    }
}

/// The ABI version of the underlying core.
#[pyfunction]
fn abi_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

/// Resolve a dataset id against an index JSON; return the resolved contract JSON.
#[pyfunction]
fn resolve(index_json: &str, dataset_id: &str) -> PyResult<String> {
    resolve_json(index_json, dataset_id).map_err(to_pyerr)
}

/// Download + verify a resolved dataset; return the fetch-status JSON. Releases the
/// GIL for the (blocking, network) duration.
#[pyfunction]
fn fetch(py: Python<'_>, resolved_json: &str, opts_json: &str) -> PyResult<String> {
    let resolved: Resolved =
        serde_json::from_str(resolved_json).map_err(|e| PyValueError::new_err(e.to_string()))?;
    let opts = FetchOptions::from_json(opts_json).map_err(to_pyerr)?;
    py.detach(|| {
        let client = UreqClient::new(opts.timeout_secs.unwrap_or(300));
        let result = core_fetch(&resolved, &opts, &client).map_err(to_pyerr)?;
        serde_json::to_string(&result).map_err(|e| PyRuntimeError::new_err(e.to_string()))
    })
}

/// Retrieve raw origin resources; return retrieval-status JSON. Releases the GIL for
/// the blocking network/filesystem work.
#[pyfunction]
fn retrieve_raw(py: Python<'_>, request_json: &str, opts_json: &str) -> PyResult<String> {
    let request: RetrieveRequest =
        serde_json::from_str(request_json).map_err(|e| PyValueError::new_err(e.to_string()))?;
    let opts = RetrieveOptions::from_json(opts_json).map_err(to_pyerr)?;
    py.detach(|| {
        let client = UreqClient::new(opts.timeout_secs.unwrap_or(300));
        let result = core_retrieve_raw(&request, &opts, &client).map_err(to_pyerr)?;
        serde_json::to_string(&result).map_err(|e| PyRuntimeError::new_err(e.to_string()))
    })
}

/// Prepare already-retrieved raw resources with the Rust reader stack.
#[pyfunction]
fn prepare_raw(py: Python<'_>, request_json: &str, opts_json: &str) -> PyResult<String> {
    let request: RetrieveRequest =
        serde_json::from_str(request_json).map_err(|e| PyValueError::new_err(e.to_string()))?;
    let opts = PrepareOptions::from_json(opts_json).map_err(to_pyerr)?;
    py.detach(|| {
        let result = core_prepare_raw(&request, &opts).map_err(to_pyerr)?;
        serde_json::to_string(&result).map_err(|e| PyRuntimeError::new_err(e.to_string()))
    })
}

/// Public origin metadata and per-source support for the shared table profile.
#[pyfunction]
fn browser_catalog(py: Python<'_>) -> PyResult<String> {
    py.detach(|| {
        let catalog = nirs4all_datasets_core::browser::browser_catalog();
        serde_json::to_string(&catalog).map_err(|e| PyRuntimeError::new_err(e.to_string()))
    })
}

/// Inspect named selectors offline, including only replayable partitions.
#[pyfunction]
fn dataset_info(dataset_id: &str) -> PyResult<String> {
    nirs4all_datasets_core::selection::info(dataset_id)
        .map(|v| v.to_string())
        .map_err(to_pyerr)
}

/// Acquire and prepare one original table. Return the paths to its CSV and sidecars.
#[pyfunction]
fn export_table(py: Python<'_>, dataset_id: &str, opts_json: &str) -> PyResult<String> {
    let opts: TableOptions =
        serde_json::from_str(opts_json).map_err(|e| PyValueError::new_err(e.to_string()))?;
    py.detach(|| {
        let client = UreqClient::new(opts.retrieval.timeout_secs.unwrap_or(300));
        let result = core_export_table(dataset_id, &opts, &client).map_err(to_pyerr)?;
        serde_json::to_string(&result).map_err(|e| PyRuntimeError::new_err(e.to_string()))
    })
}

/// Retrieve or check the original inventory without preparation.
#[pyfunction]
fn originals(py: Python<'_>, dataset_id: &str, opts_json: &str) -> PyResult<String> {
    use nirs4all_datasets_core::originals::{originals as core_originals, OriginalOptions};
    let opts: OriginalOptions =
        serde_json::from_str(opts_json).map_err(|e| PyValueError::new_err(e.to_string()))?;
    py.detach(|| {
        let client = UreqClient::new(opts.retrieval.timeout_secs.unwrap_or(300));
        let result = core_originals(dataset_id, &opts, &client).map_err(to_pyerr)?;
        serde_json::to_string(&result).map_err(|e| PyRuntimeError::new_err(e.to_string()))
    })
}

/// Read one original vendor file through the formats registry.
#[pyfunction]
fn format_open_path(py: Python<'_>, path: &str) -> PyResult<String> {
    py.detach(|| {
        let records =
            nirs4all_formats::open_path(path).map_err(|e| PyValueError::new_err(e.to_string()))?;
        serde_json::to_string(&records).map_err(|e| PyRuntimeError::new_err(e.to_string()))
    })
}

/// Read a named in-memory original vendor file through the formats registry.
#[pyfunction]
fn format_open_bytes(py: Python<'_>, name: &str, data: &[u8]) -> PyResult<String> {
    py.detach(|| {
        let records = nirs4all_formats::open_bytes(name, data)
            .map_err(|e| PyValueError::new_err(e.to_string()))?;
        serde_json::to_string(&records).map_err(|e| PyRuntimeError::new_err(e.to_string()))
    })
}

/// Offline re-verify of a cached dataset directory; return the report JSON.
#[pyfunction]
fn verify_cached(resolved_json: &str, dir: &str) -> PyResult<String> {
    let resolved: Resolved =
        serde_json::from_str(resolved_json).map_err(|e| PyValueError::new_err(e.to_string()))?;
    let report = core_verify(&resolved, std::path::Path::new(dir)).map_err(to_pyerr)?;
    serde_json::to_string(&report).map_err(|e| PyRuntimeError::new_err(e.to_string()))
}

#[pymodule]
fn _n4ds(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(abi_version, m)?)?;
    m.add_function(wrap_pyfunction!(resolve, m)?)?;
    m.add_function(wrap_pyfunction!(fetch, m)?)?;
    m.add_function(wrap_pyfunction!(retrieve_raw, m)?)?;
    m.add_function(wrap_pyfunction!(prepare_raw, m)?)?;
    m.add_function(wrap_pyfunction!(browser_catalog, m)?)?;
    m.add_function(wrap_pyfunction!(dataset_info, m)?)?;
    m.add_function(wrap_pyfunction!(export_table, m)?)?;
    m.add_function(wrap_pyfunction!(originals, m)?)?;
    m.add_function(wrap_pyfunction!(verify_cached, m)?)?;
    m.add_function(wrap_pyfunction!(format_open_path, m)?)?;
    m.add_function(wrap_pyfunction!(format_open_bytes, m)?)?;
    Ok(())
}
