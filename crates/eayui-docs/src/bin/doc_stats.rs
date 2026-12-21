//! Prints docs counts and catalog markdown read from the code.
//!
//! Used by `cargo xtask docs` (#122). Run directly with:
//!
//! ```text
//! cargo run -q -p eayui-docs --bin doc_stats            # key=value lines
//! cargo run -q -p eayui-docs --bin doc_stats -- --catalog-md
//! ```

use eayui_docs::stats::{
    COMPONENT_COUNT, ICON_CATEGORY_COUNT, ICON_COUNT, VERSION, catalog_markdown,
};

fn main() {
    if std::env::args().any(|a| a == "--catalog-md") {
        print!("{}", catalog_markdown());
        return;
    }
    println!("components={COMPONENT_COUNT}");
    println!("icons={ICON_COUNT}");
    println!("icon_categories={ICON_CATEGORY_COUNT}");
    println!("version={VERSION}");
}
