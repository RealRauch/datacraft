//! Design-time schema editing (step 24.3, item M9) — ALTER TABLE on the
//! Jet4 writer.
//!
//! A change is applied to a scratch copy first, so a failure (unsupported
//! row shape, TDEF overflow) leaves the writer's file untouched. Supported
//! changes: append a nullable field (`Null` for existing rows), drop a
//! field (rows lose the value), rename a field (TDEF only) and replace the
//! `required` property (the nullable flag). Storage-shape changes answer a
//! precise `Unsupported`.

use datacraft_core::port::SchemaChange;

use crate::error::StorageError;
use crate::jet::encode::{build_table_def, encode_tdef};
use crate::jet::index::{self, JetIndex};
use crate::jet::tdef::{JetColumn, JetTableDef, flags};
use crate::jet::writer::Jet4Writer;
use crate::port_write;
use crate::types::StorageValue;

/// How existing row values change.
#[derive(Clone, Copy)]
enum RowChange {
    /// Row bytes stay valid (rename, property flag changes).
    Identity,
    /// Appended column: every row gains a Null.
    AddNull,
    /// Dropped column: every row loses the value at `index`.
    Remove(usize),
}

impl Jet4Writer {
    /// Applies one schema change atomically (scratch writer first).
    pub fn alter_table(
        &mut self,
        tdef_page: u32,
        change: &SchemaChange,
    ) -> Result<(), StorageError> {
        let mut trial = self.trial_clone();
        trial.alter_table_in_place(tdef_page, change)?;
        self.image = trial.image;
        self.header = trial.header;
        self.invalidate_schema_cache();
        Ok(())
    }

    fn alter_table_in_place(
        &mut self,
        tdef_page: u32,
        change: &SchemaChange,
    ) -> Result<(), StorageError> {
        self.ensure_plausible_tdef(tdef_page)?;
        let old = JetTableDef::decode_pages(self, tdef_page)?;
        let reader = self.reader_view(None, None)?;
        let old_rows = reader.read_table(tdef_page)?.rows;
        let mut columns = old.columns.clone();
        let mut indexes = old.indexes.clone();
        let row_change = match change {
            SchemaChange::AddField { field } => {
                if old
                    .columns
                    .iter()
                    .any(|column| column.name.eq_ignore_ascii_case(&field.name))
                {
                    return Err(StorageError::SchemaViolation {
                        table: "alter table".to_owned(),
                        detail: format!("duplicate field {:?}", field.name),
                    });
                }
                if field.properties.required && !old_rows.is_empty() {
                    return Err(StorageError::Unsupported {
                        reason: format!(
                            "adding required field {:?} to a table with rows is not supported — \
                             existing rows would need a default value",
                            field.name
                        ),
                    });
                }
                let template = datacraft_core::schema::TableDef::new("T", vec![field.clone()]);
                let mut column = port_write::table_to_columns(&template)
                    .map_err(|error| StorageError::Unsupported {
                        reason: error.to_string(),
                    })?
                    .remove(0);
                column.column_id = columns
                    .iter()
                    .map(|existing| existing.column_id)
                    .max()
                    .map_or(0, |max| max.saturating_add(1));
                if column.indexed != datacraft_core::schema::IndexMode::None {
                    indexes.push(JetIndex {
                        name: field.name.clone(),
                        columns: vec![column.column_id],
                        unique: column.indexed == datacraft_core::schema::IndexMode::NoDuplicates,
                        required: false,
                        primary: false,
                        foreign: false,
                    });
                }
                columns.push(column);
                RowChange::AddNull
            }
            SchemaChange::DropField { field } => {
                let index = column_index(&columns, field)?;
                if columns.len() == 1 {
                    return Err(StorageError::Unsupported {
                        reason: "a table must keep at least one field".to_owned(),
                    });
                }
                let dropped = columns[index].column_id;
                columns.remove(index);
                // Indexes that reference the dropped column are removed;
                // the remaining ids shift down with the dense renumbering.
                indexes.retain_mut(|entry| {
                    if entry.columns.contains(&dropped) {
                        return false;
                    }
                    for column in &mut entry.columns {
                        if *column > dropped {
                            *column -= 1;
                        }
                    }
                    true
                });
                // Rows store a prefix of the column-id space (decoder rule);
                // dropping a column therefore renumbers the remaining ids
                // densely so every existing row stays within the prefix.
                for (id, column) in columns.iter_mut().enumerate() {
                    column.column_id = id as u16;
                }
                RowChange::Remove(index)
            }
            SchemaChange::RenameField { field, new_name } => {
                let index = column_index(&columns, field)?;
                if columns
                    .iter()
                    .enumerate()
                    .any(|(i, column)| i != index && column.name.eq_ignore_ascii_case(new_name))
                {
                    return Err(StorageError::SchemaViolation {
                        table: "alter table".to_owned(),
                        detail: format!("duplicate field {new_name:?}"),
                    });
                }
                columns[index].name = new_name.clone();
                RowChange::Identity
            }
            SchemaChange::SetFieldProperties { field, properties } => {
                // The TDEF stores only the nullability bit; the full
                // property sheet is DataCraft's sidecar authority (H45).
                let index = column_index(&columns, field)?;
                if properties.indexed == datacraft_core::schema::IndexMode::NoDuplicates
                    && columns[index].indexed != datacraft_core::schema::IndexMode::NoDuplicates
                {
                    let column_id = columns[index].column_id as usize;
                    let mut seen: Vec<crate::types::StorageValue> = Vec::new();
                    for row in &old_rows {
                        let value = row
                            .get(column_id)
                            .cloned()
                            .unwrap_or(crate::types::StorageValue::Null);
                        if matches!(value, crate::types::StorageValue::Null) {
                            continue;
                        }
                        if seen.contains(&value) {
                            return Err(StorageError::Unsupported {
                                reason: format!(
                                    "field {:?} already contains the duplicate value {value:?}                                      — a unique index cannot be created",
                                    columns[index].name
                                ),
                            });
                        }
                        seen.push(value);
                    }
                }
                let column = &mut columns[index];
                if properties.required {
                    column.flags &= !flags::NULLABLE;
                } else {
                    column.flags |= flags::NULLABLE;
                }
                column.indexed = properties.indexed;
                let column_id = column.column_id;
                // A primary-key index is never replaced by the field's own
                // index (H71): its uniqueness is the table constraint.
                indexes.retain(|entry| entry.primary || entry.single_column() != Some(column_id));
                if properties.indexed != datacraft_core::schema::IndexMode::None
                    && !indexes
                        .iter()
                        .any(|entry| entry.primary && entry.columns == [column_id])
                {
                    indexes.push(JetIndex {
                        name: column.name.clone(),
                        columns: vec![column_id],
                        unique: properties.indexed
                            == datacraft_core::schema::IndexMode::NoDuplicates,
                        required: false,
                        primary: false,
                        foreign: false,
                    });
                }
                RowChange::Identity
            }
            SchemaChange::SetPrimaryKey { columns: key } => {
                let mut ids: Vec<u16> = Vec::with_capacity(key.len());
                for name in key {
                    let index = column_index(&columns, name)?;
                    let id = columns[index].column_id;
                    if ids.contains(&id) {
                        return Err(StorageError::SchemaViolation {
                            table: "alter table".to_owned(),
                            detail: format!("duplicate primary key column {name:?}"),
                        });
                    }
                    ids.push(id);
                }
                // Every key column becomes required (the TDEF nullability
                // bit), and existing rows must already satisfy the key.
                let mut seen: Vec<Vec<StorageValue>> = Vec::new();
                for row in &old_rows {
                    let tuple: Vec<StorageValue> = ids
                        .iter()
                        .map(|id| row.get(*id as usize).cloned().unwrap_or(StorageValue::Null))
                        .collect();
                    if tuple
                        .iter()
                        .any(|value| matches!(value, StorageValue::Null))
                    {
                        return Err(StorageError::Unsupported {
                            reason: "an existing row carries a Null in the new primary key — \
                                     fill the column before marking the key"
                                .to_owned(),
                        });
                    }
                    if seen.contains(&tuple) {
                        return Err(StorageError::Unsupported {
                            reason: format!(
                                "existing rows duplicate the primary key {tuple:?} — remove the \
                                 duplicates before marking the key"
                            ),
                        });
                    }
                    seen.push(tuple);
                }
                for column in &mut columns {
                    if ids.contains(&column.column_id) {
                        column.flags &= !flags::NULLABLE;
                    }
                }
                indexes.retain(|entry| !entry.primary);
                if !ids.is_empty() {
                    indexes.push(JetIndex {
                        name: "PrimaryKey".to_owned(),
                        columns: ids,
                        unique: true,
                        required: true,
                        primary: true,
                        foreign: false,
                    });
                }
                RowChange::Identity
            }
            other => return Err(unsupported_change(other)),
        };

        let mut updated = build_table_def(
            old.table_type,
            old.num_rows,
            &columns,
            old.used_pages,
            old.free_pages,
        );
        updated.autonumber = old.autonumber;
        let (section, index_count, real_index_count) = index::encode_section(&indexes);
        updated.index_section = section;
        updated.index_count = index_count;
        updated.real_index_count = real_index_count;
        updated.indexes = indexes;
        let block = encode_tdef(&updated);
        let page_size = self.header.page_size;
        if block.len() + 8 > page_size {
            return Err(StorageError::Unsupported {
                reason: format!(
                    "the altered table definition needs {} bytes and does not fit TDEF page {}",
                    block.len(),
                    tdef_page
                ),
            });
        }
        let page = self.edit_page(tdef_page)?;
        page[8..8 + block.len()].copy_from_slice(&block);
        // Clear the stale tail (the decoder is length-driven; the fill keeps
        // freed descriptor bytes from reading as garbage).
        let tail = 8 + block.len()..page_size;
        page[tail].fill(0x00);

        if !matches!(row_change, RowChange::Identity) {
            for (index, row) in old_rows.iter().enumerate() {
                let values = match row_change {
                    RowChange::AddNull => {
                        let mut values = row.clone();
                        values.push(StorageValue::Null);
                        values
                    }
                    RowChange::Remove(drop) => {
                        let mut values = row.clone();
                        if drop < values.len() {
                            values.remove(drop);
                        }
                        values
                    }
                    RowChange::Identity => row.clone(),
                };
                self.update_row(tdef_page, index, &values)?;
            }
        }
        // Physical roots survive an alter's re-encode (phase 106, step
        // 106.3; item M139): matched by the indexed column set, new
        // indexes get fresh empty leaves.
        self.preserve_index_roots(tdef_page, &old)?;
        Ok(())
    }
}

/// Case-insensitive column index, precise on miss.
fn column_index(columns: &[JetColumn], field: &str) -> Result<usize, StorageError> {
    columns
        .iter()
        .position(|column| column.name.eq_ignore_ascii_case(field))
        .ok_or_else(|| StorageError::SchemaViolation {
            table: "alter table".to_owned(),
            detail: format!("field {field:?} not found"),
        })
}

/// Precise refusal for a schema change this writer does not know (the
/// `SchemaChange` vocabulary is non_exhaustive, M32).
fn unsupported_change(change: &SchemaChange) -> StorageError {
    StorageError::Unsupported {
        reason: format!("schema change {change:?} is not supported by the Jet writer"),
    }
}
