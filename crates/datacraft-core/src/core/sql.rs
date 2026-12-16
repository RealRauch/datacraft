//! SQL-window data seam (step 13.3, item H37; split from `core.rs` for the
//! file-size gate).
//!
//! Two surfaces behind one command (phase 98, item M129): a driver that
//! declares `native_sql` executes the statement itself (SQLite — full
//! dialect, real indexes, native views); every other source materializes
//! its tables into the throwaway shadow engine. Neither path writes the
//! source.

use crate::core::{Core, failed};
use crate::event::Event;
use crate::failure::FailureCode;

impl Core {
    /// Runs one SQL statement over the open source: natively when the
    /// driver declares it, otherwise through the shadow engine over the
    /// rows read through the port. Sources are never written.
    pub fn run_sql(&self, sql: &str) -> Result<crate::sql_types::SqlResult, String> {
        let Some(db) = &self.state.database else {
            return Err("no database is open".to_owned());
        };
        if db.capabilities.native_sql == crate::port::Support::Yes {
            return self
                .port
                .run_native_sql(sql)
                .map_err(|error| error.to_string());
        }
        self.run_sql_shadow(sql)
    }

    /// The shadow path: materialize the loaded tables and file-owned views
    /// into a throwaway database (step 13.3, H37).
    #[cfg(feature = "sql-engine")]
    fn run_sql_shadow(&self, sql: &str) -> Result<crate::sql_types::SqlResult, String> {
        let Some(db) = &self.state.database else {
            return Err("no database is open".to_owned());
        };
        let mut sources = Vec::with_capacity(db.tables.len() + db.native_views.len());
        let where_clause = crate::core::index_narrow::where_equality(sql);
        // Only referenced tables are materialized (phase 151, L86): the
        // conservative substring test keeps a table whose name appears in a
        // literal, so a statement never loses a source it might use.
        for table in db
            .tables
            .iter()
            .filter(|table| references_table(sql, &table.name))
        {
            let narrowed = match where_clause {
                Some(clause) => {
                    if let Some((field, value)) =
                        crate::core::index_narrow::simple_equality(clause, table, &table.name)
                    {
                        self.port
                            .read_matching_rows(&table.name, &field, &value)
                            .map_err(|e| format!("index read of {:?} failed: {e}", table.name))?
                    } else if let Some((field, low, high)) =
                        crate::core::index_narrow::simple_range(clause, table, &table.name)
                    {
                        self.port
                            .read_range_rows(&table.name, &field, low.as_ref(), high.as_ref())
                            .map_err(|e| format!("index read of {:?} failed: {e}", table.name))?
                    } else {
                        None
                    }
                }
                // No simple equality or range clause: the table is read
                // whole (a reader error propagates, never a silent scan — M170).
                None => None,
            };
            let rows = match narrowed {
                Some(rows) => rows,
                None => self
                    .port
                    .read_rows(
                        &table.name,
                        crate::port::RowRange {
                            start: 0,
                            len: usize::MAX,
                        },
                    )
                    .map_err(|e| format!("materializing {:?} failed: {e}", table.name))?,
            };
            sources.push((table.clone(), rows));
        }
        // File-owned views materialize as read-only sources (M90): the SQL
        // window sees them like tables without touching the design layer.
        for view in &db.native_views {
            let rows = self
                .port
                .read_rows(
                    &view.name,
                    crate::port::RowRange {
                        start: 0,
                        len: usize::MAX,
                    },
                )
                .map_err(|e| format!("materializing view {:?} failed: {e}", view.name))?;
            sources.push((
                crate::schema::TableDef::new(&view.name, view.fields.clone()),
                rows,
            ));
        }
        crate::sql_engine::run_sql(sql, &sources)
    }

    /// Without the `sql-engine` feature the shadow engine is not compiled
    /// in; native drivers still answer through their own engine.
    #[cfg(not(feature = "sql-engine"))]
    fn run_sql_shadow(&self, _sql: &str) -> Result<crate::sql_types::SqlResult, String> {
        Err(
            "the shadow SQL engine is not part of this build (enable the datacraft-core \
             `sql-engine` feature); this source's driver has no native SQL engine"
                .to_owned(),
        )
    }

    /// Result of the last successful `RunSql` (the UI's data source).
    pub fn sql_result(&self) -> Option<&crate::sql_types::SqlResult> {
        self.state.sql_result.as_ref()
    }

    pub(crate) fn run_sql_command(&mut self, sql: &str) -> Vec<Event> {
        // Native pushdown keeps its typed failures: a write refusal is a
        // capability boundary, a malformed statement a parse failure.
        if self
            .state
            .database
            .as_ref()
            .is_some_and(|db| db.capabilities.native_sql == crate::port::Support::Yes)
        {
            return match self.port.run_native_sql(sql) {
                Ok(result) => {
                    let rows = result.rows.len();
                    self.state.sql_result = Some(result);
                    vec![Event::SqlRan { rows }]
                }
                Err(crate::port::PortError::Unsupported { reason }) => {
                    self.state.sql_result = None;
                    failed(FailureCode::Unsupported, reason)
                }
                Err(error) => {
                    self.state.sql_result = None;
                    failed(FailureCode::Parse, error.to_string())
                }
            };
        }
        match self.run_sql(sql) {
            Ok(result) => {
                let rows = result.rows.len();
                self.state.sql_result = Some(result);
                vec![Event::SqlRan { rows }]
            }
            Err(reason) => {
                self.state.sql_result = None;
                // Without the `sql-engine` feature the shadow path can only
                // fail because the engine is not compiled in: that is a build
                // boundary, not a malformed statement (L70). With the feature
                // enabled the same arm is a real parse/evaluation failure.
                #[cfg(not(feature = "sql-engine"))]
                return failed(FailureCode::Unsupported, reason);
                #[cfg(feature = "sql-engine")]
                return failed(FailureCode::Parse, reason);
            }
        }
    }
}

/// Whether the statement names `table` (ASCII case-insensitive). The
/// substring test is deliberately conservative: a name inside a literal or
/// a quoted identifier keeps the table materialized, so a statement never
/// loses a source it might read (L86).
#[cfg(feature = "sql-engine")]
fn references_table(sql: &str, table: &str) -> bool {
    sql.to_ascii_lowercase()
        .contains(&table.to_ascii_lowercase())
}

#[cfg(all(test, feature = "sql-engine"))]
mod tests {
    use crate::command::Command;
    use crate::core::Core;
    use crate::port::MockPort;
    use crate::schema::{FieldDef, FieldKind, FieldValue, NumericKind, TableDef};

    /// A corrupt index read in the shadow path propagates; it never turns
    /// into a silent full materialization (M170).
    #[test]
    fn a_corrupt_index_read_propagates_instead_of_falling_back() {
        let table = TableDef::new(
            "People",
            vec![FieldDef::new(
                "id",
                FieldKind::Number(NumericKind::LongInteger),
            )],
        );
        let mut port = MockPort::with_tables(vec![table]);
        port.with_row_data("People", vec![vec![FieldValue::Integer(1)]]);
        port.with_index_failure("bad index leaf");
        let mut core = Core::new(Box::new(port));
        core.dispatch(Command::OpenDatabase {
            path: "shop.mdb".into(),
            password: None,
            source: None,
        });
        let error = core
            .run_sql("SELECT * FROM People WHERE id = 1")
            .expect_err("the corrupt index read must reach the caller");
        assert!(error.contains("bad index leaf"), "{error}");
    }

    /// A single-table range query narrows through the range index seam,
    /// never through a full table scan (phase 154, M175).
    #[test]
    fn a_range_query_reads_through_the_range_index_seam() {
        let table = TableDef::new(
            "People",
            vec![FieldDef::new(
                "id",
                FieldKind::Number(NumericKind::LongInteger),
            )],
        );
        let mut port = MockPort::with_tables(vec![table]);
        port.with_read_failure("the full scan must not run");
        port.with_range_rows(
            "People",
            "id",
            None,
            Some(FieldValue::Integer(2)),
            vec![vec![FieldValue::Integer(1)], vec![FieldValue::Integer(2)]],
        );
        let mut core = Core::new(Box::new(port));
        core.dispatch(Command::OpenDatabase {
            path: "shop.mdb".into(),
            password: None,
            source: None,
        });
        let result = core
            .run_sql("SELECT * FROM People WHERE id <= 2")
            .expect("the range query narrows through the index seam");
        assert_eq!(result.rows.len(), 2);
    }

    /// A corrupt range index read propagates in the shadow SQL path too
    /// (phase 154, M175).
    #[test]
    fn a_corrupt_range_index_read_propagates_in_shadow_sql() {
        let table = TableDef::new(
            "People",
            vec![FieldDef::new(
                "id",
                FieldKind::Number(NumericKind::LongInteger),
            )],
        );
        let mut port = MockPort::with_tables(vec![table]);
        port.with_row_data("People", vec![vec![FieldValue::Integer(1)]]);
        port.with_index_failure("bad range leaf");
        let mut core = Core::new(Box::new(port));
        core.dispatch(Command::OpenDatabase {
            path: "shop.mdb".into(),
            password: None,
            source: None,
        });
        let error = core
            .run_sql("SELECT * FROM People WHERE id <= 2")
            .expect_err("the corrupt range read must reach the caller");
        assert!(error.contains("bad range leaf"), "{error}");
    }
}

#[cfg(all(test, feature = "sql-engine"))]
mod source_scope_tests {
    use crate::command::Command;
    use crate::core::Core;
    use crate::port::MockPort;
    use crate::schema::{FieldDef, FieldKind, NumericKind, TableDef};

    #[test]
    fn only_referenced_tables_are_materialized() {
        assert!(super::references_table("SELECT * FROM Orders", "Orders"));
        assert!(super::references_table("select * from [orders]", "Orders"));
        assert!(!super::references_table("SELECT * FROM Notes", "Orders"));
        assert!(!super::references_table("SELECT 1", "Orders"));
    }

    /// An unreferenced table is never read: a failing read of `Notes` does
    /// not break a constant statement (L86).
    #[test]
    fn an_unreferenced_table_is_not_materialized() {
        let orders = TableDef::new(
            "Orders",
            vec![FieldDef::new(
                "id",
                FieldKind::Number(NumericKind::LongInteger),
            )],
        );
        let notes = TableDef::new(
            "Notes",
            vec![FieldDef::new("body", FieldKind::Text { max_len: 20 })],
        );
        let mut port = MockPort::with_tables(vec![orders, notes]);
        port.with_read_failure("disk unavailable");
        let mut core = Core::new(Box::new(port));
        core.dispatch(Command::OpenDatabase {
            path: "shop.mdb".into(),
            password: None,
            source: None,
        });
        let result = core
            .run_sql("SELECT 1 AS one")
            .expect("no table is referenced, so no table is read");
        assert_eq!(result.rows.len(), 1);
    }
}
