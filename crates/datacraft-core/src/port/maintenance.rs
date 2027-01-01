//! File-level maintenance: create, copy, password, compact, salvage and
//! conversion (phase 137, step 137.2; item M160; split from `port.rs`).

use super::{DatabaseFormat, PortError};

/// Whole-file operations that leave the row store behind.
pub trait MaintenancePort {
    /// Creates a new, empty database file at `path` (phase 29, item H44).
    /// The file must not exist yet; creating never opens the database —
    /// the caller dispatches [`DriverPort::open`](super::DriverPort::open)
    /// afterwards. Backends that cannot create files answer a precise
    /// `Unsupported` (the default).
    fn create_database(
        &mut self,
        path: &std::path::Path,
        format: DatabaseFormat,
    ) -> Result<(), PortError> {
        let _ = (path, format);
        Err(PortError::Unsupported {
            reason: "creating database files is not supported by this backend".to_owned(),
        })
    }
    /// Writes a copy of the open database to `path` (step 27.2, item
    /// M14). `password` protects the copy; `None` writes an unencrypted
    /// copy. The original stays untouched. Backends without a copy path
    /// answer a precise `Unsupported` (the default); a backend with copy
    /// support but no password surface refuses `Some(password)` itself.
    fn save_as(&mut self, path: &std::path::Path, password: Option<&str>) -> Result<(), PortError> {
        let _ = (path, password);
        Err(PortError::Unsupported {
            reason: "saving database copies is not supported by this backend".to_owned(),
        })
    }
    /// Replaces the open database's password in place (step 27.2, item
    /// M14); `None` removes the protection. Backends without a password
    /// surface answer a precise `Unsupported` (the default).
    fn change_password(&mut self, new_password: Option<&str>) -> Result<(), PortError> {
        let _ = new_password;
        Err(PortError::Unsupported {
            reason: "changing database passwords is not supported by this backend".to_owned(),
        })
    }
    /// Compacts the open database in place (phase 95, step 95.2; item
    /// M126): reads everything, writes a fresh verified file of the same
    /// family, swaps it atomically at the original path and refreshes the
    /// session. Backends without a compact path answer a precise
    /// `Unsupported` (the default).
    fn compact(&mut self) -> Result<(), PortError> {
        Err(PortError::Unsupported {
            reason: "compacting is not supported by this backend".to_owned(),
        })
    }
    /// Salvages the damaged database at `path` (phase 112, step 112.2;
    /// roadmap §10). The source is read-only, the scan is page-local, and
    /// `target` (when given) names a new verified output file that must not
    /// exist. Backends without a salvage path answer a precise `Unsupported`
    /// (the default).
    fn salvage(
        &mut self,
        path: &std::path::Path,
        target: Option<&std::path::Path>,
    ) -> Result<crate::salvage::SalvageReport, PortError> {
        let _ = (path, target);
        Err(PortError::Unsupported {
            reason: "salvaging damaged files is not supported by this backend".to_owned(),
        })
    }
    /// Converts the open database into a new file of `format` (phase
    /// 109, step 109.1; roadmap §19 stage 3): schema, rows and
    /// relationships move, the source stays untouched and open, the
    /// target file must not exist. Single-family backends answer a
    /// precise `Unsupported` (the default) — the conversion lives on
    /// the composite, which sees both driver families.
    fn convert_to(
        &mut self,
        path: &std::path::Path,
        format: DatabaseFormat,
    ) -> Result<(), PortError> {
        let _ = (path, format);
        Err(PortError::Unsupported {
            reason: "cross-format conversion is not supported by this backend".to_owned(),
        })
    }
}
