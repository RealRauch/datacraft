//! Data types of the SQL window (step 13.3, item H37; split from the
//! engine in step 31.2 so the snapshot vocabulary stays C-free).
//!
//! These types are part of the state and the wire in every build; only the
//! engine that *produces* a [`SqlResult`] sits behind this crate's
//! `sql-engine` feature (`rusqlite` is optional, step 76.4).
//!
//! Since phase 158 (step 158.1; item M185) a source is a definition plus a
//! [`WindowRows`] seam: the engine materialises one bounded window at a
//! time instead of accepting a whole-table vector.

use serde::{Deserialize, Serialize};

use crate::window_source::WindowRows;
use datacraft_types::{FieldValue, TableDef};

/// Columns plus positional rows of one SQL result.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SqlResult {
    /// Result column names in select order.
    pub columns: Vec<String>,
    /// Rows, positional to `columns`.
    pub rows: Vec<Vec<FieldValue>>,
}

/// One shadow-engine source: the table definition plus its windowed rows.
pub struct Source<'a> {
    /// Table (or file-owned view) definition.
    pub definition: &'a TableDef,
    /// Bounded row windows over the source.
    pub rows: &'a dyn WindowRows,
}

impl<'a> Source<'a> {
    /// Pairs a definition with its windowed row source.
    pub fn new(definition: &'a TableDef, rows: &'a dyn WindowRows) -> Self {
        Self { definition, rows }
    }
}
