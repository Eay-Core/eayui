//! Benchmark runner and CI regression checker (`cargo xtask bench`).

use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::Path;
use std::process::Command;

const BASELINE_REL_PATH: &str = "docs/benchmarks-baseline.json";
const WARN_FACTOR: f64 = 1.30;

#[derive(Debug, Clone)]
struct Sample {
    name: String,
    median_ms: f64,
    mean_ms: f64,
    samples: usize,
}

#[derive(Debug, Clone)]
struct BaselineEntry {
    baseline_ms: f64,
    max_ms: f64,
}

pub fn run_bench(root: &Path, args: &[String]) -> Result<(), String> {
    let check = args.iter().any(|a| a == "--check");
    let write_baseline = args.iter().any(|a| a == "--write-baseline");

    let mut results = Vec::new();
    results.extend(run_one_bench(root, "eayui-core", "engine")?);
    results.extend(run_one_bench(root, "eayui-components", "virtual_list")?);

    let baseline_path = root.join(BASELINE_REL_PATH);

    if write_baseline {
        write_baseline_file(&baseline_path, &results)?;
        println!("Wrote baseline to {}", baseline_path.display());
    }

    let baseline = if baseline_path.is_file() {
        Some(read_baseline_file(&baseline_path)?)
    } else {
        None
    };

    print_table(&results, baseline.as_ref());
    if let Ok(summary_path) = env::var("GITHUB_STEP_SUMMARY") {
        let _ = append_github_summary(&summary_path, &results, baseline.as_ref());
    }

    if check {
        let baseline = baseline.ok_or_else(|| {
            format!(
                "missing baseline file {}; run `cargo xtask bench --write-baseline`",
                baseline_path.display()
            )
        })?;
        check_regressions(&results, &baseline)?;
    }

    Ok(())
}

fn run_one_bench(root: &Path, package: &str, bench: &str) -> Result<Vec<Sample>, String> {
    println!("==> bench {package}::{bench}");
    let output = Command::new("cargo")
        .current_dir(root)
        .args(["bench", "-p", package, "--bench", bench, "--", "--json"])
        .output()
        .map_err(|e| format!("failed to run cargo bench {package}::{bench}: {e}"))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!(
            "cargo bench {package}::{bench} exited with {}:\n{stderr}",
            output.status
        ));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut parsed = Vec::new();
    for line in stdout.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('{') && trimmed.ends_with('}') {
            parsed.push(parse_sample_json(trimmed)?);
        }
    }
    if parsed.is_empty() {
        return Err(format!(
            "no JSON benchmark records emitted by {package}::{bench}"
        ));
    }
    Ok(parsed)
}

fn parse_sample_json(line: &str) -> Result<Sample, String> {
    let name = extract_json_string(line, "name")?;
    let median_ms = extract_json_f64(line, "median_ms")?;
    let mean_ms = extract_json_f64(line, "mean_ms")?;
    let samples = extract_json_f64(line, "samples")? as usize;
    Ok(Sample {
        name,
        median_ms,
        mean_ms,
        samples,
    })
}

fn read_baseline_file(path: &Path) -> Result<BTreeMap<String, BaselineEntry>, String> {
    let content = fs::read_to_string(path).map_err(|e| format!("read {}: {e}", path.display()))?;
    let mut map = BTreeMap::new();
    for line in content.lines() {
        let trimmed = line.trim().trim_end_matches(',');
        if trimmed.starts_with('{') && trimmed.ends_with('}') && trimmed.contains("\"name\"") {
            let name = extract_json_string(trimmed, "name")?;
            let baseline_ms = extract_json_f64(trimmed, "baseline_ms")?;
            let max_ms = extract_json_f64(trimmed, "max_ms")?;
            map.insert(
                name,
                BaselineEntry {
                    baseline_ms,
                    max_ms,
                },
            );
        }
    }
    Ok(map)
}

fn write_baseline_file(path: &Path, results: &[Sample]) -> Result<(), String> {
    let mut out = String::from("[\n");
    for (idx, r) in results.iter().enumerate() {
        let max_ms = (r.median_ms * 3.0).max(r.median_ms + 2.0);
        let comma = if idx + 1 < results.len() { "," } else { "" };
        out.push_str(&format!(
            "  {{\"name\":\"{}\",\"baseline_ms\":{:.4},\"max_ms\":{:.4}}}{comma}\n",
            r.name, r.median_ms, max_ms
        ));
    }
    out.push_str("]\n");
    fs::write(path, out).map_err(|e| format!("write {}: {e}", path.display()))
}

fn print_table(results: &[Sample], baseline: Option<&BTreeMap<String, BaselineEntry>>) {
    println!();
    println!(
        "{:<22} {:>10} {:>10} {:>10} {:>10} {:>6}",
        "Benchmark", "Median ms", "Mean ms", "Base ms", "Limit ms", "N"
    );
    println!("{}", "-".repeat(74));
    for r in results {
        let (base_s, max_s) = match baseline.and_then(|b| b.get(&r.name)) {
            Some(entry) => (
                format!("{:.3}", entry.baseline_ms),
                format!("{:.3}", entry.max_ms),
            ),
            None => ("-".into(), "-".into()),
        };
        println!(
            "{:<22} {:>10.3} {:>10.3} {:>10} {:>10} {:>6}",
            r.name, r.median_ms, r.mean_ms, base_s, max_s, r.samples
        );
    }
    println!();
}

fn append_github_summary(
    summary_path: &str,
    results: &[Sample],
    baseline: Option<&BTreeMap<String, BaselineEntry>>,
) -> Result<(), String> {
    let mut md = String::from("### Engine Benchmarks\n\n");
    md.push_str(
        "| Benchmark | Median (ms) | Mean (ms) | Baseline (ms) | CI Limit (ms) | Status |\n",
    );
    md.push_str("| --- | ---: | ---: | ---: | ---: | --- |\n");
    for r in results {
        let (base_s, max_s, status) = match baseline.and_then(|b| b.get(&r.name)) {
            Some(entry) => {
                let st = if r.median_ms > entry.max_ms {
                    "FAIL"
                } else if r.median_ms > entry.baseline_ms * WARN_FACTOR {
                    "WARN"
                } else {
                    "OK"
                };
                (
                    format!("{:.3}", entry.baseline_ms),
                    format!("{:.3}", entry.max_ms),
                    st,
                )
            }
            None => ("-".into(), "-".into(), "NEW"),
        };
        md.push_str(&format!(
            "| `{}` | {:.3} | {:.3} | {} | {} | {} |\n",
            r.name, r.median_ms, r.mean_ms, base_s, max_s, status
        ));
    }
    md.push('\n');
    let mut existing = fs::read_to_string(summary_path).unwrap_or_default();
    existing.push_str(&md);
    fs::write(summary_path, existing).map_err(|e| e.to_string())
}

fn check_regressions(
    results: &[Sample],
    baseline: &BTreeMap<String, BaselineEntry>,
) -> Result<(), String> {
    let in_gha = env::var("GITHUB_ACTIONS").is_ok();
    let mut failures = Vec::new();

    for r in results {
        let Some(entry) = baseline.get(&r.name) else {
            continue;
        };
        if r.median_ms > entry.max_ms {
            let msg = format!(
                "{}: median {:.3} ms exceeded CI limit {:.3} ms (baseline {:.3} ms)",
                r.name, r.median_ms, entry.max_ms, entry.baseline_ms
            );
            if in_gha {
                println!("::error::{msg}");
            } else {
                eprintln!("ERROR: {msg}");
            }
            failures.push(msg);
        } else if r.median_ms > entry.baseline_ms * WARN_FACTOR {
            let pct = ((r.median_ms / entry.baseline_ms) - 1.0) * 100.0;
            let msg = format!(
                "{}: median {:.3} ms is +{pct:.1}% above baseline {:.3} ms (limit {:.3} ms)",
                r.name, r.median_ms, entry.baseline_ms, entry.max_ms
            );
            if in_gha {
                println!("::warning::{msg}");
            } else {
                eprintln!("WARN: {msg}");
            }
        }
    }

    if failures.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "{} benchmark(s) regressed past CI limit",
            failures.len()
        ))
    }
}

fn extract_json_string(line: &str, key: &str) -> Result<String, String> {
    let needle = format!("\"{key}\":\"");
    let start = line
        .find(&needle)
        .ok_or_else(|| format!("missing key `{key}` in {line}"))?
        + needle.len();
    let rest = &line[start..];
    let end = rest
        .find('"')
        .ok_or_else(|| format!("unterminated string for `{key}` in {line}"))?;
    Ok(rest[..end].to_string())
}

fn extract_json_f64(line: &str, key: &str) -> Result<f64, String> {
    let needle = format!("\"{key}\":");
    let start = line
        .find(&needle)
        .ok_or_else(|| format!("missing key `{key}` in {line}"))?
        + needle.len();
    let rest = line[start..].trim_start();
    let end = rest.find([',', '}']).unwrap_or(rest.len());
    rest[..end]
        .trim()
        .parse::<f64>()
        .map_err(|e| format!("invalid float for `{key}` in {line}: {e}"))
}
