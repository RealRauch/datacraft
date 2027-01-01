//! SQLite file creation (split from `lib.rs` for the file-size gate in
//! phase 73).

use std::path::Path;

use datacraft_core::port::{DatabaseFormat, PortError};
use rusqlite::Connection;

use super::SqlitePort;
use crate::mapping::no_database;

pub(super) fn create(path: &Path, format: DatabaseFormat) -> Result<(), PortError> {
    if format != DatabaseFormat::Sqlite {
        return Err(PortError::Unsupported {
            reason: "the SQLite backend creates SQLite databases only — use the Jet \
                     backend for Jet4 files"
                .to_owned(),
        });
    }
    if path.exists() {
        return Err(PortError::WriteFailed {
            detail: format!(
                "{}: file already exists — creating would overwrite it",
                path.display()
            ),
        });
    }
    // `Connection::open` creates a zero-byte file; VACUUM materializes
    // the real database header so format detection sniffs the fresh
    // file. A failed create leaves no debris behind.
    let outcome = initialize(path);
    if outcome.is_err() {
        let _ = std::fs::remove_file(path);
    }
    outcome
}

/// Creates and initializes a brand-new SQLite database file.
fn initialize(path: &Path) -> Result<(), PortError> {
    let failed = |stage: &str, e: rusqlite::Error| PortError::WriteFailed {
        detail: format!("{}: {stage}: {e}", path.display()),
    };
    let conn = Connection::open(path).map_err(|e| failed("opening", e))?;
    conn.execute_batch("VACUUM")
        .map_err(|e| failed("initializing", e))?;
    conn.close().map_err(|(_, e)| failed("closing", e))?;
    Ok(())
}

/// Writes a consistent, unencrypted copy through SQLite itself. The staged
/// database is streamed into an exclusively created target, so an existing
/// file is never overwritten and a failed copy removes its partial output.
pub(super) fn save_as(
    port: &SqlitePort,
    path: &Path,
    password: Option<&str>,
) -> Result<(), PortError> {
    if password.is_some() {
        return Err(PortError::Unsupported {
            reason: "SQLite databases cannot be password-protected — save an unencrypted copy"
                .to_owned(),
        });
    }
    if path.exists() {
        return Err(PortError::WriteFailed {
            detail: format!("{}: the target file already exists", path.display()),
        });
    }
    let conn = port.conn.as_ref().ok_or_else(no_database)?;
    let staging = datacraft_core::atomic_write::staging_path(path);
    let _ = std::fs::remove_file(&staging);
    let staging_text = staging.to_str().ok_or_else(|| PortError::Unsupported {
        reason: format!(
            "{}: SQLite save-as needs a UTF-8 target path",
            path.display()
        ),
    })?;
    if let Err(error) = conn.execute("VACUUM INTO ?1", [staging_text]) {
        let _ = std::fs::remove_file(&staging);
        return Err(PortError::WriteFailed {
            detail: format!("{}: {error}", path.display()),
        });
    }

    let copy = (|| -> std::io::Result<()> {
        let mut input = std::fs::File::open(&staging)?;
        let mut output = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)?;
        if let Err(error) = std::io::copy(&mut input, &mut output).and_then(|_| output.sync_all()) {
            drop(output);
            let _ = std::fs::remove_file(path);
            return Err(error);
        }
        Ok(())
    })();
    let _ = std::fs::remove_file(&staging);
    copy.map_err(|error| PortError::WriteFailed {
        detail: format!("{}: {error}", path.display()),
    })
}
