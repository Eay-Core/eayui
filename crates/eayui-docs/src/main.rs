fn main() {
    if let Err(err) = eayui_docs::run() {
        eprintln!("eayui-docs error: {err}");
        std::process::exit(1);
    }
}
