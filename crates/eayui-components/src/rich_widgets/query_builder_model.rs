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

    /// Formats this rule as a readable SQL-like predicate clause.
    #[must_use]
    pub fn to_sql_clause(&self) -> String {
        let f = self.field.as_ref();
        let v = self.value.as_ref();
        let numeric = v.parse::<f64>().is_ok();
        let quoted = if numeric {
            v.to_string()
        } else {
            format!("'{v}'")
        };
        match self.operator {
            QueryOperator::Equals => format!("{f} = {quoted}"),
            QueryOperator::NotEquals => format!("{f} != {quoted}"),
            QueryOperator::Contains => format!("{f} ILIKE '%{v}%'"),
            QueryOperator::GreaterThan => format!("{f} > {quoted}"),
            QueryOperator::LessThan => format!("{f} < {quoted}"),
            QueryOperator::In => format!("{f} IN ({v})"),
        }
    }
}

/// Formats all enabled rules joined by `combinator` into a SQL `WHERE` clause.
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
}
