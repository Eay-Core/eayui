# Contributing to `eayui`

Thank you for contributing to `eayui`!

## Development Setup

- Install stable Rust (`rustup target add wasm32-unknown-unknown` for WASM checks).
- Optional (for local WASM bundle builds): Node.js + `wasm-bindgen-cli` matching the version in `Cargo.lock`.

```bash
# Run native desktop docs portal
cargo run -p eayui-docs

# Run native desktop showcase
cargo run -p eayui-showcase

# Serve local WASM docs portal
./scripts/build-wasm.sh
npm run dev
```

## Coding Standards

1. **Builder + `*Style` Pattern:** All `eayui-components` builders follow `Component::new(...).prop(...).style(ComponentStyle { .. }).build(arena, theme) -> NodeId` with pure `resolve_*_style(&theme, ...)` helpers.
2. **Documentation Required:** `eayui-components` enables `#![deny(missing_docs)]`. Every public item must have doc comments with valid intra-doc links (`#[cfg(doc)] use ...` when referencing sibling modules).
3. **File Length Guardrail:** Every `.rs` file under `crates/` must stay **<= 600 lines** (verified by `npm run lint`). Split large modules by responsibility.
4. **Conventional Commits:** Use `feat(...)`, `fix(...)`, `refactor(...)`, `docs(...)`, `chore(...)`.

## Pre-PR Verification Checklist

Run all 5 CI checks locally before opening a PR:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features --locked -- -D warnings
cargo test --workspace --all-features --locked
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --all-features --no-deps --locked
cargo check -p eayui-docs --target wasm32-unknown-unknown --locked
```

And check the Rust file-length guardrail:

```bash
npm run lint
```

## Cutting a Release

1. Update `[workspace.package].version` in `Cargo.toml` (and `package.json` if needed) and run `cargo check --workspace` to sync `Cargo.lock`.
2. Move `[Unreleased]` entries in `CHANGELOG.md` into a new `[X.Y.Z] - YYYY-MM-DD` section and update comparison links.
3. Commit and push to `main`, then push an annotated tag:
   ```bash
   git tag -a vX.Y.Z -m "vX.Y.Z — <short summary>"
   git push origin vX.Y.Z
   ```
4. `.github/workflows/release.yml` will automatically run full CI verification and publish the GitHub Release.
