//! Index narrowing for native-query sources (phase 139, step 139.2; item
//! M161).
//!
//! One `AND`-ed criterion can narrow a source table before execution: an
//! exact equality on a plain field maps to the port's index lookup. The
//! narrowed rows are still filtered by the expression engine, so a
//! mis-parse can only cost the optimization, never correctness — but the
//! parser is deliberately strict and answers `None` outside the exact
//! `<field> = <literal>` shape.

use std::rc::Rc;

use crate::native_exec::{NativeExecError, RowSource};
use crate::query_criteria::{Predicate, parse_predicate};
use crate::schema::{FieldValue, TableDef};

/// The plain field and value of an exact equality criterion, when the
/// criterion is `<field> = <literal>` (optionally table-qualified).
pub(crate) fn simple_equality(
    criteria: &str,
    table: &TableDef,
    table_name: &str,
) -> Option<(String, FieldValue)> {
    let (left, right) = criteria.split_once('=')?;
    let left = left.trim();
    // `<=`, `>=`, `<>` / `!=` are not equalities.
    if left.ends_with(['<', '>', '!']) || right.trim_start().starts_with('=') {
        return None;
    }
    let (qualifier, field_token) = match left.rsplit_once('.') {
        Some((qualifier, field)) => (Some(qualifier.trim().trim_matches(['[', ']'])), field),
        None => (None, left),
    };
    if let Some(qualifier) = qualifier
        && !qualifier.eq_ignore_ascii_case(table_name)
    {
        return None;
    }
    let field_name = field_token.trim().trim_matches(['[', ']']);
    let field = table
        .fields
        .iter()
        .find(|field| field.name.eq_ignore_ascii_case(field_name))?;
    let predicate = parse_predicate(&format!("={}", right.trim()), field_name, field).ok()?;
    match predicate {
        Predicate::Equal(value) => Some((field.name.clone(), value)),
        _ => None,
    }
}

/// The plain field and inclusive bounds of a simple ordered comparison
/// (`<field> <= <literal>` and its three siblings), phase 144 step 144.2.
/// A strict `<`/`>` widens to the inclusive bound: the expression engine
/// still filters the returned rows, so the index result stays a superset
/// (never a wrong answer).
pub(crate) fn simple_range(
    criteria: &str,
    table: &TableDef,
    table_name: &str,
) -> Option<(String, Option<FieldValue>, Option<FieldValue>)> {
    let criteria = criteria.trim();
    let mut split: Option<(usize, &str, usize)> = None;
    for (op, length) in [("<=", 2), (">=", 2), ("<", 1), (">", 1)] {
        if let Some(at) = criteria.find(op)
            && split.is_none_or(|(best, _, _)| at < best)
        {
            split = Some((at, op, length));
        }
    }
    let (at, op, length) = split?;
    let left = criteria[..at].trim();
    let right = criteria[at + length..].trim();
    if right.is_empty() || right.contains(['<', '>', '=']) {
        return None;
    }
    let (qualifier, field_token) = match left.rsplit_once('.') {
        Some((qualifier, field)) => (Some(qualifier.trim().trim_matches(['[', ']'])), field),
        None => (None, left),
    };
    if let Some(qualifier) = qualifier
        && !qualifier.eq_ignore_ascii_case(table_name)
    {
        return None;
    }
    let field_name = field_token.trim().trim_matches(['[', ']']);
    let field = table
        .fields
        .iter()
        .find(|field| field.name.eq_ignore_ascii_case(field_name))?;
    let predicate = parse_predicate(&format!("{op}{right}"), field_name, field).ok()?;
    match predicate {
        Predicate::Less(value) | Predicate::LessEqual(value) => {
            Some((field.name.clone(), None, Some(value)))
        }
        Predicate::Greater(value) | Predicate::GreaterEqual(value) => {
            Some((field.name.clone(), Some(value), None))
        }
        _ => None,
    }
}

/// The `WHERE` tail of a simple single-table `SELECT`, when one exists
/// (phase 139, step 139.2; item M161; ASCII-safe tokenizing phase 151,
/// item M168). Joins, subqueries and `OR` stay on the full materialization
/// path.
#[cfg(feature = "sql-engine")]
pub(crate) fn where_equality(sql: &str) -> Option<&str> {
    // Tokens are ASCII words outside quoted regions, with their byte spans
    // in the original text. ASCII lowercasing never changes byte lengths,
    // so the spans stay valid on any UTF-8 input (M168).
    let tokens = sql_tokens(sql);
    if tokens
        .iter()
        .any(|(_, _, token)| token == "join" || token == "union")
    {
        return None;
    }
    let at = tokens.iter().position(|(_, _, token)| token == "where")?;
    let tail = sql[tokens[at].1..].trim().trim_end_matches(';');
    let tail_tokens = &tokens[at + 1..];
    if tail_tokens
        .iter()
        .any(|(_, _, token)| matches!(token.as_str(), "or" | "select" | "join" | "union" | "where"))
    {
        return None;
    }
    Some(tail)
}

/// ASCII-word tokens outside quoted regions, as `(start, end, lowercase)`
/// byte spans of the original statement.
#[cfg(feature = "sql-engine")]
fn sql_tokens(sql: &str) -> Vec<(usize, usize, String)> {
    let bytes = sql.as_bytes();
    let mut tokens = Vec::new();
    let mut index = 0;
    while index < bytes.len() {
        let byte = bytes[index];
        if matches!(byte, b'\'' | b'"' | b'`' | b'[') {
            let close = if byte == b'[' { b']' } else { byte };
            index += 1;
            while index < bytes.len() {
                if bytes[index] == close {
                    if close != b']' && bytes.get(index + 1) == Some(&close) {
                        index += 2;
                        continue;
                    }
                    index += 1;
                    break;
                }
                index += 1;
            }
            continue;
        }
        if byte.is_ascii_alphanumeric() || byte == b'_' {
            let start = index;
            while index < bytes.len()
                && (bytes[index].is_ascii_alphanumeric() || bytes[index] == b'_')
            {
                index += 1;
            }
            tokens.push((start, index, sql[start..index].to_ascii_lowercase()));
            continue;
        }
        index += 1;
    }
    tokens
}

/// The rows of one native-query source, narrowed through a physical index
/// when a simple equality or ordered comparison matches (phase 144, step
/// 144.2; item M164): the join's driving side is read as its candidate set
/// instead of the whole table. A driver without the seam, or a criterion
/// outside the simple shapes, falls back to the full read.
impl crate::core::Core {
    pub(crate) fn narrowed_source_rows(
        &self,
        source: &TableDef,
        criteria: &[String],
    ) -> Result<Vec<Vec<FieldValue>>, crate::port::PortError> {
        for criteria in criteria {
            if let Some((field, value)) = simple_equality(criteria, source, &source.name) {
                match self.port.read_matching_rows(&source.name, &field, &value) {
                    Ok(Some(rows)) => return Ok(rows),
                    // Only "no applicable index" falls back to the scan;
                    // a reader error is corruption (M170).
                    Ok(None) => {}
                    Err(error) => return Err(error),
                }
            }
            if let Some((field, low, high)) = simple_range(criteria, source, &source.name) {
                match self
                    .port
                    .read_range_rows(&source.name, &field, low.as_ref(), high.as_ref())
                {
                    Ok(Some(rows)) => return Ok(rows),
                    Ok(None) => {}
                    Err(error) => return Err(error),
                }
            }
        }
        self.port.read_rows(
            &source.name,
            crate::port::RowRange {
                start: 0,
                len: usize::MAX,
            },
        )
    }
}

/// The core's lazy row access for native queries (phase 154, item M175):
/// scans apply the existing criteria narrowing, equality probes go through
/// the port's physical index seam and errors propagate as precise source
/// failures instead of falling back to a scan.
pub(crate) struct CoreRowSource<'a> {
    core: &'a crate::core::Core,
    criteria: &'a [String],
}

impl<'a> CoreRowSource<'a> {
    pub(crate) fn new(core: &'a crate::core::Core, criteria: &'a [String]) -> Self {
        Self { core, criteria }
    }
}

impl RowSource for CoreRowSource<'_> {
    fn rows(&mut self, table: &TableDef) -> Result<Rc<Vec<Vec<FieldValue>>>, NativeExecError> {
        self.core
            .narrowed_source_rows(table, self.criteria)
            .map(Rc::new)
            .map_err(|error| NativeExecError::SourceRead {
                table: table.name.clone(),
                detail: error.to_string(),
            })
    }

    fn rows_matching(
        &mut self,
        table: &TableDef,
        column: &str,
        value: &FieldValue,
    ) -> Result<Option<Rc<Vec<Vec<FieldValue>>>>, NativeExecError> {
        self.core
            .port
            .read_matching_rows(&table.name, column, value)
            .map(|rows| rows.map(Rc::new))
            .map_err(|error| NativeExecError::SourceRead {
                table: table.name.clone(),
                detail: format!("index read failed: {error}"),
            })
    }

    fn row_estimate(&mut self, table: &TableDef) -> usize {
        let narrowed = self.criteria.iter().any(|criterion| {
            simple_equality(criterion, table, &table.name).is_some()
                || simple_range(criterion, table, &table.name).is_some()
        });
        if narrowed {
            return 0;
        }
        self.core.port.row_count(&table.name).unwrap_or(usize::MAX)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schema::{FieldDef, FieldKind, NumericKind};

    fn table() -> TableDef {
        TableDef::new(
            "People",
            vec![
                FieldDef::new("id", FieldKind::Number(NumericKind::LongInteger)),
                FieldDef::new("name", FieldKind::Text { max_len: 20 }),
            ],
        )
    }

    #[test]
    fn plain_and_qualified_equalities_are_recognized() {
        let table = table();
        assert_eq!(
            simple_equality("[id] = 17", &table, "People"),
            Some(("id".to_owned(), FieldValue::Integer(17)))
        );
        assert_eq!(
            simple_equality("[People].[id]=17", &table, "People"),
            Some(("id".to_owned(), FieldValue::Integer(17)))
        );
        assert_eq!(
            simple_equality("[name] = \"Ada\"", &table, "People"),
            Some(("name".to_owned(), FieldValue::Text("Ada".to_owned())))
        );
    }

    #[cfg(feature = "sql-engine")]
    #[test]
    fn only_simple_single_table_wheres_narrow() {
        assert_eq!(
            where_equality("SELECT * FROM a WHERE idx = 42;"),
            Some("idx = 42")
        );
        assert_eq!(
            where_equality("select * from a where a.idx = 42"),
            Some("a.idx = 42")
        );
        assert!(where_equality("SELECT * FROM a JOIN b ON a.id = b.id WHERE a.idx = 42").is_none());
        assert!(where_equality("SELECT * FROM a WHERE idx = 42 OR idx = 7").is_none());
        assert!(where_equality("SELECT * FROM a").is_none());
    }

    #[test]
    fn where_detection_is_ascii_safe_and_whitespace_aware() {
        // `İ` lowercases to a longer UTF-8 sequence; a byte offset computed
        // on the lowercased text would slice the original mid-character.
        assert_eq!(
            where_equality("SELECT * FROM İTable WHERE idx = 42"),
            Some("idx = 42")
        );
        // Multiline statements tokenize on any ASCII whitespace.
        assert_eq!(
            where_equality("SELECT *\nFROM a\nWHERE idx = 42\n"),
            Some("idx = 42")
        );
        assert_eq!(
            where_equality("SELECT *\nFROM a\nJOIN b ON a.id = b.id\nWHERE idx = 42"),
            None
        );
        assert_eq!(
            where_equality("SELECT * FROM a WHERE idx = 42\nOR idx = 7"),
            None
        );
        assert_eq!(
            where_equality("SELECT * FROM a WHERE idx = 42\nUNION SELECT * FROM b"),
            None
        );
        // A quoted `where` is data, not a clause keyword.
        assert_eq!(
            where_equality("SELECT * FROM a WHERE note = 'where x'"),
            Some("note = 'where x'")
        );
    }

    #[test]
    fn simple_ranges_extract_their_inclusive_bounds() {
        let table = table();
        assert_eq!(
            simple_range("[id] <= 17", &table, "People"),
            Some(("id".to_owned(), None, Some(FieldValue::Integer(17))))
        );
        assert_eq!(
            simple_range("People.id > 5", &table, "People"),
            Some(("id".to_owned(), Some(FieldValue::Integer(5)), None))
        );
        assert!(simple_range("id = 5", &table, "People").is_none());
        assert!(simple_range("[Orders].[id] < 5", &table, "People").is_none());
        assert!(simple_range("[missing] >= 5", &table, "People").is_none());
    }

    #[test]
    fn other_operators_and_foreign_tables_stay_on_the_scan_path() {
        let table = table();
        assert!(simple_equality("[id] > 17", &table, "People").is_none());
        assert!(simple_equality("[id] <= 17", &table, "People").is_none());
        assert!(simple_equality("[Orders].[id] = 17", &table, "People").is_none());
        assert!(simple_equality("[missing] = 17", &table, "People").is_none());
    }

    /// An index reader error is corruption, not "no index": it propagates
    /// instead of silently falling back to a full scan (M170).
    #[test]
    fn index_read_errors_propagate_instead_of_falling_back() {
        let table = table();
        let mut port = crate::port::MockPort::with_tables(vec![table.clone()]);
        port.with_row_data("People", vec![vec![FieldValue::Integer(1)]]);
        port.with_index_failure("bad leaf page");
        let mut core = crate::core::Core::new(Box::new(port));
        core.dispatch(crate::command::Command::OpenDatabase {
            path: "shop.mdb".into(),
            password: None,
            source: None,
        });
        let error = core
            .narrowed_source_rows(&table, &["id = 1".to_owned()])
            .expect_err("the corrupt index read must not become a scan");
        assert!(error.to_string().contains("bad leaf page"), "{error}");
    }
}
