//! Pure-Rust A1-style formula engine used by [`Spreadsheet`](super::Spreadsheet).

/// Converts a zero-based column index into spreadsheet column letters (`0 -> "A"`, `25 -> "Z"`).
#[must_use]
pub fn col_index_to_label(col: usize) -> String {
    let mut n = col;
    let mut out = String::new();
    loop {
        let ch = (b'A' + (n % 26) as u8) as char;
        out.insert(0, ch);
        if n < 26 {
            break;
        }
        n = n / 26 - 1;
    }
    out
}

/// Parses an A1-style cell reference (e.g. `"B2"`) into `(row_idx, col_idx)`.
#[must_use]
pub fn parse_cell_ref(token: &str) -> Option<(usize, usize)> {
    let t = token.trim();
    let split = t.find(|c: char| c.is_ascii_digit())?;
    let (letters, digits) = t.split_at(split);
    if letters.is_empty() || digits.is_empty() {
        return None;
    }
    let mut col = 0usize;
    for b in letters.bytes() {
        if !b.is_ascii_alphabetic() {
            return None;
        }
        col = col * 26 + (b.to_ascii_uppercase() - b'A') as usize + 1;
    }
    let row = digits.parse::<usize>().ok()?;
    if row == 0 || col == 0 {
        return None;
    }
    Some((row - 1, col - 1))
}

type Eval = Result<f64, &'static str>;

fn collect_range_numbers(
    range_str: &str,
    rows: &[Vec<String>],
    depth: u8,
) -> Result<Vec<f64>, &'static str> {
    let mut vals = Vec::new();
    for part in range_str.split(',') {
        let part = part.trim();
        if let Some((a, b)) = part.split_once(':') {
            let (Some((r0, c0)), Some((r1, c1))) = (parse_cell_ref(a), parse_cell_ref(b)) else {
                return Err("#REF!");
            };
            for r in r0.min(r1)..=r0.max(r1) {
                for c in c0.min(c1)..=c0.max(c1) {
                    if let Some(v) = eval_cell_number(rows, r, c, depth + 1)? {
                        vals.push(v);
                    }
                }
            }
        } else if let Some((r, c)) = parse_cell_ref(part) {
            if let Some(v) = eval_cell_number(rows, r, c, depth + 1)? {
                vals.push(v);
            }
        } else if let Ok(num) = part.parse::<f64>() {
            vals.push(num);
        }
    }
    Ok(vals)
}

fn eval_cell_number(
    rows: &[Vec<String>],
    r: usize,
    c: usize,
    depth: u8,
) -> Result<Option<f64>, &'static str> {
    if depth > 12 {
        return Err("#CYCLE!");
    }
    let Some(raw) = rows.get(r).and_then(|row| row.get(c)) else {
        return Ok(None);
    };
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    if let Some(expr) = trimmed.strip_prefix('=') {
        Ok(Some(eval_expr(expr, rows, depth + 1)?))
    } else {
        Ok(trimmed.replace(',', "").parse::<f64>().ok())
    }
}

fn eval_expr(expr: &str, rows: &[Vec<String>], depth: u8) -> Eval {
    if depth > 12 {
        return Err("#CYCLE!");
    }
    eval_binary(expr.trim(), rows, depth, b"+-")
}

/// Splits on the right-most top-level operator in `ops` (left-associative), skipping unary signs.
fn eval_binary(s: &str, rows: &[Vec<String>], depth: u8, ops: &[u8]) -> Eval {
    let bytes = s.as_bytes();
    let mut paren = 0i32;
    for i in (1..bytes.len()).rev() {
        match bytes[i] {
            b')' => paren += 1,
            b'(' => paren -= 1,
            b if paren == 0 && ops.contains(&b) => {
                let prev = s[..i].trim_end().bytes().last();
                if matches!(prev, None | Some(b'+' | b'-' | b'*' | b'/' | b'(')) {
                    continue; // unary sign, not a binary operator
                }
                let lhs = eval_binary(&s[..i], rows, depth, ops)?;
                let rhs_src = &s[i + 1..];
                return match b {
                    b'+' => Ok(lhs + eval_binary(rhs_src, rows, depth, b"*/")?),
                    b'-' => Ok(lhs - eval_binary(rhs_src, rows, depth, b"*/")?),
                    b'*' => Ok(lhs * eval_atom(rhs_src, rows, depth)?),
                    _ => {
                        let rhs = eval_atom(rhs_src, rows, depth)?;
                        if rhs.abs() < 1e-12 {
                            Err("#DIV/0!")
                        } else {
                            Ok(lhs / rhs)
                        }
                    }
                };
            }
            _ => {}
        }
    }
    if ops == b"+-" {
        eval_binary(s, rows, depth, b"*/")
    } else {
        eval_atom(s, rows, depth)
    }
}

fn eval_atom(s: &str, rows: &[Vec<String>], depth: u8) -> Eval {
    let t = s.trim();
    if let Some(rest) = t.strip_prefix('-') {
        return Ok(-eval_atom(rest, rows, depth)?);
    }
    if let Some(rest) = t.strip_prefix('+') {
        return eval_atom(rest, rows, depth);
    }
    if t.starts_with('(') && t.ends_with(')') {
        return eval_expr(&t[1..t.len() - 1], rows, depth + 1);
    }
    let upper = t.to_ascii_uppercase();
    for (name, op) in [
        ("SUM(", 0u8),
        ("AVG(", 1),
        ("AVERAGE(", 1),
        ("MIN(", 2),
        ("MAX(", 3),
        ("COUNT(", 4),
    ] {
        if upper.starts_with(name) && t.ends_with(')') {
            let nums = collect_range_numbers(&t[name.len()..t.len() - 1], rows, depth)?;
            if nums.is_empty() {
                return Ok(0.0);
            }
            return Ok(match op {
                0 => nums.iter().sum(),
                1 => nums.iter().sum::<f64>() / nums.len() as f64,
                2 => nums.iter().copied().fold(f64::INFINITY, f64::min),
                3 => nums.iter().copied().fold(f64::NEG_INFINITY, f64::max),
                _ => nums.len() as f64,
            });
        }
    }
    if let Some((r, c)) = parse_cell_ref(t) {
        return Ok(eval_cell_number(rows, r, c, depth + 1)?.unwrap_or(0.0));
    }
    t.replace(',', "").parse::<f64>().map_err(|_| "#ERR!")
}

/// Evaluates a raw cell string (`"=SUM(B2:B5)"` or literal text) against `rows`.
#[must_use]
pub fn evaluate_formula(raw: &str, rows: &[Vec<String>]) -> String {
    let trimmed = raw.trim();
    let Some(expr) = trimmed.strip_prefix('=') else {
        return raw.to_string();
    };
    match eval_expr(expr, rows, 0) {
        Ok(val) => {
            if !val.is_finite() {
                "#ERR!".to_string()
            } else if (val - val.round()).abs() < 1e-6 {
                format!("{:.0}", val.round())
            } else {
                format!("{val:.2}")
            }
        }
        Err(code) => code.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid() -> Vec<Vec<String>> {
        [
            ["10", "2", "=A1*B1"],
            ["5", "0", "=A2+A1"],
            ["x", "", "=C3"],
        ]
        .iter()
        .map(|r| r.iter().map(|c| (*c).to_string()).collect())
        .collect()
    }

    #[test]
    fn column_labels_round_trip() {
        assert_eq!(col_index_to_label(0), "A");
        assert_eq!(col_index_to_label(25), "Z");
        assert_eq!(col_index_to_label(26), "AA");
        assert_eq!(col_index_to_label(701), "ZZ");
        assert_eq!(col_index_to_label(702), "AAA");
        assert_eq!(parse_cell_ref("aa10"), Some((9, 26)));
        assert_eq!(parse_cell_ref("A0"), None);
        assert_eq!(parse_cell_ref("12"), None);
        assert_eq!(parse_cell_ref("A$1"), None);
    }

    #[test]
    fn arithmetic_precedence_and_signs() {
        let g = grid();
        let e = |f: &str| evaluate_formula(f, &g);
        assert_eq!(e("=1+2*3"), "7");
        assert_eq!(e("=2-3-4"), "-5");
        assert_eq!(e("=8/2/2"), "2");
        assert_eq!(e("=(1+2)*3"), "9");
        assert_eq!(e("=2*-3"), "-6");
        assert_eq!(e("=-A1+1"), "-9");
        assert_eq!(e("=1/3"), "0.33");
        assert_eq!(e("=A1/B2"), "#DIV/0!");
        assert_eq!(e("=foo"), "#ERR!");
        assert_eq!(e("plain text"), "plain text");
    }

    #[test]
    fn functions_compose_with_arithmetic() {
        let g = grid();
        let e = |f: &str| evaluate_formula(f, &g);
        assert_eq!(e("=SUM(A1:A2)"), "15");
        assert_eq!(e("=SUM(A1)+SUM(A2)"), "15");
        assert_eq!(e("=SUM(A1:A2)+1"), "16");
        assert_eq!(e("=AVG(A1:B2)"), "4.25");
        assert_eq!(e("=MAX(A1:A3)-MIN(A1:A3)"), "5");
        assert_eq!(e("=COUNT(A1:B3)"), "4");
        assert_eq!(e("=MIN()"), "0");
        assert_eq!(e("=SUM(C1:C2)"), "35");
        assert_eq!(e("=SUM(A1:ZZ)"), "#REF!");
    }

    #[test]
    fn self_reference_reports_cycle() {
        assert_eq!(evaluate_formula("=C3", &grid()), "#CYCLE!");
    }
}
