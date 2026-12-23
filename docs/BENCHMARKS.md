# Engine Benchmarks

Repeatable performance benchmarks for `eayui-core` and `eayui-components`, tracked in CI to catch regressions and to prove optimisation work (for example retained layout in #118).

## Running Benchmarks

Run the full suite with one command:

```bash
cargo xtask bench
```

To compare against the recorded baseline in `docs/benchmarks-baseline.json` (the same check CI runs):

```bash
cargo xtask bench --check
```

To refresh `docs/benchmarks-baseline.json` after an intentional performance change:

```bash
cargo xtask bench --write-baseline
```

Individual benchmark binaries can also be run directly:

```bash
cargo bench -p eayui-core --bench engine
cargo bench -p eayui-components --bench virtual_list
cargo bench -p eayui-core --bench vector_paths
```

Run benchmarks on a quiet machine. Background load (indexers, other IDEs) can
move medians by 2x or more, so re-run before trusting a surprising number.

## CI Regression Policy

The `Benchmarks` job in `.github/workflows/ci.yml` runs `cargo xtask bench --check` on `ubuntu-latest` and posts a summary table to `$GITHUB_STEP_SUMMARY`:

- **Warning (`::warning::`):** median exceeds `baseline_ms * 1.30` (+30%).
- **Failure (`::error::` + non-zero exit):** median exceeds `max_ms` in `docs/benchmarks-baseline.json`, calibrated at `max(baseline_ms * 3.0, baseline_ms + 2.0)` to absorb shared-runner noise while catching genuine regressions.

## Layout Retention (#118)

The layout tree now persists across frames on each `UiArena`. Each arena index keeps its Taffy node, and a frame only pushes changed styles, children, and text. Taffy's own layout cache then skips untouched subtrees. Results are checked against a fresh layout frame by frame in `crates/eayui-core/src/layout_retain_tests.rs`.

Same-session comparison on macOS (Apple Silicon, release profile, median ms):

| Benchmark | Before (`main`) | After (#118) | Change |
| --- | ---: | ---: | ---: |
| `layout_1k` (static tree) | 1.644 | 0.163 | ~10x faster |
| `layout_10k` (static tree) | 18.620 | 1.990 | ~9x faster |
| `layout_100k` (static tree) | 244.452 | 39.389 | ~6x faster |
| `layout_churn_10k` (every row style changes each frame) | 22.578 | 9.199 | ~2.5x faster |

The churn case is the fully changing worst case. It did not regress: the retained tree also avoids allocating a new Taffy node per frame.

## Memory of an Idle Window (#287)

Release build of `examples/minimal` at `5adede3`, 6 seconds after start, on Windows 11 with Intel UHD Graphics 730. Each was run twice:

| | Working set | Private memory |
| --- | ---: | ---: |
| Default | 263 / 262 MB | 225 / 225 MB |
| `WindowConfig::low_memory(true)` | 142 / 141 MB | 105 / 105 MB |

The difference is memory that wgpu reserves up front, so that later frames need no new blocks. Every window reserves its own. Metal, OpenGL and browsers ignore the option.

Frame times of both settings have not been compared yet, which is why the default favours speed. The blocks of Direct3D 12 are the smallest: by their size, frames with more than about 9,400 shapes or 21,000 characters need a new one each time.

To compare them, measure frames in a real window, or call `GpuContext::render_into_view` with two frames in flight. `cargo xtask bench` creates no GPU device, and `HeadlessRenderer` waits for every frame and copies it back, which hides the difference. Useful scenes are 5,000, 15,000, 30,000, 50,000 and 100,000 shapes, one with much text, and one where the glyph atlas grows.

## Baseline Numbers

Measured on macOS (Apple Silicon, release profile, `cargo xtask bench --write-baseline`):

| Benchmark | Workload | Median (ms) | Mean (ms) | CI Limit (ms) | Samples |
| --- | --- | ---: | ---: | ---: | ---: |
| `view_build_1k` | 1,001 nodes (`UiArena` build) | 0.158 | 0.163 | 2.158 | 25 |
| `layout_1k` | 1,001 nodes (`compute_layout`, retained) | 0.163 | 0.240 | 2.163 | 25 |
| `draw_list_1k` | 1,001 nodes (`collect_instances`) | 0.121 | 0.125 | 2.121 | 25 |
| `view_build_10k` | 10,001 nodes (`UiArena` build) | 1.569 | 1.788 | 4.706 | 9 |
| `layout_10k` | 10,001 nodes (`compute_layout`, retained) | 1.990 | 4.041 | 5.971 | 9 |
| `draw_list_10k` | 10,001 nodes (`collect_instances`) | 1.239 | 1.354 | 3.717 | 9 |
| `view_build_100k` | 100,001 nodes (`UiArena` build) | 19.662 | 24.551 | 58.985 | 3 |
| `layout_100k` | 100,001 nodes (`compute_layout`, retained) | 39.389 | 103.740 | 118.168 | 3 |
| `draw_list_100k` | 100,001 nodes (`collect_instances`) | 21.562 | 28.358 | 64.686 | 3 |
| `layout_churn_10k` | 10,001 nodes, every row style changes per frame | 9.199 | 10.834 | 27.598 | 9 |
| `anim_only_10k` | 10,001 nodes, 1 running spring, skips `view()` (#119) | 7.081 | 8.214 | 21.244 | 25 |
| `text_shaping_cold` | 50 paragraphs, fresh `TextEngine` | 9.013 | 8.956 | 27.039 | 5 |
| `text_shaping_warm` | 50 paragraphs, primed cache | 0.044 | 0.045 | 2.044 | 50 |
| `virtual_list_scroll` | 100,000-row `VirtualList` frame | 0.282 | 0.285 | 2.283 | 60 |
