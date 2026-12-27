//! Create a starter project on disk.

use crate::template::{self, Names};
use std::fs;
use std::path::{Path, PathBuf};

/// Writes a starter app named `name` into the current directory.
pub(crate) fn create(name: &str, wasm: bool) -> Result<PathBuf, String> {
    create_in(Path::new("."), name, wasm)
}

/// Writes a starter app named `name` into `parent`.
pub(crate) fn create_in(parent: &Path, name: &str, wasm: bool) -> Result<PathBuf, String> {
    let names = Names::parse(name)?;
    let root = parent.join(&names.package);
    if root.exists() {
        return Err(format!("{} already exists", root.display()));
    }
    fs::create_dir_all(root.join("src")).map_err(|e| format!("create {}: {e}", root.display()))?;
    write(
        &root.join("Cargo.toml"),
        &template::cargo_toml(&names, wasm),
    )?;
    write(&root.join(".gitignore"), "/target\n")?;
    if wasm {
        write(&root.join("src/lib.rs"), &template::lib_rs(&names))?;
        write(&root.join("src/main.rs"), &template::main_rs_wasm(&names))?;
        write(&root.join("index.html"), &template::index_html(&names))?;
    } else {
        write(&root.join("src/main.rs"), &template::main_rs(&names))?;
    }
    Ok(root)
}

fn write(path: &Path, contents: &str) -> Result<(), String> {
    fs::write(path, contents).map_err(|e| format!("write {}: {e}", path.display()))
}
