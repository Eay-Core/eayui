//! Small statistics helpers for distribution charts (quantiles, box summary, KDE, bins).

/// Finite samples sorted ascending.
pub(crate) fn sorted(samples: &[f32]) -> Vec<f32> {
    let mut v: Vec<f32> = samples.iter().copied().filter(|x| x.is_finite()).collect();
    v.sort_by(f32::total_cmp);
    v
}

/// Linear-interpolated quantile `q` (`0..=1`) of an ascending slice.
pub(crate) fn quantile(sorted: &[f32], q: f32) -> f32 {
    match sorted.len() {
        0 => 0.0,
        1 => sorted[0],
        n => {
            let pos = q.clamp(0.0, 1.0) * (n - 1) as f32;
            let i = pos.floor() as usize;
            let j = (i + 1).min(n - 1);
            sorted[i] + (sorted[j] - sorted[i]) * (pos - i as f32)
        }
    }
}

/// Tukey box-plot summary with 1.5 × IQR whiskers.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Summary {
    pub(crate) q1: f32,
    pub(crate) median: f32,
    pub(crate) q3: f32,
    pub(crate) lo: f32,
    pub(crate) hi: f32,
    pub(crate) outliers: Vec<f32>,
}

pub(crate) fn summarize(samples: &[f32]) -> Summary {
    let s = sorted(samples);
    let q1 = quantile(&s, 0.25);
    let median = quantile(&s, 0.5);
    let q3 = quantile(&s, 0.75);
    let fence = 1.5 * (q3 - q1);
    let inside = |v: &&f32| **v >= q1 - fence && **v <= q3 + fence;
    let lo = s.iter().find(inside).copied().unwrap_or(q1);
    let hi = s.iter().rev().find(inside).copied().unwrap_or(q3);
    let outliers = s.iter().copied().filter(|v| *v < lo || *v > hi).collect();
    Summary {
        q1,
        median,
        q3,
        lo,
        hi,
        outliers,
    }
}

/// Silverman's rule-of-thumb Gaussian bandwidth.
pub(crate) fn bandwidth(sorted: &[f32]) -> f32 {
    let n = sorted.len().max(1) as f32;
    let mean = sorted.iter().sum::<f32>() / n;
    let sd = (sorted.iter().map(|v| (v - mean).powi(2)).sum::<f32>() / n).sqrt();
    let iqr = quantile(sorted, 0.75) - quantile(sorted, 0.25);
    let spread = if iqr > 0.0 { sd.min(iqr / 1.34) } else { sd };
    (0.9 * spread * n.powf(-0.2)).max(1e-3)
}

/// Gaussian kernel density of `sorted` evaluated at each of `xs`.
pub(crate) fn kde(sorted: &[f32], xs: &[f32], bw: f32) -> Vec<f32> {
    let norm = 1.0 / (sorted.len().max(1) as f32 * bw * (2.0 * std::f32::consts::PI).sqrt());
    xs.iter()
        .map(|x| {
            sorted
                .iter()
                .map(|s| (-0.5 * ((x - s) / bw).powi(2)).exp())
                .sum::<f32>()
                * norm
        })
        .collect()
}

/// Counts of `samples` in `bins` equal-width buckets spanning `lo..=hi`.
pub(crate) fn histogram(samples: &[f32], lo: f32, hi: f32, bins: usize) -> Vec<u32> {
    let bins = bins.max(1);
    let mut out = vec![0u32; bins];
    let span = (hi - lo).max(1e-6);
    for v in samples.iter().filter(|v| v.is_finite()) {
        let i = (((v - lo) / span) * bins as f32).floor() as isize;
        out[i.clamp(0, bins as isize - 1) as usize] += 1;
    }
    out
}

/// `count` evenly spaced values from `lo` to `hi` inclusive.
pub(crate) fn linspace(lo: f32, hi: f32, count: usize) -> Vec<f32> {
    let n = count.max(2);
    (0..n)
        .map(|i| lo + (hi - lo) * i as f32 / (n - 1) as f32)
        .collect()
}
