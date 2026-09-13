//! Rendering of API responses to stdout.

use anyhow::{Context, Result};
use comfy_table::{ContentArrangement, Table, presets};
use serde_json::Value;

/// How to render a response body.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, clap::ValueEnum)]
pub enum OutputFormat {
    /// Indented JSON. Readable, and still valid JSON for downstream tools.
    #[default]
    Pretty,
    /// Single-line JSON, one object per invocation. Best for `jq` pipelines.
    Compact,
    /// A text table. Falls back to pretty JSON when the shape is not tabular.
    Table,
}

/// Render a scalar JSON value as a bare table cell, without JSON quoting.
fn cell_text(value: &Value) -> String {
    match value {
        Value::Null => String::new(),
        Value::String(text) => text.clone(),
        Value::Bool(flag) => flag.to_string(),
        Value::Number(number) => number.to_string(),
        // Nested arrays/objects have no sensible flat rendering, so they keep
        // their compact JSON form inside the cell.
        other => other.to_string(),
    }
}

/// Find the array of objects that a response is "really" about.
///
/// Most list endpoints wrap their payload in a single key, e.g.
/// `{"emails": [...]}` or `{"templates": [...]}`. This digs one level in so
/// `--output table` works without the caller naming the key.
fn tabular_rows(value: &Value) -> Option<&Vec<Value>> {
    match value {
        Value::Array(rows) => Some(rows),
        Value::Object(map) => map
            .values()
            .find_map(|nested| matches!(nested, Value::Array(_)).then(|| nested.as_array())?),
        _ => None,
    }
}

/// Build a table from an array of JSON objects.
///
/// Columns are the union of every row's keys, in first-seen order, so rows
/// with missing fields still line up.
fn build_table(rows: &[Value]) -> Option<Table> {
    // A table only makes sense when the rows are objects.
    if rows.is_empty() || !rows.iter().all(Value::is_object) {
        return None;
    }

    let mut columns: Vec<&str> = Vec::new();
    for row in rows {
        let Some(map) = row.as_object() else { continue };
        for key in map.keys() {
            if !columns.iter().any(|existing| existing == key) {
                columns.push(key);
            }
        }
    }

    let mut table = Table::new();
    table
        .load_style(presets::UTF8_HORIZONTAL_ONLY)
        .set_content_arrangement(ContentArrangement::Dynamic)
        .set_header(&columns);

    for row in rows {
        let Some(map) = row.as_object() else { continue };
        // `Vec::with_capacity` because the row width is known up front.
        let mut cells = Vec::with_capacity(columns.len());
        for column in &columns {
            cells.push(map.get(*column).map_or_else(String::new, cell_text));
        }
        table.add_row(cells);
    }

    Some(table)
}

/// Render `value` to stdout in the requested format.
///
/// # Arguments
///
/// * `value` - The `data` payload returned by the API
/// * `format` - The rendering style chosen on the command line
///
/// # Returns
///
/// `Ok(())` once the value has been written to stdout.
///
/// # Errors
///
/// Returns an error only if the value cannot be re-serialized, which in
/// practice cannot happen for an already-parsed [`Value`].
pub fn render(value: &Value, format: OutputFormat) -> Result<()> {
    // Both the `Pretty` arm and the `Table` fallback need this, so it is
    // computed through one closure rather than duplicating the context string.
    let as_pretty_json = || serde_json::to_string_pretty(value).context("could not format the response as JSON");

    let text = match format {
        OutputFormat::Compact => value.to_string(),
        OutputFormat::Pretty => as_pretty_json()?,
        OutputFormat::Table => match tabular_rows(value).and_then(|rows| build_table(rows)) {
            Some(table) => table.to_string(),
            // Not tabular: fall back rather than printing nothing useful.
            None => as_pretty_json()?,
        },
    };

    println!("{text}");
    Ok(())
}

#[cfg(test)]
mod tests {
    // Test assertions rely on panicking to signal failure, which is exactly
    // what these restriction lints forbid in production code.
    #![allow(clippy::expect_used, clippy::panic)]

    use super::*;
    use serde_json::json;

    #[test]
    fn finds_rows_nested_under_a_single_key() {
        // Arrange
        let value = json!({"templates": [{"id": "a"}, {"id": "b"}]});

        // Act
        let rows = tabular_rows(&value);

        // Assert
        assert_eq!(rows.map(Vec::len), Some(2));
    }

    #[test]
    fn finds_rows_in_a_bare_array() {
        // Arrange
        let value = json!([{"id": "a"}]);

        // Act / Assert
        assert_eq!(tabular_rows(&value).map(Vec::len), Some(1));
    }

    #[test]
    fn scalar_response_has_no_rows() {
        // Arrange
        let value = json!({"succeeded": 1, "failed": 0});

        // Act / Assert
        assert!(tabular_rows(&value).is_none());
    }

    #[test]
    fn table_columns_are_the_union_of_row_keys() {
        // Arrange
        let rows = vec![json!({"a": 1}), json!({"b": 2})];

        // Act
        let table = build_table(&rows).expect("rows are objects, so a table must build");
        let rendered = table.to_string();

        // Assert
        assert!(rendered.contains('a') && rendered.contains('b'));
    }

    #[test]
    fn non_object_rows_do_not_produce_a_table() {
        // Arrange
        let rows = vec![json!("plain string")];

        // Act / Assert
        assert!(build_table(&rows).is_none());
    }

    #[test]
    fn strings_render_without_json_quotes() {
        // Arrange / Act / Assert
        assert_eq!(cell_text(&json!("hello")), "hello");
        assert_eq!(cell_text(&Value::Null), "");
        assert_eq!(cell_text(&json!(42)), "42");
    }
}
