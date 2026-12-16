//! Row read/write surfaces of the mock (phase 137, step 137.2; item M160;
//! split from `port_mock.rs` to keep the file below the size gate).

use crate::port::{PortError, RowRange, window_slice};
use crate::schema::FieldValue;

use super::{MockPort, out_of_range};

impl crate::port::RowReadPort for MockPort {
    fn read_rows(&self, table: &str, range: RowRange) -> Result<Vec<Vec<FieldValue>>, PortError> {
        if self.opened.is_none() {
            return Err(PortError::Unsupported {
                reason: "no database is open".to_owned(),
            });
        }
        if let Some(detail) = &self.read_fail {
            return Err(PortError::Unsupported {
                reason: detail.clone(),
            });
        }
        // A catalogued table without a row entry is an empty table.
        let def = self.table_def(table)?;
        let empty: Vec<Vec<FieldValue>> = Vec::new();
        let rows = self
            .rows
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case(&def.name))
            .map(|(_, rows)| rows)
            .unwrap_or(&empty);
        let (start, end) = window_slice(table, range, rows.len())?;
        Ok(rows[start..end].to_vec())
    }

    fn row_count(&self, table: &str) -> Result<usize, PortError> {
        let def = self.table_def(table)?;
        Ok(self
            .rows
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case(&def.name))
            .map(|(_, rows)| rows.len())
            .unwrap_or(0))
    }

    fn read_matching_rows(
        &self,
        table: &str,
        column: &str,
        value: &FieldValue,
    ) -> Result<Option<Vec<Vec<FieldValue>>>, PortError> {
        if let Some(detail) = &self.index_fail {
            return Err(index_failure(detail));
        }
        self.index_probe_calls
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let found = self.index_rows.iter().find(
            |(candidate_table, candidate_column, candidate_value, _)| {
                candidate_table.eq_ignore_ascii_case(table)
                    && candidate_column.eq_ignore_ascii_case(column)
                    && candidate_value == value
            },
        );
        Ok(found.map(|(_, _, _, rows)| rows.clone()))
    }

    fn read_range_rows(
        &self,
        table: &str,
        column: &str,
        low: Option<&FieldValue>,
        high: Option<&FieldValue>,
    ) -> Result<Option<Vec<Vec<FieldValue>>>, PortError> {
        if let Some(detail) = &self.index_fail {
            return Err(index_failure(detail));
        }
        self.index_probe_calls
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let found = self.range_rows.iter().find(
            |(candidate_table, candidate_column, candidate_low, candidate_high, _)| {
                candidate_table.eq_ignore_ascii_case(table)
                    && candidate_column.eq_ignore_ascii_case(column)
                    && candidate_low.as_ref() == low
                    && candidate_high.as_ref() == high
            },
        );
        Ok(found.map(|(_, _, _, _, rows)| rows.clone()))
    }
}

/// The simulated index corruption (phase 151, M170).
fn index_failure(detail: &str) -> PortError {
    PortError::ReadFailed {
        detail: format!("index lookup failed: {detail}"),
    }
}
impl crate::port::RowWritePort for MockPort {
    fn insert_row(&mut self, table: &str, values: &[FieldValue]) -> Result<(), PortError> {
        if let Some(detail) = &self.write_fail {
            return Err(PortError::WriteFailed {
                detail: detail.clone(),
            });
        }
        self.reject_view(table)?;
        let Some(pos) = self
            .tables
            .iter()
            .position(|t| t.name.eq_ignore_ascii_case(table))
        else {
            return Err(PortError::TableNotFound(table.to_owned()));
        };
        let def = self.tables[pos].clone();
        if values.len() != def.fields.len() {
            return Err(PortError::WriteFailed {
                detail: format!(
                    "insert into {:?}: expected {} values, found {}",
                    def.name,
                    def.fields.len(),
                    values.len()
                ),
            });
        }
        self.rows.entry(def.name).or_default().push(values.to_vec());
        Ok(())
    }

    fn update_row(
        &mut self,
        table: &str,
        row: usize,
        values: &[FieldValue],
    ) -> Result<(), PortError> {
        if let Some(detail) = &self.write_fail {
            return Err(PortError::WriteFailed {
                detail: detail.clone(),
            });
        }
        self.reject_view(table)?;
        let def = self.table_def(table)?.clone();
        if values.len() != def.fields.len() {
            return Err(PortError::WriteFailed {
                detail: format!(
                    "update {:?}: expected {} values, found {}",
                    def.name,
                    def.fields.len(),
                    values.len()
                ),
            });
        }
        let rows = self
            .rows
            .iter_mut()
            .find(|(key, _)| key.eq_ignore_ascii_case(&def.name))
            .map(|(_, rows)| rows);
        let Some(rows) = rows else {
            return Err(out_of_range(table, row, 0));
        };
        let Some(target) = rows.get_mut(row) else {
            return Err(out_of_range(table, row, rows.len()));
        };
        *target = values.to_vec();
        Ok(())
    }

    fn delete_row(&mut self, table: &str, row: usize) -> Result<(), PortError> {
        if let Some(detail) = &self.write_fail {
            return Err(PortError::WriteFailed {
                detail: detail.clone(),
            });
        }
        self.reject_view(table)?;
        let def = self.table_def(table)?.clone();
        let rows = self
            .rows
            .iter_mut()
            .find(|(key, _)| key.eq_ignore_ascii_case(&def.name))
            .map(|(_, rows)| rows);
        let Some(rows) = rows else {
            return Err(out_of_range(table, row, 0));
        };
        if row >= rows.len() {
            return Err(out_of_range(table, row, rows.len()));
        }
        rows.remove(row);
        Ok(())
    }
}
