// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Stage the third Mendeley edition for catalog authoring.

#[cfg(feature = "browser")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use std::{env, fs, path::Path};

    let args: Vec<_> = env::args_os().skip(1).collect();
    let [archive, out] = args.as_slice() else {
        return Err("Usage: project_potato_manitoba_v3 ARCHIVE NEW_DIRECTORY".into());
    };
    let out = Path::new(out);
    if out.exists() {
        return Err("Output directory already exists".into());
    }
    let parent = out
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let stage = tempfile::tempdir_in(parent)?;
    for table in nirs4all_datasets_core::project_potato_manitoba_v3(fs::read(archive)?)? {
        fs::write(stage.path().join(table.name), table.bytes)?;
    }
    fs::rename(stage.path(), out)?;
    Ok(())
}

#[cfg(not(feature = "browser"))]
fn main() {
    eprintln!("project_potato_manitoba_v3 requires the browser feature");
    std::process::exit(2);
}
