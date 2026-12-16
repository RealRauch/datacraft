//! Command dispatch core (step 4.1, item H13; ARCHITECTURE §5).
//!
//! `Core::dispatch` is a total reducer: every command produces a
//! deterministic event list, failures become `Event::Failed` with precise
//! reasons. Storage I/O happens only behind the [`StoragePort`](crate::port)
//! — the reducer itself is pure over [`AppState`].

use crate::command::Command;
use crate::event::Event;
use crate::port::{PortError, StoragePort};
use crate::snapshot::UiStateSnapshot;
use crate::state::AppState;

mod dispatch;
mod export;
mod index_narrow;
mod relationships;
mod rename;
mod sql;
mod table_view_state;
mod tabs;
mod views;

/// The headless application core: reducer + state + storage port.
pub struct Core {
    pub(crate) state: AppState,
    pub(crate) port: Box<dyn StoragePort>,
    /// Registered import-source readers (96, M127; added by the composition roots).
    pub(crate) import_readers: Vec<Box<dyn crate::import::ImportReader>>,
}

impl Core {
    /// Creates a core over the given storage backend.
    pub fn new(port: Box<dyn StoragePort>) -> Self {
        let mut state = AppState::new();
        // The composition's driver inventory (M23) is fixed at
        // construction — the registry never mutates at runtime.
        state.drivers = port.driver_inventory();
        Self {
            state,
            port,
            import_readers: Vec::new(),
        }
    }

    /// Registers one out-of-tree import-source reader (phase 96, M127).
    pub fn register_import_reader(&mut self, reader: Box<dyn crate::import::ImportReader>) {
        self.import_readers.push(reader);
    }

    /// Read access to the application state (the UI re-renders from it).
    pub fn state(&self) -> &AppState {
        &self.state
    }

    /// Serializable snapshot of everything the UI shows — the headless
    /// test seam (ARCHITECTURE §5).
    pub fn inspect(&self) -> UiStateSnapshot {
        UiStateSnapshot::of(&self.state)
    }

    /// Rows the named table holds, without reading one (phase 101, step
    /// 101.5; item M132). A backend without a cheap count answers the
    /// port's precise refusal, and the client reads the whole table.
    pub fn row_count(&self, table: &str) -> Result<usize, String> {
        let Some(db) = self.state.database.as_ref() else {
            return Err("no database is open".to_owned());
        };
        let Some(definition) = db
            .tables
            .iter()
            .find(|candidate| candidate.name.eq_ignore_ascii_case(table))
        else {
            return Err(format!("unknown table {table:?}"));
        };
        self.port
            .row_count(&definition.name)
            .map_err(|error| error.to_string())
    }

    /// One window of rows for the datasheet's bounded cache (phase 101,
    /// step 101.5; item M132).
    pub fn read_row_window(
        &self,
        table: &str,
        start: usize,
        len: usize,
    ) -> Result<Vec<Vec<crate::schema::FieldValue>>, String> {
        let Some(db) = self.state.database.as_ref() else {
            return Err("no database is open".to_owned());
        };
        let Some(definition) = db
            .tables
            .iter()
            .find(|candidate| candidate.name.eq_ignore_ascii_case(table))
        else {
            return Err(format!("unknown table {table:?}"));
        };
        self.port
            .read_rows(&definition.name, crate::port::RowRange { start, len })
            .map_err(|error| error.to_string())
    }

    /// Renders a saved QBE query as SQL for the open source's dialect
    /// (phase 150, step 150.4; item M179): the returned label names the
    /// dialect the statement targets.
    pub fn query_sql(&self, name: &str) -> Result<(String, String), String> {
        let Some(db) = self.state.database.as_ref() else {
            return Err("no database is open".to_owned());
        };
        let Some(def) = db
            .queries
            .iter()
            .find(|query| query.name.eq_ignore_ascii_case(name))
        else {
            return Err(format!(
                "query {name:?} is not a QBE query — a native saved query has no QBE model"
            ));
        };
        let Some(source) = db
            .tables
            .iter()
            .find(|table| table.name.eq_ignore_ascii_case(&def.table))
        else {
            return Err(format!(
                "query {:?}: source table {:?} not found",
                def.name, def.table
            ));
        };
        let dialect = if db.capabilities.native_sql == crate::port::Support::Yes {
            crate::qbe_sql::QbeSqlDialect::Native
        } else {
            crate::qbe_sql::QbeSqlDialect::Shadow
        };
        let sql = crate::qbe_sql::render(def, source, dialect)?;
        Ok((sql, dialect.label().to_owned()))
    }

    /// Executes a query (in-memory predicates over port rows, decision
    /// default 7); errors are precise strings for headless rendering.
    pub fn run_query(&self, name: &str) -> Result<crate::query_engine::QueryResult, String> {
        let Some(db) = &self.state.database else {
            return Err("no database is open".to_owned());
        };
        let Some(def) = db
            .queries
            .iter()
            .find(|q| q.name.eq_ignore_ascii_case(name))
            .cloned()
        else {
            let native = db
                .native_queries
                .iter()
                .find(|query| query.name.eq_ignore_ascii_case(name))
                .ok_or_else(|| format!("query {name:?} not found"))?;
            // Native queries execute through the qualified dialect
            // (step 27.1, M12): the decoded expression dialect runs on the
            // phase-15 expression service; anything outside it answers a
            // precise `Unsupported`.
            let mut tables = Vec::with_capacity(native.tables.len());
            for table in &native.tables {
                let Some(source) = db
                    .tables
                    .iter()
                    .find(|candidate| candidate.name.eq_ignore_ascii_case(table))
                else {
                    return Err(format!(
                        "native query {:?}: table {table:?} not found",
                        native.name
                    ));
                };
                tables.push(source);
            }
            let mut rows = index_narrow::CoreRowSource::new(self, &native.criteria);
            return crate::native_exec::run_with_source(native, &tables, &mut rows)
                .map_err(|e| e.to_string());
        };
        let Some(source) = db
            .tables
            .iter()
            .find(|t| t.name.eq_ignore_ascii_case(&def.table))
        else {
            return Err(format!("source table {:?} not found", def.table));
        };
        let rows = self
            .port
            .read_rows(
                &source.name,
                crate::port::RowRange {
                    start: 0,
                    len: usize::MAX,
                },
            )
            .map_err(|e| e.to_string())?;
        crate::query_engine::run_query(&def, source, &rows).map_err(|e| e.to_string())
    }

    /// A native saved query by name (step 15.3, M3) — the read-only
    /// consumer seam (bus/MCP/UI) for queries the sidecar does not own.
    pub fn native_query(&self, name: &str) -> Option<&crate::port::NativeQuery> {
        self.state
            .database
            .as_ref()?
            .native_queries
            .iter()
            .find(|query| query.name.eq_ignore_ascii_case(name))
    }

    /// The form's own filter criteria, if one is applied (phase 64, M71;
    /// ADR-8). `None` means every source row is visible.
    pub fn form_filter(&self, form: &str) -> Option<&str> {
        self.state
            .form_filters
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case(form))
            .map(|(_, criteria)| criteria.as_str())
    }

    /// Row indices of a form's filtered record set, evaluated through the
    /// expression service (Access wildcards included). No filter means
    /// every row; an evaluation failure is precise and local.
    pub fn form_filter_rows(
        &self,
        form: &str,
        rows: &[Vec<crate::schema::FieldValue>],
    ) -> Result<Vec<usize>, String> {
        let Some(criteria) = self.form_filter(form) else {
            return Ok((0..rows.len()).collect());
        };
        let criteria = criteria.to_owned();
        let Some(db) = self.state.database.as_ref() else {
            return Err("no database is open".to_owned());
        };
        let Some(form_def) = db.forms.iter().find(|f| f.name.eq_ignore_ascii_case(form)) else {
            return Err(format!("form {form:?} not found"));
        };
        let Some(table) = db
            .tables
            .iter()
            .find(|table| table.name.eq_ignore_ascii_case(&form_def.source))
        else {
            return Err(format!("source table {:?} not found", form_def.source));
        };
        let expression = crate::expr::parse(&criteria)
            .map_err(|error| format!("filter {criteria:?}: {error}"))?;
        let mut indices = Vec::new();
        for (index, row) in rows.iter().enumerate() {
            let mut scope = crate::expr::Scope::new();
            for (field, value) in table.fields.iter().zip(row) {
                scope.set(field.name.clone(), value.clone());
            }
            match expression.evaluate(&scope) {
                Ok(crate::schema::FieldValue::Boolean(true)) => indices.push(index),
                Ok(crate::schema::FieldValue::Boolean(false) | crate::schema::FieldValue::Null) => {
                }
                Ok(other) => {
                    return Err(format!(
                        "filter {criteria:?} evaluated to {other:?}, not a logical value"
                    ));
                }
                Err(error) => return Err(format!("filter {criteria:?}: {error}")),
            }
        }
        Ok(indices)
    }

    /// Reads a window of rows through the port (the datasheet's data
    /// source; the port owns the backend mapping).
    pub fn read_rows(
        &self,
        table: &str,
        range: crate::port::RowRange,
    ) -> Result<Vec<Vec<crate::schema::FieldValue>>, PortError> {
        self.port.read_rows(table, range)
    }

    /// The open database's table definition (the datasheet's new-record
    /// row and the designers need domain kinds, not the projection).
    pub fn table_definition(&self, table: &str) -> Option<&crate::schema::TableDef> {
        self.state
            .database
            .as_ref()?
            .tables
            .iter()
            .find(|candidate| candidate.name.eq_ignore_ascii_case(table))
    }
}

/// Commands whose row effects are outside the row-image history: schema
/// changes, journal batches and file-level lifecycle (step 28.1, U14).
fn clears_history(command: &Command) -> bool {
    matches!(
        command,
        Command::OpenDatabase { .. }
            | Command::CloseDatabase
            | Command::CreateTable { .. }
            | Command::ImportFile { .. }
            | Command::DropTable { .. }
            | Command::AddField { .. }
            | Command::DropField { .. }
            | Command::RenameField { .. }
            | Command::SetFieldProperties { .. }
            | Command::SetPrimaryKey { .. }
            | Command::ApplyWrite { .. }
            | Command::RollbackWrite { .. }
    ) || matches!(
        command,
        Command::RenameObject { object, .. } if object.kind == crate::ObjectKind::Table
    )
}

pub(crate) fn failed(code: crate::failure::FailureCode, reason: impl Into<String>) -> Vec<Event> {
    vec![Event::Failed {
        code,
        reason: reason.into(),
    }]
}
