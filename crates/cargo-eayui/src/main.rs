//! `cargo eayui` — scaffold, watch, build, serve, and check `eayui` projects.

#![deny(missing_docs)]

mod args;
mod dev;
mod doctor;
mod new;
mod project;
mod template;
mod templates_extra;
mod wasm;

use std::env;
use std::process::ExitCode;

fn main() -> ExitCode {
    match args::parse(env::args().skip(1)) {
        Ok(args::Command::Help) => {
            print!("{}", args::HELP);
            ExitCode::SUCCESS
        }
        Ok(args::Command::New {
            name,
            wasm,
            template,
        }) => match new::create(&name, wasm, template) {
            Ok(path) => {
                println!("Created {}", path.display());
                println!("  cd {name}");
                println!("  cargo run          # or: cargo eayui dev");
                if wasm {
                    println!("  cargo eayui serve  # or: cargo eayui build --wasm");
                }
                ExitCode::SUCCESS
            }
            Err(err) => fail(&err),
        },
        Ok(args::Command::Dev(opts)) => match dev::run(&opts) {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => fail(&err),
        },
        Ok(args::Command::Build(opts)) => match wasm::run_build(&opts) {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => fail(&err),
        },
        Ok(args::Command::Serve(opts)) => match wasm::run_serve(&opts) {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => fail(&err),
        },
        Ok(args::Command::Doctor) => match doctor::run() {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => fail(&err),
        },
        Err(err) => {
            eprintln!("error: {err}");
            eprint!("{}", args::HELP);
            ExitCode::FAILURE
        }
    }
}

fn fail(err: &str) -> ExitCode {
    eprintln!("error: {err}");
    ExitCode::FAILURE
}
