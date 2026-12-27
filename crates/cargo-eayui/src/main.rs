//! `cargo eayui` — scaffold a starter app.

#![deny(missing_docs)]

mod args;
mod new;
mod template;

use std::env;
use std::process::ExitCode;

fn main() -> ExitCode {
    match args::parse(env::args().skip(1)) {
        Ok(args::Command::Help) => {
            print!("{}", args::HELP);
            ExitCode::SUCCESS
        }
        Ok(args::Command::New { name, wasm }) => match new::create(&name, wasm) {
            Ok(path) => {
                println!("Created {}", path.display());
                println!("  cd {name}");
                println!("  cargo run");
                if wasm {
                    let krate = name.replace('-', "_");
                    println!("  # web:");
                    println!("  cargo build --lib --target wasm32-unknown-unknown --release");
                    println!(
                        "  wasm-bindgen --target web --out-dir pkg --out-name {krate} target/wasm32-unknown-unknown/release/{krate}.wasm"
                    );
                }
                ExitCode::SUCCESS
            }
            Err(err) => {
                eprintln!("error: {err}");
                ExitCode::FAILURE
            }
        },
        Err(err) => {
            eprintln!("error: {err}");
            eprint!("{}", args::HELP);
            ExitCode::FAILURE
        }
    }
}
