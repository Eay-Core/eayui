//! Deterministic layout algorithms: tidy tree, force-directed graph, and beeswarm packing.

/// Tidy left-to-right tree layout for a parent-pointer forest.
///
/// Returns `(depth, row)` per node where leaves get consecutive rows and parents sit
/// at the mean row of their children, plus `(max_depth, leaf_count)`.
pub(crate) fn tree_layout(parents: &[Option<usize>]) -> (Vec<(usize, f32)>, usize, usize) {
    let n = parents.len();
    let mut children = vec![Vec::new(); n];
    let mut roots = Vec::new();
    for (i, p) in parents.iter().enumerate() {
        match p {
            Some(p) if *p < n && *p != i => children[*p].push(i),
            _ => roots.push(i),
        }
    }
    let mut out = vec![(0usize, 0.0f32); n];
    let mut visited = vec![false; n];
    let mut next_leaf = 0usize;
    let mut max_depth = 0usize;
    fn walk(
        i: usize,
        depth: usize,
        children: &[Vec<usize>],
        out: &mut [(usize, f32)],
        visited: &mut [bool],
        next_leaf: &mut usize,
        max_depth: &mut usize,
    ) -> f32 {
        visited[i] = true;
        *max_depth = (*max_depth).max(depth);
        let kids: Vec<usize> = children[i]
            .iter()
            .copied()
            .filter(|k| !visited[*k])
            .collect();
        let row = if kids.is_empty() {
            *next_leaf += 1;
            (*next_leaf - 1) as f32
        } else {
            let rows: Vec<f32> = kids
                .iter()
                .map(|k| walk(*k, depth + 1, children, out, visited, next_leaf, max_depth))
                .collect();
            rows.iter().sum::<f32>() / rows.len() as f32
        };
        out[i] = (depth, row);
        row
    }
    for r in roots {
        walk(
            r,
            0,
            &children,
            &mut out,
            &mut visited,
            &mut next_leaf,
            &mut max_depth,
        );
    }
    (out, max_depth, next_leaf.max(1))
}

/// Fruchterman–Reingold force layout normalized into `0..=1` on both axes.
pub(crate) fn force_layout(
    n: usize,
    edges: &[(usize, usize)],
    iterations: usize,
) -> Vec<(f32, f32)> {
    if n == 0 {
        return Vec::new();
    }
    let mut pos: Vec<(f32, f32)> = (0..n)
        .map(|i| {
            let a = i as f32 / n as f32 * std::f32::consts::TAU;
            let r = 0.35 + 0.1 * ((i * 7) % 5) as f32 / 5.0;
            (0.5 + r * a.cos(), 0.5 + r * a.sin())
        })
        .collect();
    let k = (1.0 / n as f32).sqrt();
    let mut temp = 0.1f32;
    for _ in 0..iterations {
        let mut disp = vec![(0.0f32, 0.0f32); n];
        for i in 0..n {
            for j in (i + 1)..n {
                let (dx, dy) = (pos[i].0 - pos[j].0, pos[i].1 - pos[j].1);
                let d = (dx * dx + dy * dy).sqrt().max(1e-3);
                let f = k * k / d;
                let (fx, fy) = (dx / d * f, dy / d * f);
                disp[i].0 += fx;
                disp[i].1 += fy;
                disp[j].0 -= fx;
                disp[j].1 -= fy;
            }
        }
        for &(a, b) in edges.iter().filter(|(a, b)| *a < n && *b < n && a != b) {
            let (dx, dy) = (pos[a].0 - pos[b].0, pos[a].1 - pos[b].1);
            let d = (dx * dx + dy * dy).sqrt().max(1e-3);
            let f = d * d / k;
            let (fx, fy) = (dx / d * f, dy / d * f);
            disp[a].0 -= fx;
            disp[a].1 -= fy;
            disp[b].0 += fx;
            disp[b].1 += fy;
        }
        for (p, d) in pos.iter_mut().zip(&disp) {
            let len = (d.0 * d.0 + d.1 * d.1).sqrt().max(1e-6);
            p.0 += d.0 / len * len.min(temp);
            p.1 += d.1 / len * len.min(temp);
        }
        temp *= 0.95;
    }
    let (x0, x1) = super::extent(pos.iter().map(|p| p.0));
    let (y0, y1) = super::extent(pos.iter().map(|p| p.1));
    pos.iter()
        .map(|p| {
            (
                (p.0 - x0) / (x1 - x0).max(1e-6),
                (p.1 - y0) / (y1 - y0).max(1e-6),
            )
        })
        .collect()
}

/// Vertical offsets that pack radius-`r` dots at pixel positions `xs` without overlap.
pub(crate) fn beeswarm(xs: &[f32], r: f32) -> Vec<f32> {
    let mut order: Vec<usize> = (0..xs.len()).collect();
    order.sort_by(|a, b| xs[*a].total_cmp(&xs[*b]));
    let mut ys = vec![0.0f32; xs.len()];
    let mut placed: Vec<usize> = Vec::with_capacity(xs.len());
    let min_d2 = (2.0 * r) * (2.0 * r);
    for &i in &order {
        let mut chosen = 0.0;
        for step in 0..60 {
            let off = (step as f32 / 2.0).ceil() * r * if step % 2 == 0 { 1.0 } else { -1.0 };
            let clear = placed.iter().all(|&j| {
                let (dx, dy) = (xs[i] - xs[j], off - ys[j]);
                dx * dx + dy * dy >= min_d2 * 0.98
            });
            if clear {
                chosen = off;
                break;
            }
        }
        ys[i] = chosen;
        placed.push(i);
    }
    ys
}
