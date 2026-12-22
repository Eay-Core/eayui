//! Data model and SQL formatter for [`super::QueryBuilder`].

use std::borrow::Cow;

/// Logical combinator joining active rules inside a [`super::QueryBuilder`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum QueryCombinator {
    /// Every enabled rule must match (`AND`).
    #[default]
    All,
    /// Any enabled rule may match (`OR`).
    Any,
}

impl QueryCombinator {
    /// Human-readable toggle badge label (`"ALL (AND)"` / `"ANY (OR)"`).
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::All => "ALL (AND)",
            Self::Any => "ANY (OR)",
        }
    }

    /// SQL conjunction keyword (`"AND"` or `"OR"`).
    #[must_use]
    pub const fn sql_keyword(self) -> &'static str {
        match self {
            Self::All => "AND",
            Self::Any => "OR",
        }
    }

    /// Toggles between [`QueryCombinator::All`] and [`QueryCombinator::Any`].
    #[must_use]
    pub const fn toggle(self) -> Self {
        match self {
            Self::All => Self::Any,
            Self::Any => Self::All,
        }
    }
}

/// Comparison operator for a single [`QueryRule`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum QueryOperator {
    /// Exact equality (`=`).
    #[default]
    Equals,
    /// Inequality (`!=`).
    NotEquals,
    /// Substring match (`CONTAINS` / `ILIKE`).
    Contains,
    /// Numeric / lexicographic greater-than (`>`).
    GreaterThan,
    /// Numeric / lexicographic less-than (`<`).
    LessThan,
    /// Set membership (`IN`).
    In,
}

impl QueryOperator {
    /// Compact operator chip label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Equals => "is",
            Self::NotEquals => "is not",
            Self::Contains => "contains",
            Self::GreaterThan => ">",
            Self::LessThan => "<",
            Self::In => "in",
        }
    }

    /// Cycles to the next comparison operator.
    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::Equals => Self::NotEquals,
            Self::NotEquals => Self::Contains,
            Self::Contains => Self::GreaterThan,
            Self::GreaterThan => Self::LessThan,
            Self::LessThan => Self::In,
            Self::In => Self::Equals,
        }
    }
}

/// A SQL `WHERE` clause paired with ordered bound parameter values (`$1`, `$2`, ...).
///
/// Use this output when executing queries against a database driver; reserve
/// [`format_query_sql`] for human-readable preview/display only.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParameterizedQuery {
    /// SQL `WHERE` clause containing `$1`, `$2`, ... placeholders.
    pub sql: String,
    /// Positional parameter values matching `$1..=$N`.
    pub params: Vec<String>,
}

fn is_safe_sql_ident(field: &str) -> bool {
    let mut chars = field.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    (first.is_ascii_alphabetic() || first == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

fn format_sql_ident(field: &str) -> String {
    if is_safe_sql_ident(field) {
        field.to_string()
    } else {
        format!("\"{}\"", field.replace('"', "\"\""))
    }
}

fn escape_sql_string(value: &str) -> String {
    format!("'{}'", value.replace('\'', "''"))
}

fn escape_like_pattern(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '%' => out.push_str("\\%"),
            '_' => out.push_str("\\_"),
            other => out.push(other),
        }
    }
    out
}

fn format_sql_literal(value: &str) -> String {
    let trimmed = value.trim();
    if !trimmed.is_empty() && trimmed.parse::<f64>().is_ok_and(f64::is_finite) {
        trimmed.to_string()
    } else {
        escape_sql_string(value)
    }
}

/// A single structured rule row (`field operator value`) inside [`super::QueryBuilder`].
#[derive(Debug, Clone)]
pub struct QueryRule<'a> {
    /// Target column or attribute name (e.g. `"plan"`, `"mrr"`, `"region"`).
    pub field: Cow<'a, str>,
    /// Comparison operator.
    pub operator: QueryOperator,
    /// Rule comparison value (e.g. `"enterprise"`, `"5000"`).
    pub value: Cow<'a, str>,
    /// Whether this rule participates in the active query.
    pub enabled: bool,
}

impl<'a> QueryRule<'a> {
    /// Creates an enabled [`QueryRule`].
    #[must_use]
    pub fn new(
        field: impl Into<Cow<'a, str>>,
        operator: QueryOperator,
        value: impl Into<Cow<'a, str>>,
    ) -> Self {
        Self {
            field: field.into(),
            operator,
            value: value.into(),
            enabled: true,
        }
    }

    /// Sets whether this rule is enabled.
    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Formats this rule as an escaped SQL predicate clause for display.
    ///
    /// For database execution, prefer [`QueryRule::to_parameterized_clause`] or
    /// [`format_query_parameterized`] so values are passed as bound parameters.
    #[must_use]
    pub fn to_sql_clause(&self) -> String {
        let f = format_sql_ident(self.field.as_ref());
        let v = self.value.as_ref();
        match self.operator {
            QueryOperator::Equals => format!("{f} = {}", format_sql_literal(v)),
            QueryOperator::NotEquals => format!("{f} != {}", format_sql_literal(v)),
            QueryOperator::Contains => {
                let pat = format!("%{}%", escape_like_pattern(v));
                format!("{f} ILIKE {} ESCAPE '\\'", escape_sql_string(&pat))
            }
            QueryOperator::GreaterThan => format!("{f} > {}", format_sql_literal(v)),
            QueryOperator::LessThan => format!("{f} < {}", format_sql_literal(v)),
            QueryOperator::In => {
                let items: Vec<String> = v
                    .split(',')
                    .map(str::trim)
                    .filter(|item| !item.is_empty())
                    .map(format_sql_literal)
                    .collect();
                if items.is_empty() {
                    "FALSE".to_string()
                } else {
                    format!("{f} IN ({})", items.join(", "))
                }
            }
        }
    }

    /// Formats this rule as a parameterized SQL predicate appending bound values to `params`.
    #[must_use]
    pub fn to_parameterized_clause(&self, params: &mut Vec<String>) -> String {
        let f = format_sql_ident(self.field.as_ref());
        let v = self.value.as_ref();
        match self.operator {
            QueryOperator::Equals => {
                params.push(v.to_string());
                format!("{f} = ${}", params.len())
            }
            QueryOperator::NotEquals => {
                params.push(v.to_string());
                format!("{f} != ${}", params.len())
            }
            QueryOperator::Contains => {
                params.push(format!("%{}%", escape_like_pattern(v)));
                format!("{f} ILIKE ${} ESCAPE '\\'", params.len())
            }
            QueryOperator::GreaterThan => {
                params.push(v.to_string());
                format!("{f} > ${}", params.len())
            }
            QueryOperator::LessThan => {
                params.push(v.to_string());
                format!("{f} < ${}", params.len())
            }
            QueryOperator::In => {
                let items: Vec<&str> = v
                    .split(',')
                    .map(str::trim)
                    .filter(|item| !item.is_empty())
                    .collect();
                if items.is_empty() {
                    "FALSE".to_string()
                } else {
                    let placeholders: Vec<String> = items
                        .into_iter()
                        .map(|item| {
                            params.push(item.to_string());
                            format!("${}", params.len())
                        })
                        .collect();
                    format!("{f} IN ({})", placeholders.join(", "))
                }
            }
        }
    }
}

/// Formats all enabled rules joined by `combinator` into an escaped SQL `WHERE` clause.
///
/// Intended for human-readable query previews and display. When executing queries against
/// a database, use [`format_query_parameterized`] so user-supplied values stay bound.
#[must_use]
pub fn format_query_sql(combinator: QueryCombinator, rules: &[QueryRule<'_>]) -> String {
    let active: Vec<String> = rules
        .iter()
        .filter(|r| r.enabled)
        .map(QueryRule::to_sql_clause)
        .collect();
    if active.is_empty() {
        return "WHERE TRUE  -- all records".to_string();
    }
    let sep = format!(" {} ", combinator.sql_keyword());
    format!("WHERE {}", active.join(&sep))
}

/// Formats all enabled rules joined by `combinator` into a [`ParameterizedQuery`] with
/// positional `$1`, `$2`, ... placeholders suitable for database execution.
#[must_use]
pub fn format_query_parameterized(
    combinator: QueryCombinator,
    rules: &[QueryRule<'_>],
) -> ParameterizedQuery {
    let mut params = Vec::new();
    let active: Vec<String> = rules
        .iter()
        .filter(|r| r.enabled)
        .map(|r| r.to_parameterized_clause(&mut params))
        .collect();
    if active.is_empty() {
        return ParameterizedQuery {
            sql: "WHERE TRUE".to_string(),
            params,
        };
    }
    let sep = format!(" {} ", combinator.sql_keyword());
    ParameterizedQuery {
        sql: format!("WHERE {}", active.join(&sep)),
        params,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_query_sql_respects_combinator_and_enabled_flags() {
        let rules = [
            QueryRule::new("plan", QueryOperator::Equals, "enterprise"),
            QueryRule::new("mrr", QueryOperator::GreaterThan, "2500"),
            QueryRule::new("region", QueryOperator::Contains, "eu").enabled(false),
        ];
        assert_eq!(
            format_query_sql(QueryCombinator::All, &rules),
            "WHERE plan = 'enterprise' AND mrr > 2500"
        );
        assert_eq!(
            format_query_sql(QueryCombinator::Any, &rules),
            "WHERE plan = 'enterprise' OR mrr > 2500"
        );
        assert_eq!(
            format_query_sql(QueryCombinator::All, &[]),
            "WHERE TRUE  -- all records"
        );
    }

    #[test]
    fn sql_display_escapes_quotes_wildcards_in_lists_and_unsafe_fields() {
        // #204: Single quotes doubled; injection attempt neutralized.
        let r1 = QueryRule::new(
            "name",
            QueryOperator::Equals,
            "O'Brien'; DROP TABLE users;--",
        );
        assert_eq!(
            r1.to_sql_clause(),
            "name = 'O''Brien''; DROP TABLE users;--'"
        );

        // Contains escapes %, _, and \.
        let r2 = QueryRule::new("note", QueryOperator::Contains, r"100%_raw\path's");
        assert_eq!(
            r2.to_sql_clause(),
            r"note ILIKE '%100\%\_raw\\path''s%' ESCAPE '\'"
        );

        // In splits, trims, escapes strings, keeps numbers, handles empty.
        let r3 = QueryRule::new("tag", QueryOperator::In, " a'b , 42 ,  ");
        assert_eq!(r3.to_sql_clause(), "tag IN ('a''b', 42)");
        let r4 = QueryRule::new("tag", QueryOperator::In, " , ");
        assert_eq!(r4.to_sql_clause(), "FALSE");

        // Unsafe field names are double-quoted with embedded quotes doubled.
        let r5 = QueryRule::new("user\"name; --", QueryOperator::Equals, "bob");
        assert_eq!(r5.to_sql_clause(), "\"user\"\"name; --\" = 'bob'");
    }

    #[test]
    fn format_query_parameterized_emits_bound_placeholders() {
        let rules = [
            QueryRule::new("plan", QueryOperator::Equals, "pro's"),
            QueryRule::new("note", QueryOperator::Contains, "50%_off"),
            QueryRule::new("region", QueryOperator::In, "us, eu"),
        ];
        let pq = format_query_parameterized(QueryCombinator::All, &rules);
        assert_eq!(
            pq.sql,
            r"WHERE plan = $1 AND note ILIKE $2 ESCAPE '\' AND region IN ($3, $4)"
        );
        assert_eq!(pq.params, vec!["pro's", r"%50\%\_off%", "us", "eu"]);
    }
}
