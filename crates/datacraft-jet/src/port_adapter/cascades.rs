//! Jet cascade execution (phase 107, step 107.1; roadmap §13(b)).
//!
//! The `MSysRelationships` cascade flags decide whether a parent-row
//! delete or parent-key update follows into the referencing child rows
//! or refuses. The decision itself is the shared core rule
//! (`datacraft_core::referential`); this module is its Jet mechanics:
//! plan the affected rows against a read-only view of the current file,
//! then execute every planned physical operation inside one writer
//! session — a refusal or a failing step leaves the file untouched.
//!
//! Planning works in storage space over a [`RowsSource`]: the port's
//! reader for the single-row commands (their execution state equals the
//! planning state) and a session reader over the writer's live bytes for
//! batch operations, whose operations apply sequentially — each one
//! plans against the state the previous ones produced.

mod planner;

use std::collections::BTreeMap;

use datacraft_core::port::{PortError, Relationship};
use datacraft_core::referential::orphan_reason;
use datacraft_core::schema::{FieldValue, TableDef};

use crate::error::StorageError;
use crate::jet::reader::Jet4TableReader;
use crate::jet::writer::Jet4Writer;
use crate::mapping::to_field_value;
use crate::types::StorageValue;

use super::{Jet4Port, map_open};

use planner::{Planner, PortSource, RowsSource, SessionSource};

pub(super) use planner::{CascadePlan, execute};

/// Deletes one row with its declared cascades (§13(b)). Without a
/// relationship targeting the table the delete stays plain.
pub(super) fn delete_row(
    port: &mut Jet4Port,
    table: &str,
    page: u32,
    row: usize,
) -> Result<(), PortError> {
    let relationships = port.relationships()?;
    let plan = if relationships
        .iter()
        .any(|r| r.related_table.eq_ignore_ascii_case(table))
    {
        let source = PortSource(port);
        let mut planner = Planner::new(&source, &relationships, port.tables.clone());
        let rows = source.table_rows(table)?;
        let image = rows
            .rows
            .get(row)
            .ok_or_else(|| out_of_range(table, row))?
            .clone();
        planner.plan_delete(table, &image)?;
        planner.plan.deletes.push((page, row));
        planner.plan
    } else {
        CascadePlan {
            deletes: vec![(page, row)],
            updates: Vec::new(),
        }
    };
    port.with_row_writer(|writer| execute(writer, &plan))
}

/// Updates one row with its declared cascades (§13(b)). Without a
/// relationship targeting the table the update stays plain.
pub(super) fn update_row(
    port: &mut Jet4Port,
    table: &str,
    page: u32,
    row: usize,
    stored: Vec<StorageValue>,
) -> Result<(), PortError> {
    let relationships = port.relationships()?;
    let plan = if relationships
        .iter()
        .any(|r| r.related_table.eq_ignore_ascii_case(table))
    {
        let source = PortSource(port);
        let mut planner = Planner::new(&source, &relationships, port.tables.clone());
        let rows = source.table_rows(table)?;
        let before = rows
            .rows
            .get(row)
            .ok_or_else(|| out_of_range(table, row))?
            .clone();
        planner.plan_update(table, &before, &stored)?;
        planner.plan.updates.push((page, row, stored));
        planner.plan
    } else {
        CascadePlan {
            deletes: Vec::new(),
            updates: vec![(page, row, stored)],
        }
    };
    port.with_row_writer(|writer| execute(writer, &plan))
}

/// The batch session's planning context: the inputs the live per-op
/// planning reads that the batch itself never changes. The writer rides
/// in per call — each operation plans against the bytes as the previous
/// operations left them.
pub(super) struct SessionContext<'a> {
    encryption: Option<crate::jet::crypto::PageEncryption>,
    tables: &'a [TableDef],
    relationships: &'a [Relationship],
}

impl<'a> SessionContext<'a> {
    /// Captures the batch session's planning context.
    pub(super) fn new(
        encryption: Option<crate::jet::crypto::PageEncryption>,
        tables: &'a [TableDef],
        relationships: &'a [Relationship],
    ) -> Self {
        Self {
            encryption,
            tables,
            relationships,
        }
    }

    /// Whether any relationship makes `table` a cascade parent (§13(b)).
    pub(super) fn targets(&self, table: &str) -> bool {
        self.relationships
            .iter()
            .any(|r| r.related_table.eq_ignore_ascii_case(table))
    }

    /// One batch delete's cascades, planned against a session reader over
    /// the writer's live bytes (sequential semantics — the plan reflects
    /// every operation before it). The session error type is the
    /// writer's; the writer's bytes are decrypted, so the reader builds
    /// through `from_decrypted`.
    pub(super) fn delete(
        &self,
        writer: &Jet4Writer,
        table: &str,
        page: u32,
        row: usize,
    ) -> Result<CascadePlan, StorageError> {
        session_port_errors(table, || {
            let reader = self.session_reader(writer)?;
            let source = SessionSource(&reader);
            let mut planner = Planner::new(&source, self.relationships, self.tables.to_vec());
            let rows = source.table_rows(table)?;
            let image = rows
                .rows
                .get(row)
                .ok_or_else(|| out_of_range(table, row))?
                .clone();
            planner.plan_delete(table, &image)?;
            planner.plan.deletes.push((page, row));
            Ok(planner.plan)
        })
    }

    /// One batch update's cascades, planned against the live state.
    pub(super) fn update(
        &self,
        writer: &Jet4Writer,
        table: &str,
        page: u32,
        row: usize,
        stored: Vec<StorageValue>,
    ) -> Result<CascadePlan, StorageError> {
        session_port_errors(table, || {
            let reader = self.session_reader(writer)?;
            let source = SessionSource(&reader);
            let mut planner = Planner::new(&source, self.relationships, self.tables.to_vec());
            let rows = source.table_rows(table)?;
            let before = rows
                .rows
                .get(row)
                .ok_or_else(|| out_of_range(table, row))?
                .clone();
            planner.plan_update(table, &before, &stored)?;
            planner.plan.updates.push((page, row, stored));
            Ok(planner.plan)
        })
    }

    /// The §13(a) orphan rule over the live session state (phase 107,
    /// step 107.1): an insert or update whose parents a preceding batch
    /// operation deleted refuses here, matching the engine-enforced
    /// SQLite outcome.
    pub(super) fn orphan_reason(
        &self,
        writer: &Jet4Writer,
        def: &TableDef,
        values: &[FieldValue],
    ) -> Result<Option<String>, StorageError> {
        session_port_errors(&def.name, || {
            if self.relationships.is_empty() {
                return Ok(None);
            }
            let reader = self.session_reader(writer)?;
            let source = SessionSource(&reader);
            let mut parents: BTreeMap<String, Vec<Vec<FieldValue>>> = BTreeMap::new();
            for parent in
                datacraft_core::referential::parent_rows_needed(self.relationships, &def.name)
            {
                let Some(parent_def) = self
                    .tables
                    .iter()
                    .find(|table| table.name.eq_ignore_ascii_case(&parent))
                else {
                    continue;
                };
                let rows = source.table_rows(&parent_def.name)?;
                let referenced = self
                    .relationships
                    .iter()
                    .find(|r| r.related_table.eq_ignore_ascii_case(&parent_def.name))
                    .map(|r| r.related_column.clone());
                let position = referenced.as_deref().and_then(|column| {
                    parent_def
                        .fields
                        .iter()
                        .position(|field| field.name.eq_ignore_ascii_case(column))
                });
                parents.insert(
                    parent.to_lowercase(),
                    rows.rows
                        .iter()
                        .map(|row| {
                            row.get(position.unwrap_or(0))
                                .map(to_field_value)
                                .into_iter()
                                .collect::<Vec<_>>()
                        })
                        .collect(),
                );
            }
            Ok(orphan_reason(self.relationships, def, values, &parents))
        })
    }

    /// A fresh read-only reader over the writer's live image (overlay +
    /// base provider, no whole-file materialisation — phase 159, M186).
    fn session_reader(&self, writer: &Jet4Writer) -> Result<Jet4TableReader, PortError> {
        writer.reader_view(self.encryption, None).map_err(map_open)
    }
}

/// Maps a planning error onto the writer session's error vocabulary:
/// refusals stay locatable schema violations naming the addressed table.
fn session_port_errors<T>(
    table: &str,
    plan: impl FnOnce() -> Result<T, PortError>,
) -> Result<T, StorageError> {
    plan().map_err(|error| match error {
        PortError::WriteFailed { detail } => StorageError::SchemaViolation {
            table: table.to_owned(),
            detail,
        },
        PortError::Unsupported { reason } => StorageError::Unsupported { reason },
        PortError::TableNotFound(name) => StorageError::TableNotFound(name),
        other => StorageError::SchemaViolation {
            table: table.to_owned(),
            detail: other.to_string(),
        },
    })
}

fn out_of_range(table: &str, row: usize) -> PortError {
    PortError::WriteFailed {
        detail: format!("row {row} of {table:?} is out of range"),
    }
}

use datacraft_core::port::*;
