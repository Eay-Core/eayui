# Contributing to `eayui`

Thank you for contributing to `eayui`!

## Development Setup

- Install stable Rust (`rustup target add wasm32-unknown-unknown` for WASM checks).
- Optional (for local WASM bundle builds): Node.js + `wasm-bindgen-cli` matching the version in `Cargo.lock`.

```bash
# Canonical starter (copy examples/minimal for new apps)
cargo run -p eayui-minimal

# Native desktop docs portal
cargo run -p eayui-docs

# Native desktop showcase
cargo run -p eayui-showcase

# Serve local WASM docs portal
./scripts/build-wasm.sh
npm run dev
```

## Coding Standards

1. **Builder + `*Style` Pattern:** Follow [`skills/eayui/references/component-cookbook.md`](skills/eayui/references/component-cookbook.md) (`resolve_*_style` → builder → `UiMount` → tests → docs).
2. **Documentation Required:** `eayui-components` enables `#![deny(missing_docs)]`. Every public item must have doc comments with valid intra-doc links (`#[cfg(doc)] use ...` when referencing sibling modules).
3. **File Length Guardrail:** Every `.rs` file under `crates/` must stay **<= 600 lines**. Split large modules by responsibility.
4. **Theme tokens first:** no `Rgba::hex` / `rgba8` in core UI production code (`cargo xtask lint-tokens`).
5. **Conventional Commits:** Use `feat(...)`, `fix(...)`, `refactor(...)`, `docs(...)`, `chore(...)`.

## Coding Contract

- `rustfmt.toml` — pinned formatter (edition 2024, Unix newlines, field/try shorthand).
- `clippy.toml` + `[workspace.lints.clippy]` — shared lint thresholds/severity.
- Prefer `cargo xtask check` before opening a PR.

### Git hooks (once per clone)

```bash
cargo xtask install-hooks   # sets core.hooksPath=.githooks
```

Pre-commit runs `cargo xtask pre-commit` (fmt + 600 LOC + token lint). Clippy/tests stay in `cargo xtask check`.

## Pre-PR Verification Checklist

```bash
cargo xtask check          # fmt + clippy + tests + 600 LOC
cargo xtask check --full   # also rustdoc (-D warnings) + wasm32 check
```

CI still runs the full matrix; `--full` matches it locally. For WASM bundle / LOC-only:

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
