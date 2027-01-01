//! Read-only file sessions (M147): bundled samples open for reads and
//! separate copies, never for in-place writes.

use std::path::Path;

use datacraft_core::port::PortError;

use super::Jet4Port;

pub(super) fn is_read_only_file(path: &Path) -> bool {
    std::fs::metadata(path)
        .map(|metadata| metadata.permissions().readonly())
        .unwrap_or(false)
}

impl Jet4Port {
    pub(super) fn read_only(&self) -> bool {
        self.lock_file.is_some() || self.read_only_file
    }

    pub(super) fn write_refusal(&self) -> Option<PortError> {
        if self.lock_file.is_some() {
            return Some(self.locked_error());
        }
        self.read_only_file.then(|| PortError::Unsupported {
            reason: "the database file is read-only — save a separate copy to modify it".to_owned(),
        })
    }
}
