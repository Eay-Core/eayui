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
2. **Documentation Required:** `eayui`, `eayui-core`, `eayui-icons`, `eayui-components`, and `eayui-docs` enable `#![deny(missing_docs)]`. Every public item must have doc comments with valid intra-doc links (`#[cfg(doc)] use ...` when referencing sibling modules).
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
cargo xtask check          # fmt + clippy + tests + 600 LOC + token lint
cargo xtask check --full   # also rustdoc (-D warnings) + wasm32 check
cargo xtask pixel-refs     # regenerate GPU pixel regression reference PNGs
```

CI runs on Linux and Windows for a pull request, and on macOS too once it is on `main`. If you have a Mac, run `cargo xtask check` there first. `--full` matches CI locally. For WASM bundle / LOC-only:

```bash
npm run lint
```

## Where to Contribute

Planned engine work is listed in [`docs/ROADMAP.md`](docs/ROADMAP.md) and specified item by item in [`docs/FOUNDATION_PLAN.md`](docs/FOUNDATION_PLAN.md). New components and blocks are paused until Phase 5 (IME, async tasks, window configuration, fonts, clipboard) is complete.

## API Stability

Before 1.0, a `0.x` minor release may break the API. Every break is listed under `### Breaking` in `CHANGELOG.md` and needs a minor version bump. The release workflow runs `cargo semver-checks` against the previous tag, so an unannounced break fails the release. The criteria for 1.0 are in [`docs/ROADMAP.md`](docs/ROADMAP.md#10-criteria).

**Stable surfaces** (changed only in a release with a `### Breaking` entry):

- `EayApp` and its hooks, and the names in `eayui::prelude`
- `UiArena` builder methods that components use (`div`, `text`, `auto_*`, `decorate`)
- `EayTheme` and its token structs
- The `ui!` macro grammar
- The Builder + `*Style` pattern: `Component::new(...).style(...).build(arena, theme)`

**Unstable** (may change in any release):

- Everything `pub(crate)`
- Renderer and GPU instance structs (`RectInstance`, `ImageInstance`, `GlyphInstance`, `FrameDrawList`)
- Retained layout and animation internals (`layout_retain`, `layout_style`, `retained_anim`)
- `*Resolved*` style structs
- `eayui-docs`, `eayui-showcase`, and `examples/` (`publish = false`, not a library surface)

**Descriptor structs** are `#[non_exhaustive]`, so adding a field is not a breaking change. Build them from a preset or `Default`, then set fields or use builder methods. Do not use a struct literal:
`WindowConfig`, `BoxDecoration`, `BoxShadow`, `BorderSides`, `Outline`, `DecorationImage`, `StrokeStyle`, `LiquidGlass`.

Mark a new public descriptor struct `#[non_exhaustive]` when users are expected to construct it.

Component `*Style` structs are not `#[non_exhaustive]`. Always build them with `..Default::default()`, which keeps new fields non-breaking.

## Cutting a Release

1. Update `[workspace.package].version` in `Cargo.toml` (and `package.json` if needed) and run `cargo check --workspace` to sync `Cargo.lock`.
2. Move `[Unreleased]` entries in `CHANGELOG.md` into a new `[X.Y.Z] - YYYY-MM-DD` section and update comparison links.
3. Run `cargo xtask docs`. It rewrites every marked version and component count in the docs, regenerates the catalog in `docs/COMPONENTS.md`, and syncs `package.json` and `const VERSION` in `landing/index.html`. Commit the result. `cargo xtask check` fails if any of it is stale.
4. Commit and push to `main`, then push an annotated tag:
   ```bash
   git tag -a vX.Y.Z -m "vX.Y.Z — <short summary>"
   git push origin vX.Y.Z
   ```
5. `.github/workflows/release.yml` waits for the CI run of that commit on `main` to be green, runs the semver check, publishes every crate to crates.io, and creates the GitHub Release. A published version is permanent, so push the tag only when the release is final. If CI failed, re-run CI first, then the failed jobs of the release workflow; crates that are already published are skipped.

crates.io accepts the workflow through [trusted publishing](https://crates.io/docs/trusted-publishing). Each crate needs it set once under Settings → Trusted Publishing: owner `Eay-Core`, repository `eayui`, workflow `release.yml`. Publish a new crate by hand the first time (`cargo publish --locked -p <crate>`), before tagging, then add it there. `cargo-eayui` is new and needs that first publish.
