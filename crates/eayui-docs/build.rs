//! Lists the sources of the blocks and previews, so the docs can show the code that draws them.

use std::fmt::Write as _;
use std::path::Path;
use std::{env, fs};

fn main() {
    let src = Path::new(&env::var("CARGO_MANIFEST_DIR").unwrap()).join("src");
    let mut files = Vec::new();
    for dir in ["blocks", "examples", "previews"] {
        println!("cargo:rerun-if-changed=src/{dir}");
        collect(&src.join(dir), &mut files);
    }
    files.sort();
    let mut out = String::from("&[\n");
    for path in &files {
        let name = path.strip_prefix(&src).unwrap().to_str().unwrap();
        let name = name.replace('\\', "/");
        // Git may check files out with `\r\n` on Windows, and the parser cuts at `\n`.
        let text = fs::read_to_string(path).unwrap().replace("\r\n", "\n");
        writeln!(out, "    ({name:?}, {text:?}),").unwrap();
    }
    out.push(']');
    let list = Path::new(&env::var("OUT_DIR").unwrap()).join("sources.rs");
    fs::write(list, out).unwrap();
}

fn collect(dir: &Path, files: &mut Vec<std::path::PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_str().unwrap();
        if path.is_dir() {
            // The pages around the blocks are not part of any block.
            if name != "explorer" {
                collect(&path, files);
            }
        } else if name.ends_with(".rs") && !name.contains("tests") {
            files.push(path);
        }
    }
}
