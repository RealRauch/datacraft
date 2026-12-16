//! In-memory storage port for headless tests (split from `port.rs` to keep
//! every file under the size gate).

use std::collections::HashMap;

use crate::port::{
    DatabaseFormat, DriverCapabilities, DriverId, OpenedDatabase, PortError, Relationship,
    RelationshipGroup,
};
use crate::schema::{FieldValue, TableDef};

type EqualityIndexRow = (String, String, FieldValue, Vec<Vec<FieldValue>>);
type RangeIndexRow = (
    String,
    String,
    Option<FieldValue>,
    Option<FieldValue>,
    Vec<Vec<FieldValue>>,
);

/// In-memory backend for headless tests and early UI wiring (no filesystem
/// involvement).
#[derive(Debug, Default)]
pub struct MockPort {
    tables: Vec<TableDef>,
    rows: HashMap<String, Vec<Vec<FieldValue>>>,
    relationships: Vec<Relationship>,
    /// Constraint groupings the mock reports (step 87.1, item M103);
    /// `None` — tests without groupings exercise the pair fallback.
    relationship_groups: Option<Vec<RelationshipGroup>>,
    macros: Vec<crate::macro_def::MacroDef>,
    /// When set, `macros` fails with this reason (M10-analog; the
    /// readiness suite constructs the degraded-open shape).
    macros_error: Option<String>,
    vba: Option<crate::vba::VbaProject>,
    vba_error: Option<String>,
    /// When set, `native_queries` fails with this reason (M10 tests).
    native_queries_error: Option<String>,
    /// Native query inventory (M3 surface; set by tests).
    native_queries: Vec<crate::port::NativeQuery>,
    /// File-owned views (phase 73, step 73.1; M90) — read-only.
    native_views: Vec<crate::port::NativeView>,
    /// Read-only index/trigger inventory (phase 73, step 73.2; M90).
    indexes: Vec<crate::port::SourceIndex>,
    triggers: Vec<crate::port::SourceTrigger>,
    /// Driver facts and the health verdict (phase 73, step 73.3; M91).
    source_facts: crate::port::SourceFacts,
    /// Native Access form/report inventory (phase 74, step 74.1; M87).
    native_objects: Vec<crate::port::NativeObject>,
    /// Linked-table inventory (phase 100, step 100.2; M131).
    links: Vec<crate::port::LinkedTable>,
    /// Column definitions of the native views, for read windows.
    view_defs: Vec<TableDef>,
    opened: Option<OpenedDatabase>,
    open_fail: Option<String>,
    write_fail: Option<String>,
    read_fail: Option<String>,
    /// When set, the index read seam answers `Corrupt` while plain reads
    /// keep working (phase 151, M170 propagation tests).
    index_fail: Option<String>,
    /// Canned equality results of the index read seam (table, column, value, rows).
    index_rows: Vec<EqualityIndexRow>,
    /// Canned range results of the index read seam
    /// (table, column, low, high, rows).
    range_rows: Vec<RangeIndexRow>,
    /// How many index reads went through the test seam (phase 154, M175).
    pub index_probe_calls: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    /// When set, `open` requires this database password (M5 tests).
    password: Option<String>,
    /// Overrides the reported capabilities (phase 30, M17: restricted-
    /// driver simulations). `None` reports the honest mock default.
    reported_capabilities: Option<DriverCapabilities>,
    /// The lock-file name `open` reports (step 53.2, item M59 —
    /// simulated Access co-existence; combine with `with_capabilities`
    /// for the read-only shape).
    lock_file: Option<String>,
    /// Number of successful `open` calls (observability for tests).
    pub open_calls: usize,
    /// Number of `close` calls (observability for tests).
    pub close_calls: usize,
    /// Save-As calls recorded for core tests (path, password).
    pub save_as_calls: Vec<(std::path::PathBuf, Option<String>)>,
    /// Password-change calls recorded for core tests.
    pub change_password_calls: Vec<Option<String>>,
    /// When set, `convert_to` fails with this reason (conversion tests).
    convert_fail: Option<String>,
    /// Overrides the `DatabaseFormat` the open reports (conversion
    /// scope tests: Jet3 and CSV source simulations).
    reported_format: Option<DatabaseFormat>,
    /// The report `salvage` answers (phase 112, step 112.2); `None` keeps
    /// the honest trait default (`Unsupported`).
    salvage_report: Option<crate::salvage::SalvageReport>,
    /// When set, `salvage` fails with this reason (112.2 failure path).
    salvage_fail: Option<String>,
}

mod alter;
mod builders;
mod rename;
mod rows;

/// Out-of-range error for a single addressed row.
fn out_of_range(table: &str, row: usize, row_count: usize) -> PortError {
    PortError::OutOfRange {
        table: table.to_owned(),
        start: row,
        len: 1,
        row_count,
    }
}

impl crate::port::DriverPort for MockPort {
    fn driver_id(&self) -> DriverId {
        DriverId::new("mock")
    }

    /// The honest mock default: everything DataCraft's commands can
    /// drive except atomic batches (the trait default applies batches
    /// one by one) and passwords (the mock ignores them).
    fn capabilities(&self) -> DriverCapabilities {
        self.reported_capabilities.unwrap_or_else(|| {
            let mut caps = DriverCapabilities::full();
            caps.passwords = false;
            caps
        })
    }

    fn open(
        &mut self,
        path: &std::path::Path,
        password: Option<&str>,
    ) -> Result<OpenedDatabase, PortError> {
        if let Some(detail) = &self.open_fail {
            return Err(PortError::OpenFailed {
                detail: detail.clone(),
            });
        }
        if let Some(expected) = &self.password {
            match password {
                None => {
                    return Err(PortError::PasswordRequired {
                        path: path.display().to_string(),
                    });
                }
                Some(given) if given != expected => {
                    return Err(PortError::WrongPassword {
                        path: path.display().to_string(),
                    });
                }
                Some(_) => {}
            }
        }
        self.open_calls += 1;
        let name = path
            .file_stem()
            .map_or_else(|| "mock".to_owned(), |s| s.to_string_lossy().into_owned());
        let opened = self
            .opened
            .get_or_insert(OpenedDatabase {
                name,
                format: self.reported_format.unwrap_or(DatabaseFormat::Jet4),
                lock_file: self.lock_file.clone(),
            })
            .clone();
        Ok(opened)
    }

    fn close(&mut self) {
        self.close_calls += 1;
        self.opened = None;
    }
}
impl crate::port::CatalogPort for MockPort {
    fn tables(&self) -> Vec<TableDef> {
        self.tables.clone()
    }

    fn native_views(&self) -> Result<Vec<crate::port::NativeView>, PortError> {
        Ok(self.native_views.clone())
    }

    fn indexes(&self) -> Result<Vec<crate::port::SourceIndex>, PortError> {
        Ok(self.indexes.clone())
    }

    fn triggers(&self) -> Result<Vec<crate::port::SourceTrigger>, PortError> {
        Ok(self.triggers.clone())
    }

    fn source_facts(&self) -> crate::port::SourceFacts {
        self.source_facts.clone()
    }

    fn native_objects(&self) -> Result<Vec<crate::port::NativeObject>, PortError> {
        Ok(self.native_objects.clone())
    }

    fn linked_tables(&self) -> Result<Vec<crate::port::LinkedTable>, PortError> {
        Ok(self.links.clone())
    }

    fn relationships(&self) -> Result<Vec<Relationship>, PortError> {
        Ok(self.relationships.clone())
    }

    fn relationship_groups(&self) -> Option<Vec<RelationshipGroup>> {
        self.relationship_groups.clone()
    }

    fn macros(&self) -> Result<Vec<crate::macro_def::MacroDef>, PortError> {
        if let Some(reason) = &self.macros_error {
            return Err(PortError::Unsupported {
                reason: reason.clone(),
            });
        }
        Ok(self.macros.clone())
    }

    fn native_queries(&self) -> Result<Vec<crate::port::NativeQuery>, PortError> {
        if let Some(reason) = &self.native_queries_error {
            return Err(PortError::Unsupported {
                reason: reason.clone(),
            });
        }
        Ok(self.native_queries.clone())
    }

    fn vba_project(&self) -> Result<Option<crate::vba::VbaProject>, PortError> {
        if let Some(reason) = &self.vba_error {
            return Err(PortError::Unsupported {
                reason: reason.clone(),
            });
        }
        Ok(self.vba.clone())
    }
}
impl crate::port::SchemaPort for MockPort {
    fn create_table(&mut self, definition: &TableDef) -> Result<(), PortError> {
        if let Some(detail) = &self.write_fail {
            return Err(PortError::WriteFailed {
                detail: detail.clone(),
            });
        }
        self.tables.push(definition.clone());
        Ok(())
    }

    fn drop_table(&mut self, name: &str) -> Result<String, PortError> {
        if let Some(detail) = &self.write_fail {
            return Err(PortError::WriteFailed {
                detail: detail.clone(),
            });
        }
        self.reject_view(name)?;
        let pos = self
            .tables
            .iter()
            .position(|t| t.name.to_lowercase() == name.to_lowercase())
            .ok_or_else(|| PortError::TableNotFound(name.to_owned()))?;
        Ok(self.tables.remove(pos).name)
    }

    fn alter_table(
        &mut self,
        table: &str,
        change: crate::port::SchemaChange,
    ) -> Result<(), PortError> {
        self.reject_view(table)?;
        alter::alter(self, table, change)
    }

    fn rename_table(&mut self, table: &str, new_name: &str) -> Result<String, PortError> {
        rename::rename(self, table, new_name)
    }

    fn create_relationship(&mut self, relationship: &Relationship) -> Result<(), PortError> {
        if let Some(detail) = &self.write_fail {
            return Err(PortError::WriteFailed {
                detail: detail.clone(),
            });
        }
        if self.relationships.iter().any(|entry| entry == relationship) {
            return Err(PortError::WriteFailed {
                detail: format!("duplicate relationship {relationship:?}"),
            });
        }
        self.relationships.push(relationship.clone());
        Ok(())
    }

    fn delete_relationship(&mut self, relationship: &Relationship) -> Result<(), PortError> {
        if let Some(detail) = &self.write_fail {
            return Err(PortError::WriteFailed {
                detail: detail.clone(),
            });
        }
        let Some(position) = self
            .relationships
            .iter()
            .position(|entry| entry == relationship)
        else {
            return Err(PortError::WriteFailed {
                detail: format!("relationship {relationship:?} not found"),
            });
        };
        self.relationships.remove(position);
        Ok(())
    }
}
impl crate::port::MaintenancePort for MockPort {
    /// In-memory compact is a no-op success: the mock holds no pages, so
    /// the command path and its capability gate stay testable without a
    /// file (phase 95, step 95.2).
    fn compact(&mut self) -> Result<(), PortError> {
        Ok(())
    }

    /// Answers the configured salvage report or fails with the configured
    /// reason (phase 112, step 112.2).
    fn salvage(
        &mut self,
        _path: &std::path::Path,
        _target: Option<&std::path::Path>,
    ) -> Result<crate::salvage::SalvageReport, PortError> {
        if let Some(reason) = &self.salvage_fail {
            return Err(PortError::Unsupported {
                reason: reason.clone(),
            });
        }
        self.salvage_report
            .clone()
            .ok_or_else(|| PortError::Unsupported {
                reason: "salvaging damaged files is not supported by this backend".to_owned(),
            })
    }

    fn create_database(
        &mut self,
        path: &std::path::Path,
        format: DatabaseFormat,
    ) -> Result<(), PortError> {
        if let Some(detail) = &self.write_fail {
            return Err(PortError::WriteFailed {
                detail: detail.clone(),
            });
        }
        let _ = (path, format);
        Ok(())
    }

    fn save_as(&mut self, path: &std::path::Path, password: Option<&str>) -> Result<(), PortError> {
        if let Some(detail) = &self.write_fail {
            return Err(PortError::WriteFailed {
                detail: detail.clone(),
            });
        }
        self.save_as_calls
            .push((path.to_path_buf(), password.map(str::to_owned)));
        Ok(())
    }

    fn change_password(&mut self, new_password: Option<&str>) -> Result<(), PortError> {
        if let Some(detail) = &self.write_fail {
            return Err(PortError::WriteFailed {
                detail: detail.clone(),
            });
        }
        self.change_password_calls
            .push(new_password.map(str::to_owned));
        Ok(())
    }

    /// In-memory conversion is a recorded success (or the configured
    /// failure): the mock holds no files, so the dispatch path and its
    /// refusals stay testable without a filesystem (phase 109, 109.1).
    fn convert_to(
        &mut self,
        path: &std::path::Path,
        format: DatabaseFormat,
    ) -> Result<(), PortError> {
        if let Some(reason) = &self.convert_fail {
            return Err(PortError::Unsupported {
                reason: reason.clone(),
            });
        }
        let _ = (path, format);
        Ok(())
    }
}

impl crate::port::NativeSqlPort for MockPort {}

#[cfg(test)]
mod tests;
