//! `StoragePort` adapter (item H16): the Jet4 read backend behind the
//! core-owned port trait (dependency direction `storage → core`).
//!
//! Mapping decisions (documented in `docs/FORMAT-JET.md` §"Domain mapping"):
//!
//! - System tables are excluded by the `MSys` name prefix — the observed
//!   writer-stable convention (their `Flags` values vary per writer:
//!   `0x80000000`, `0x2`, `0xa`).
//! - Plain GUID columns (Jet `0x0F`) map to `FieldKind::Guid` (H12
//!   decision); GUID AutoNumbers map to `AutoNumber(ReplicationId)`.
//! - Text length comes from the descriptor: uncompressed (UTF-16) columns
//!   carry byte length, so the character budget is `len / 2`; compressed
//!   columns are byte-per-char.
//! - Jet `Numeric` descriptors carry only the scale; precision is modeled
//!   as the 96-bit maximum (28).
//! - Writes run through the clean-room Jet4 writer behind the port (step
//!   11.1); shapes the writer does not qualify yet (AutoNumber counters,
//!   attachments, table drops) answer a precise `Unsupported`
//!   (BACKLOG M4/M7/M8).

use std::path::{Path, PathBuf};
use std::rc::Rc;

use datacraft_core::port::{
    DatabaseFormat, DriverCapabilities, DriverId, OpenedDatabase, PortError, SourceFacts,
};
use datacraft_core::schema::{FieldValue, TableDef};

use crate::jet::OBJECT_TYPE_TABLE;
use crate::jet::complex::ComplexCatalog;
use crate::jet::reader::Jet4TableReader;
use crate::port_errors::{map_open, map_open_with_path, no_database};
use crate::port_schema::table_def;
use crate::port_write;
use crate::types::FormatVersion;

/// The Jet4 backend as a [`StoragePort`](datacraft_core::port::StoragePort) (read/write).
#[derive(Debug, Default)]
pub struct Jet4Port {
    reader: Option<Rc<Jet4TableReader>>,
    tables: Vec<TableDef>,
    /// TDEF page of every catalogued table (the writer's identity).
    pages: Vec<(String, u32)>,
    /// Complex-column mapping (`MSysComplexColumns`); empty for Jet4.
    complex: ComplexCatalog,
    /// Named macros read at open (step 17.1, L4; read-only).
    macros: Vec<datacraft_core::macro_def::MacroDef>,
    /// Native form/report inventory read at open (phase 74, step 74.1;
    /// item M87; read-only).
    native_objects: Vec<datacraft_core::port::NativeObject>,
    /// Linked-table inventory read at open (phase 100, step 100.1; item
    /// M131; read-only, never resolved).
    links: Vec<datacraft_core::port::LinkedTable>,
    /// Extracted VBA project (step 17.2, L5; read-only).
    vba: Option<datacraft_core::vba::VbaProject>,
    /// Why the VBA extraction failed, if it did (observable degradation).
    vba_error: Option<String>,
    path: Option<PathBuf>,
    /// A sibling Access lock file detected at open (step 53.1, item M59):
    /// Access may hold the database open, so the session downgrades to
    /// read-only. DataCraft never creates or deletes lock files.
    lock_file: Option<PathBuf>,
    /// Whether the file itself was read-only at open (M147 bundled samples).
    read_only_file: bool,
    /// File facts and the bounded health verdict (phase 95, step 95.1).
    facts: SourceFacts,
    /// Test-only shared page-read counter, adopted by the reader on open.
    #[cfg(test)]
    reads_probe: std::rc::Rc<std::cell::Cell<usize>>,
    /// Test-only native-query override for end-to-end query tests.
    #[cfg(test)]
    native_queries_override: Option<Vec<datacraft_core::port::NativeQuery>>,
}

impl Jet4Port {
    /// Creates an unattached adapter.
    pub fn new() -> Self {
        Self::default()
    }

    /// The physical format of the open database, if any.
    fn opened_format(&self) -> Option<FormatVersion> {
        self.reader.as_ref().map(|reader| reader.header().format)
    }

    /// Test-only: overrides the catalog's native-query inventory (phase
    /// 154, M175).
    #[cfg(test)]
    pub(crate) fn with_test_native_queries(
        &mut self,
        queries: Vec<datacraft_core::port::NativeQuery>,
    ) {
        self.native_queries_override = Some(queries);
    }

    /// Test-only: the page-read counter the next open adopts (phase 154,
    /// M175).
    #[cfg(test)]
    pub(crate) fn page_reads_probe(&self) -> std::rc::Rc<std::cell::Cell<usize>> {
        std::rc::Rc::clone(&self.reads_probe)
    }

    /// The precise refusal for a locked session (step 53.1, item M59):
    /// the message names the lock file, the consequence and the remedy.
    fn locked_error(&self) -> PortError {
        let lock = self
            .lock_file
            .as_ref()
            .map(|lock| lock.display().to_string())
            .unwrap_or_default();
        PortError::Unsupported {
            reason: format!(
                "an Access lock file ({lock}) exists — the database opens \
                 read-only; close it in Access and remove the lock file to \
                 write here"
            ),
        }
    }
}

impl datacraft_core::port::DriverPort for Jet4Port {
    fn driver_id(&self) -> DriverId {
        DriverId::new("jet")
    }

    /// Per-session capabilities (phase 30, M17; ADR-7): Jet4/ACE are the
    /// read/write reference; an open Jet3 (Access 97) session is
    /// read-only — no writer exists for it. File creation is
    /// session-independent (Jet4 only, routed in `create_database`).
    fn capabilities(&self) -> DriverCapabilities {
        caps::capabilities(self)
    }

    fn open(&mut self, path: &Path, password: Option<&str>) -> Result<OpenedDatabase, PortError> {
        let reader = Jet4TableReader::open_with_password(path, password)
            .map_err(|error| map_open_with_path(error, path))?;
        #[cfg(test)]
        let reader = reader.with_shared_page_reads(std::rc::Rc::clone(&self.reads_probe));
        let format = match reader.header().format {
            FormatVersion::Jet3 => DatabaseFormat::Jet3,
            FormatVersion::Jet4 => DatabaseFormat::Jet4,
            FormatVersion::Ace => DatabaseFormat::Ace,
        };
        let complex = ComplexCatalog::read(&reader).map_err(map_open)?;
        let entries = collect_tables(&reader, &complex)?;
        let macros = crate::port_objects::macros_to_core(reader.macros().map_err(map_open)?);
        let catalog = reader.catalog().map_err(map_open)?;
        let native_objects = crate::port_objects::native_objects_to_core(catalog.clone());
        let links = crate::port_objects::linked_tables_to_core(catalog);
        let (vba, vba_error) = match reader.vba_project() {
            Ok(project) => (project.map(crate::port_objects::vba_to_core), None),
            // Extraction failure is reported through the port, not by
            // blocking the database open.
            Err(error) => (None, Some(error.to_string())),
        };
        let name = path.file_stem().map_or_else(
            || "database".to_owned(),
            |s| s.to_string_lossy().into_owned(),
        );
        self.tables = entries.iter().map(|(def, _)| def.clone()).collect();
        self.pages = entries
            .into_iter()
            .map(|(def, page)| (def.name, page))
            .collect();
        self.complex = complex;
        self.macros = macros;
        self.native_objects = native_objects;
        self.links = links;
        self.vba = vba;
        self.vba_error = vba_error;
        self.reader = Some(Rc::new(reader));
        self.path = Some(path.to_path_buf());
        self.lock_file = crate::port_lock::detect_lock_file(path);
        self.read_only_file = read_only::is_read_only_file(path);
        self.facts = crate::port_health::inspect(self.reader.as_ref().expect("just assigned"));
        Ok(OpenedDatabase {
            name,
            format,
            lock_file: self.lock_file.as_ref().map(|lock| {
                lock.file_name().map_or_else(
                    || lock.to_string_lossy().into_owned(),
                    |name| name.to_string_lossy().into_owned(),
                )
            }),
        })
    }

    fn close(&mut self) {
        self.reader = None;
        self.tables.clear();
        self.pages.clear();
        self.complex = ComplexCatalog::default();
        self.macros.clear();
        self.native_objects.clear();
        self.links.clear();
        self.vba = None;
        self.vba_error = None;
        self.path = None;
        self.lock_file = None;
        self.read_only_file = false;
        self.facts = SourceFacts::default();
    }
}
impl datacraft_core::port::CatalogPort for Jet4Port {
    fn tables(&self) -> Vec<TableDef> {
        self.tables.clone()
    }

    fn source_facts(&self) -> SourceFacts {
        self.facts.clone()
    }

    fn native_queries(&self) -> Result<Vec<datacraft_core::port::NativeQuery>, PortError> {
        #[cfg(test)]
        if let Some(queries) = &self.native_queries_override {
            return Ok(queries.clone());
        }
        let Some(reader) = self.reader.as_ref() else {
            return Ok(Vec::new());
        };
        Ok(crate::port_native::to_core(
            reader.native_queries().map_err(map_open)?,
        ))
    }

    fn macros(&self) -> Result<Vec<datacraft_core::macro_def::MacroDef>, PortError> {
        Ok(self.macros.clone())
    }

    fn native_objects(&self) -> Result<Vec<datacraft_core::port::NativeObject>, PortError> {
        Ok(self.native_objects.clone())
    }

    fn linked_tables(&self) -> Result<Vec<datacraft_core::port::LinkedTable>, PortError> {
        Ok(self.links.clone())
    }

    fn vba_project(&self) -> Result<Option<datacraft_core::vba::VbaProject>, PortError> {
        if let Some(reason) = &self.vba_error {
            return Err(PortError::Unsupported {
                reason: reason.clone(),
            });
        }
        Ok(self.vba.clone())
    }

    fn relationships(&self) -> Result<Vec<datacraft_core::port::Relationship>, PortError> {
        relationships::list(self)
    }

    fn relationship_groups(&self) -> Option<Vec<datacraft_core::port::RelationshipGroup>> {
        relationships::groups(self)
    }
}
impl datacraft_core::port::RowWritePort for Jet4Port {
    fn insert_row(&mut self, table: &str, values: &[FieldValue]) -> Result<(), PortError> {
        rows::insert_row(self, table, values)
    }

    /// Restores a previously read row image, including its engine-assigned
    /// AutoNumber (step 28.1, item U14). The writer accepts the explicit
    /// value; the table's counter stays untouched, so later inserts cannot
    /// collide with the restored identity.
    fn restore_row(&mut self, table: &str, values: &[FieldValue]) -> Result<(), PortError> {
        let page = self.page_of(table)?;
        let definition = self.definition_of(table)?.clone();
        // The restore path is an insert (an undo re-adding a row) — the
        // referential check applies (phase 104, step 104.2; M137).
        rows_validation::check_orphans(self, table, &definition, values)?;
        let values = port_write::to_storage_values_for_restore(&definition.fields, values)?;
        self.with_row_writer(|writer| writer.insert_row(page, &values))?;
        Ok(())
    }

    fn update_row(
        &mut self,
        table: &str,
        row: usize,
        values: &[FieldValue],
    ) -> Result<(), PortError> {
        rows::update_row(self, table, row, values)
    }

    fn delete_row(&mut self, table: &str, row: usize) -> Result<(), PortError> {
        rows::delete_row(self, table, row)
    }

    fn write_row_ops(
        &mut self,
        table: &str,
        ops: &[datacraft_core::port::RowWriteOp],
    ) -> Result<(), PortError> {
        rows::write_row_ops(self, table, ops)
    }
}
impl datacraft_core::port::SchemaPort for Jet4Port {
    fn create_table(&mut self, definition: &TableDef) -> Result<(), PortError> {
        let columns = port_write::table_to_columns(definition)?;
        let primary = port_write::primary_key_ids(definition, &columns);
        let name = definition.name.clone();
        self.with_writer(|writer| writer.create_table_with_primary(&name, &columns, &primary))?;
        Ok(())
    }

    fn drop_table(&mut self, name: &str) -> Result<String, PortError> {
        if self.reader.is_none() {
            return Err(no_database());
        }
        let Some((canonical, page)) = self
            .pages
            .iter()
            .find(|(candidate, _)| candidate.eq_ignore_ascii_case(name))
            .map(|(candidate, page)| (candidate.clone(), *page))
        else {
            return Err(PortError::TableNotFound(name.to_owned()));
        };
        self.with_writer(|writer| writer.drop_table(page))?;
        Ok(canonical)
    }

    fn alter_table(
        &mut self,
        table: &str,
        change: datacraft_core::port::SchemaChange,
    ) -> Result<(), PortError> {
        if self.reader.is_none() {
            return Err(no_database());
        }
        let Some(page) = self
            .pages
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case(table))
            .map(|(_, page)| *page)
        else {
            return Err(PortError::TableNotFound(table.to_owned()));
        };
        self.with_writer(|writer| writer.alter_table(page, &change))?;
        Ok(())
    }

    fn rename_table(&mut self, table: &str, new_name: &str) -> Result<String, PortError> {
        if self.reader.is_none() {
            return Err(no_database());
        }
        let Some(canonical) = self
            .pages
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case(table))
            .map(|(name, _)| name.clone())
        else {
            return Err(PortError::TableNotFound(table.to_owned()));
        };
        if self.pages.iter().any(|(name, _)| {
            !name.eq_ignore_ascii_case(&canonical) && name.eq_ignore_ascii_case(new_name)
        }) {
            return Err(PortError::WriteFailed {
                detail: format!("duplicate table name {new_name:?}"),
            });
        }
        self.with_writer(|writer| writer.rename_table(&canonical, new_name))?;
        Ok(new_name.to_owned())
    }

    fn create_relationship(
        &mut self,
        relationship: &datacraft_core::port::Relationship,
    ) -> Result<(), PortError> {
        relationships::create(self, relationship)
    }

    fn delete_relationship(
        &mut self,
        relationship: &datacraft_core::port::Relationship,
    ) -> Result<(), PortError> {
        relationships::delete(self, relationship)
    }
}
impl datacraft_core::port::MaintenancePort for Jet4Port {
    fn create_database(&mut self, path: &Path, format: DatabaseFormat) -> Result<(), PortError> {
        match format {
            DatabaseFormat::Jet4 => {
                let created = crate::jet::encode::now_as_ole_date();
                crate::jet::create::create_jet4_file(path, created).map_err(|error| {
                    PortError::WriteFailed {
                        detail: format!("{}: {error}", path.display()),
                    }
                })
            }
            DatabaseFormat::Jet3 => Err(PortError::Unsupported {
                reason: "Jet3 (Access 97) files are never created — create a Jet4 database"
                    .to_owned(),
            }),
            DatabaseFormat::Ace => Err(PortError::Unsupported {
                reason: "ACE 2007+ files cannot be created yet — create a Jet4 database".to_owned(),
            }),
            DatabaseFormat::Sqlite => Err(PortError::Unsupported {
                reason: "SQLite files are created by the SQLite backend, not the Jet backend"
                    .to_owned(),
            }),
            DatabaseFormat::Csv => Err(PortError::Unsupported {
                reason: "CSV directories are created by the CSV driver, not the Jet backend"
                    .to_owned(),
            }),
            // `DatabaseFormat` is non_exhaustive (M32): a family this build
            // does not know is refused precisely.
            other => Err(unknown_format(other)),
        }
    }

    fn save_as(&mut self, path: &Path, password: Option<&str>) -> Result<(), PortError> {
        password::save_as(self, path, password)
    }

    /// Rewrites the open file with a new password (step 27.2, item M14).
    fn change_password(&mut self, new_password: Option<&str>) -> Result<(), PortError> {
        password::change_password(self, new_password)
    }

    fn compact(&mut self) -> Result<(), PortError> {
        compact::compact(self)
    }

    fn salvage(
        &mut self,
        path: &Path,
        target: Option<&Path>,
    ) -> Result<datacraft_core::salvage::SalvageReport, PortError> {
        salvage::salvage(self, path, target)
    }
}

mod caps;
mod cascades;
mod compact;
mod password;
mod read_only;
mod reads;
mod relationships;
mod rows;
mod rows_validation;
mod salvage;
mod writes;

/// Enumerates user tables through the catalog with their TDEF pages.
/// Complex backing tables (`f_<guid>_*`) are hidden — they belong to their
/// owning column, not to the navigation pane.
fn collect_tables(
    reader: &Jet4TableReader,
    complex: &ComplexCatalog,
) -> Result<Vec<(TableDef, u32)>, PortError> {
    let mut tables = Vec::new();
    for entry in reader.catalog().map_err(map_open)? {
        if entry.object_type != OBJECT_TYPE_TABLE {
            continue;
        }
        let Some(tdef_page) = entry.tdef_page else {
            continue;
        };
        if entry.name.starts_with("MSys") || complex.is_flat_page(tdef_page) {
            continue;
        }
        let def = reader.table_def(tdef_page).map_err(map_open)?;
        tables.push((
            table_def(&entry.name, tdef_page, &def, reader, complex)?,
            tdef_page,
        ));
    }
    Ok(tables)
}

#[cfg(test)]
#[path = "port_adapter_tests.rs"]
mod tests;

/// Precise refusal for a format family this build does not know (the
/// `DatabaseFormat` vocabulary is non_exhaustive, M32).
fn unknown_format(format: DatabaseFormat) -> PortError {
    PortError::Unsupported {
        reason: format!("the Jet backend does not create {format:?} databases"),
    }
}

impl datacraft_core::port::NativeSqlPort for Jet4Port {}
