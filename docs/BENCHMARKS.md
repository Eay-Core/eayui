# Engine Benchmarks

Repeatable performance benchmarks for `eayui-core` and `eayui-components`, tracked in CI to catch regressions and validate future optimisations (such as incremental layout in #118).

## Running Benchmarks

Run the full suite with one command:

```bash
cargo xtask bench
```

To compare against the recorded baseline in `docs/benchmarks-baseline.json` (the same check run by CI):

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

## CI Regression Policy

The `Benchmarks` job in `.github/workflows/ci.yml` runs `cargo xtask bench --check` on `ubuntu-latest` and posts a summary table to `$GITHUB_STEP_SUMMARY`:

- **Warning (`::warning::`):** median exceeds `baseline_ms * 1.30` (+30%).
- **Failure (`::error::` + non-zero exit):** median exceeds `max_ms` in `docs/benchmarks-baseline.json` (calibrated at `max(baseline_ms * 3.0, baseline_ms + 2.0)` to absorb shared-runner noise while catching genuine regressions).

## Baseline Numbers

Measured on macOS (Apple Silicon, Rust release profile, `cargo xtask bench --write-baseline`):

| Benchmark | Workload | Median (ms) | Mean (ms) | CI Limit (ms) | Samples |
| --- | --- | ---: | ---: | ---: | ---: |
| `view_build_1k` | 1,001 nodes (`UiArena` build) | 0.158 | 0.164 | 2.158 | 25 |
| `layout_1k` | 1,001 nodes (`compute_layout`) | 1.413 | 1.439 | 4.240 | 25 |
| `draw_list_1k` | 1,001 nodes (`collect_instances`) | 0.121 | 0.123 | 2.121 | 25 |
| `view_build_10k` | 10,001 nodes (`UiArena` build) | 1.574 | 1.735 | 4.723 | 9 |
| `layout_10k` | 10,001 nodes (`compute_layout`) | 17.082 | 17.479 | 51.246 | 9 |
| `draw_list_10k` | 10,001 nodes (`collect_instances`) | 1.234 | 1.312 | 3.701 | 9 |
| `view_build_100k` | 100,001 nodes (`UiArena` build) | 17.697 | 22.949 | 53.090 | 3 |
| `layout_100k` | 100,001 nodes (`compute_layout`) | 239.761 | 241.358 | 719.284 | 3 |
| `draw_list_100k` | 100,001 nodes (`collect_instances`) | 17.411 | 20.438 | 52.232 | 3 |
| `text_shaping_cold` | 50 paragraphs, fresh `TextEngine` | 8.169 | 8.077 | 24.506 | 5 |
| `text_shaping_warm` | 50 paragraphs, primed cache | 0.038 | 0.038 | 2.038 | 50 |
| `virtual_list_scroll` | 100,000-row `VirtualList` frame | 0.286 | 0.282 | 2.286 | 60 |
