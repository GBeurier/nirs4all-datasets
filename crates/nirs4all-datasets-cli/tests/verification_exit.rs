// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use nirs4all_datasets_core::hash::sha256_hex_bytes;
use serde_json::{json, Value};

fn write_index(dir: &Path, files: Value, retrieval: Value) -> PathBuf {
    let path = dir.join("index.json");
    let index = json!({
        "schema": "1.0",
        "datasets": {
            "demo": {
                "tier": "public",
                "dataverse": {"instance": "https://example.test"},
                "files": files,
                "retrieval": retrieval
            }
        }
    });
    fs::write(&path, index.to_string()).unwrap();
    path
}

fn run(command: &str, index: &Path, path_option: &str, path: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_n4ds"))
        .arg(command)
        .arg("--index")
        .arg(index)
        .arg("demo")
        .arg(path_option)
        .arg(path)
        .output()
        .unwrap()
}

fn report(output: Output, success: bool) -> Value {
    assert_eq!(
        output.status.code(),
        Some(if success { 0 } else { 1 }),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let value: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(value["ok"], success);
    value
}

#[test]
fn verify_refuses_empty_canonical_contract() {
    let temp = tempfile::tempdir().unwrap();
    let index = write_index(temp.path(), json!([]), Value::Null);
    let output = run("verify", &index, "--dir", &temp.path().join("absent"));
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("no canonical files"));
}

#[test]
fn verify_exit_status_reflects_missing_corrupt_and_verified_files() {
    let temp = tempfile::tempdir().unwrap();
    let payload = b"expected";
    let index = write_index(
        temp.path(),
        json!([{
            "name": "signals.parquet",
            "relpath": "canonical/signals.parquet",
            "sha256": sha256_hex_bytes(payload),
            "size": payload.len()
        }]),
        Value::Null,
    );
    let canonical = temp.path().join("canonical");
    let path = canonical.join("signals.parquet");
    let verify = || run("verify", &index, "--dir", temp.path());

    assert_eq!(report(verify(), false)["files"][0]["status"], "missing");
    fs::create_dir(&canonical).unwrap();
    fs::write(&path, b"tampered").unwrap();
    assert_eq!(report(verify(), false)["files"][0]["status"], "corrupt");
    fs::write(path, payload).unwrap();
    assert_eq!(report(verify(), true)["files"][0]["status"], "ok");
}

#[test]
fn prepare_raw_reports_failure_and_success_with_matching_exit_status() {
    let temp = tempfile::tempdir().unwrap();
    let url = "https://example.test/test.spectrum.txt";
    let index = write_index(
        temp.path(),
        json!([]),
        json!({"routes": [{
            "id": "official",
            "access": "open",
            "method": "raw_retrieve",
            "locator": url,
            "resources": [{
                "id": "spectrum",
                "selector": {"kind": "direct_url", "value": url},
                "file_name": "test.spectrum.txt",
                "format": "ecostress_spectrum_txt"
            }]
        }]}),
    );
    let cache = temp.path().join("cache");
    let route = cache.join("demo/raw/official");
    fs::create_dir_all(&route).unwrap();
    let file = route.join("test.spectrum.txt");
    let prepare = || run("prepare-raw", &index, "--cache-dir", &cache);

    fs::write(&file, b"Name: synthetic\nNumber of X Values: 3\n").unwrap();
    let failure = report(prepare(), false);
    assert_eq!(failure["resources"][0]["status"], "failed");
    fs::write(
        file,
        b"Name: synthetic\nX Units: Wavelength (micrometers)\nY Units: Reflectance (percent)\nNumber of X Values: 3\n\n14.0 1.3\n13.9 1.4\n13.8 1.2\n",
    )
    .unwrap();
    assert_eq!(
        report(prepare(), true)["resources"][0]["status"],
        "prepared"
    );
}
