use crate::BORDER_W;
use eayui_core::{
    ActionId, CursorStyle, EayTheme, NodeId, Rgba, ScrollId, UiArena, div, text, text_medium,
    text_mono, text_semibold,
};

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

fn eval_expr(expr: &str, rows: &[Vec<String>], depth: u8) -> Result<f64, &'static str> {
    if depth > 12 {
        return Err("#CYCLE!");
    }
    let s = expr.trim();
    let upper = s.to_ascii_uppercase();
    for (name, op) in [
        ("SUM(", 0u8),
        ("AVG(", 1),
        ("AVERAGE(", 1),
        ("MIN(", 2),
        ("MAX(", 3),
        ("COUNT(", 4),
    ] {
        if upper.starts_with(name) && s.ends_with(')') {
            let inner = &s[name.len()..s.len() - 1];
            let nums = collect_range_numbers(inner, rows, depth)?;
            return Ok(match op {
                0 => nums.iter().sum(),
                1 => {
                    if nums.is_empty() {
                        0.0
                    } else {
                        nums.iter().sum::<f64>() / nums.len() as f64
                    }
                }
                2 => nums.iter().copied().fold(f64::INFINITY, f64::min).clamp(-1e12, 1e12),
                3 => nums.iter().copied().fold(f64::NEG_INFINITY, f64::max).clamp(-1e12, 1e12),
                _ => nums.len() as f64,
            });
        }
    }
    // Simple left-to-right arithmetic with + - * /
    eval_add_sub(s, rows, depth)
}

fn eval_add_sub(s: &str, rows: &[Vec<String>], depth: u8) -> Result<f64, &'static str> {
    let bytes = s.as_bytes();
    let mut split_at = None;
    let mut paren = 0i32;
    for (i, &b) in bytes.iter().enumerate().rev() {
        match b {
            b')' => paren += 1,
            b'(' => paren -= 1,
            b'+' | b'-' if paren == 0 && i > 0 => {
                split_at = Some((i, b));
                break;
            }
            _ => {}
        }
    }
    if let Some((idx, op)) = split_at {
        let lhs = eval_add_sub(&s[..idx], rows, depth)?;
        let rhs = eval_mul_div(&s[idx + 1..], rows, depth)?;
        return Ok(if op == b'+' { lhs + rhs } else { lhs - rhs });
    }
    eval_mul_div(s, rows, depth)
}

fn eval_mul_div(s: &str, rows: &[Vec<String>], depth: u8) -> Result<f64, &'static str> {
    let bytes = s.as_bytes();
    let mut split_at = None;
    let mut paren = 0i32;
    for (i, &b) in bytes.iter().enumerate().rev() {
        match b {
            b')' => paren += 1,
            b'(' => paren -= 1,
            b'*' | b'/' if paren == 0 && i > 0 => {
                split_at = Some((i, b));
                break;
            }
            _ => {}
        }
    }
    if let Some((idx, op)) = split_at {
        let lhs = eval_mul_div(&s[..idx], rows, depth)?;
        let rhs = eval_atom(&s[idx + 1..], rows, depth)?;
        if op == b'/' {
            if rhs.abs() < 1e-12 {
                return Err("#DIV/0!");
            }
            return Ok(lhs / rhs);
        }
        return Ok(lhs * rhs);
    }
    eval_atom(s, rows, depth)
}

fn eval_atom(s: &str, rows: &[Vec<String>], depth: u8) -> Result<f64, &'static str> {
    let t = s.trim();
    if t.starts_with('(') && t.ends_with(')') {
        return eval_expr(&t[1..t.len() - 1], rows, depth + 1);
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

/// Visual overrides for [`Spreadsheet`].
#[derive(Debug, Clone, Copy, Default)]
pub struct SpreadsheetStyle {
    /// Background surface override.
    pub bg: Option<Rgba>,
    /// Border colour override.
    pub border: Option<Rgba>,
    /// Corner radius override.
    pub radius: Option<f32>,
}

/// Resolved visual tokens for [`Spreadsheet`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedSpreadsheetStyle {
    /// Background surface.
    pub bg: Rgba,
    /// Border colour.
    pub border: Rgba,
    /// Corner radius.
    pub radius: f32,
}

/// Resolves theme tokens for [`Spreadsheet`].
#[must_use]
pub fn resolve_spreadsheet_style(
    theme: &EayTheme,
    style: SpreadsheetStyle,
) -> ResolvedSpreadsheetStyle {
    ResolvedSpreadsheetStyle {
        bg: style.bg.unwrap_or(theme.colors.surface),
        border: style.border.unwrap_or(theme.colors.border),
        radius: style.radius.unwrap_or(theme.radius.lg),
    }
}

/// GPU editable spreadsheet grid with formula bar (`fx`) and pure-Rust formula evaluation.
pub struct Spreadsheet<'a> {
    rows: &'a [Vec<String>],
    active_row: usize,
    active_col: usize,
    editing: bool,
    scroll_x_id: ScrollId,
    col_width: f32,
    on_cell_click_base: Option<ActionId>,
    on_formula_click: Option<ActionId>,
    on_preset_base: Option<ActionId>,
    style: SpreadsheetStyle,
}

impl<'a> Spreadsheet<'a> {
    /// Creates a new [`Spreadsheet`] over `rows`.
    pub fn new(rows: &'a [Vec<String>]) -> Self {
        Self {
            rows,
            active_row: 0,
            active_col: 0,
            editing: false,
            scroll_x_id: 0x5350_0001,
            col_width: 112.0,
            on_cell_click_base: None,
            on_formula_click: None,
            on_preset_base: None,
            style: SpreadsheetStyle::default(),
        }
    }

    /// Sets the currently active `(row, col)` cell.
    pub fn active_cell(mut self, row: usize, col: usize) -> Self {
        self.active_row = row;
        self.active_col = col;
        self
    }

    /// Marks the active cell / formula bar as actively capturing keyboard input.
    pub fn editing(mut self, editing: bool) -> Self {
        self.editing = editing;
        self
    }

    /// Sets the horizontal scroll ID for wide spreadsheets.
    pub fn scroll_x_id(mut self, id: ScrollId) -> Self {
        self.scroll_x_id = id;
        self
    }

    /// Sets column width in logical pixels.
    pub fn col_width(mut self, w: f32) -> Self {
        self.col_width = w.max(68.0);
        self
    }

    /// Sets base [`ActionId`] for clicking cell `(r, c)` (`base + r * cols + c`).
    pub fn on_cell_click_base(mut self, base: ActionId) -> Self {
        self.on_cell_click_base = Some(base);
        self
    }

    /// Sets [`ActionId`] for focusing the formula bar.
    pub fn on_formula_click(mut self, action: ActionId) -> Self {
        self.on_formula_click = Some(action);
        self
    }

    /// Sets base [`ActionId`] for quick formula presets (`0 = =SUM`, `1 = =AVG`, `2 = Reset`).
    pub fn on_preset_base(mut self, base: ActionId) -> Self {
        self.on_preset_base = Some(base);
        self
    }

    /// Applies style overrides.
    pub fn style(mut self, style: SpreadsheetStyle) -> Self {
        self.style = style;
        self
    }

    /// Builds the spreadsheet widget into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let s = resolve_spreadsheet_style(theme, self.style);
        if self.editing {
            arena.set_text_capture(true);
        }
        let col_count = self.rows.iter().map(Vec::len).max().unwrap_or(5).max(1);
        let row_num_w = 38.0;
        let grid_w = row_num_w + col_count as f32 * self.col_width;

        let active_ref = format!("{}{}", col_index_to_label(self.active_col), self.active_row + 1);
        let active_raw = self
            .rows
            .get(self.active_row)
            .and_then(|r| r.get(self.active_col))
            .map(String::as_str)
            .unwrap_or("");
        let active_eval = evaluate_formula(active_raw, self.rows);

        // Formula bar
        let mut fx_input = div()
            .row()
            .grow(1.0)
            .h(28.0)
            .px(8.0)
            .items_center()
            .rounded(theme.radius.sm)
            .bg(c.canvas)
            .border(
                if self.editing { 1.5 } else { BORDER_W },
                if self.editing { c.accent } else { s.border },
            )
            .cursor(CursorStyle::Text)
            .child(text_mono(
                arena,
                if self.editing {
                    format!("{active_raw}|")
                } else if active_raw.is_empty() {
                    "Type a value or =SUM(B2:B5)...".to_string()
                } else {
                    active_raw.to_string()
                },
                if active_raw.is_empty() && !self.editing { c.text_muted } else { c.text },
                11.5,
            ));
        if let Some(act) = self.on_formula_click {
            fx_input = fx_input.on_click(act);
        }

        let mut quick_chips = Vec::new();
        if let Some(base) = self.on_preset_base {
            for (idx, lbl) in ["=SUM", "=AVG", "Reset"].iter().enumerate() {
                quick_chips.push(
                    div()
                        .px(7.0)
                        .py(4.0)
                        .rounded(theme.radius.sm)
                        .bg(c.canvas)
                        .hover_bg(c.hover)
                        .border(BORDER_W, s.border)
                        .on_click(base + idx as ActionId)
                        .child(text_mono(arena, *lbl, c.text_muted, 10.0))
                        .build(arena),
                );
            }
        }

        let formula_bar = div()
            .row()
            .w_full()
            .items_center()
            .gap(6.0)
            .px(10.0)
            .py(8.0)
            .bg(s.bg)
            .border(BORDER_W, s.border)
            .child(
                div()
                    .w(44.0)
                    .h(28.0)
                    .row()
                    .items_center()
                    .justify_center()
                    .rounded(theme.radius.sm)
                    .bg(c.accent.with_alpha(0.14))
                    .child(text_mono(arena, active_ref, c.accent, 11.5))
                    .build(arena),
            )
            .child(text_mono(arena, "fx", c.text_muted, 11.5))
            .child(fx_input.build(arena))
            .children(quick_chips)
            .build(arena);

        // Column headers
        let mut header_cells = vec![
            div()
                .w(row_num_w)
                .h(26.0)
                .shrink_0()
                .bg(c.canvas)
                .border(BORDER_W, s.border.with_alpha(0.6))
                .build(arena),
        ];
        for ci in 0..col_count {
            let is_col_sel = ci == self.active_col;
            header_cells.push(
                div()
                    .w(self.col_width)
                    .h(26.0)
                    .shrink_0()
                    .row()
                    .items_center()
                    .justify_center()
                    .bg(if is_col_sel { c.accent.with_alpha(0.14) } else { c.canvas })
                    .border(BORDER_W, s.border.with_alpha(0.6))
                    .child(text_mono(
                        arena,
                        col_index_to_label(ci),
                        if is_col_sel { c.accent } else { c.text_muted },
                        10.5,
                    ))
                    .build(arena),
            );
        }

        let mut grid_rows = vec![div().row().w(grid_w).children(header_cells).build(arena)];

        let mut numeric_sum = 0.0_f64;
        let mut numeric_count = 0usize;

        for (ri, row) in self.rows.iter().enumerate() {
            let is_row_sel = ri == self.active_row;
            let mut cells = vec![
                div()
                    .w(row_num_w)
                    .h(30.0)
                    .shrink_0()
                    .row()
                    .items_center()
                    .justify_center()
                    .bg(if is_row_sel { c.accent.with_alpha(0.14) } else { c.canvas })
                    .border(BORDER_W, s.border.with_alpha(0.55))
                    .child(text_mono(
                        arena,
                        format!("{}", ri + 1),
                        if is_row_sel { c.accent } else { c.text_muted },
                        10.5,
                    ))
                    .build(arena),
            ];
            for ci in 0..col_count {
                let raw = row.get(ci).map(String::as_str).unwrap_or("");
                let is_formula = raw.trim().starts_with('=');
                let val_str = evaluate_formula(raw, self.rows);
                if let Ok(n) = val_str.replace(',', "").parse::<f64>() {
                    numeric_sum += n;
                    numeric_count += 1;
                }
                let is_num = val_str.replace(',', "").parse::<f64>().is_ok();
                let is_err = val_str.starts_with('#');
                let is_active = ri == self.active_row && ci == self.active_col;

                let cell_txt = if is_active && self.editing {
                    format!("{raw}|")
                } else {
                    val_str
                };
                let txt_col = if is_err {
                    c.danger
                } else if is_formula {
                    c.accent
                } else if ri == 0 {
                    c.text
                } else {
                    c.text
                };
                let text_node = if ri == 0 {
                    text_semibold(arena, cell_txt, txt_col, 11.5)
                } else if is_num || is_formula {
                    text_mono(arena, cell_txt, txt_col, 11.5)
                } else {
                    text(arena, cell_txt, txt_col, 11.5)
                };

                let mut cell = div()
                    .w(self.col_width)
                    .h(30.0)
                    .shrink_0()
                    .clip()
                    .row()
                    .items_center()
                    .justify_between()
                    .px(8.0)
                    .bg(if is_active {
                        c.accent.with_alpha(0.12)
                    } else if ri == 0 {
                        c.hover.with_alpha(0.45)
                    } else {
                        s.bg
                    })
                    .hover_bg(c.hover)
                    .border(
                        if is_active { 1.5 } else { BORDER_W },
                        if is_active { c.accent } else { s.border.with_alpha(0.45) },
                    )
                    .cursor(CursorStyle::Text)
                    .child(if is_num && ri > 0 {
                        div().row().w_full().justify_end().child(text_node).build(arena)
                    } else {
                        text_node
                    });
                if let Some(base) = self.on_cell_click_base {
                    cell = cell.on_click(base + (ri * col_count + ci) as ActionId);
                }
                cells.push(cell.build(arena));
            }
            grid_rows.push(div().row().w(grid_w).children(cells).build(arena));
        }

        let scroll_grid = div()
            .col()
            .w_full()
            .scroll_x(self.scroll_x_id)
            .child(div().col().w(grid_w).shrink_0().children(grid_rows).build(arena))
            .build(arena);

        let footer = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .px(10.0)
            .py(6.0)
            .bg(c.canvas)
            .border(BORDER_W, s.border)
            .child(text_medium(
                arena,
                format!("Result: {active_eval}"),
                c.text,
                11.0,
            ))
            .child(text_mono(
                arena,
                format!("Numeric cells: {numeric_count} · Total Sum: {numeric_sum:.1}"),
                c.text_muted,
                10.5,
            ))
            .build(arena);

        div()
            .col()
            .w_full()
            .clip()
            .rounded(s.radius)
            .border(BORDER_W, s.border)
            .bg(s.bg)
            .child(formula_bar)
            .child(scroll_grid)
            .child(footer)
            .build(arena)
    }
}
