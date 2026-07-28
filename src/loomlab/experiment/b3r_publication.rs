use crate::loomlab::experiment::B3rProgressLog;
use serde::Serialize;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

#[derive(Debug, thiserror::Error)]
pub enum B3rPublicationError {
    #[error("B3r report serialization failed")]
    Serialization,
    #[error("B3r report publication failed")]
    Io(#[from] std::io::Error),
    #[error("an existing B3r report differs from the regenerated report")]
    ExistingReportMismatch,
}

struct PendingPublication {
    path: PathBuf,
    armed: bool,
}

impl Drop for PendingPublication {
    fn drop(&mut self) {
        if self.armed {
            let _ = fs::remove_file(&self.path);
        }
    }
}

/// Serializes the complete value before creating a sibling pending file, then
/// renames it into place. Existing byte-identical output is accepted; an
/// existing different report fails closed.
/// Implements `impl:LAB-ATOMIC-B3R-COORDINATOR-PUBLICATION`.
pub fn publish_b3r_json_atomically<T: Serialize>(
    output: &Path,
    value: &T,
    progress: B3rProgressLog,
) -> Result<(), B3rPublicationError> {
    progress.emit("publication.serialization_started", 0, 1);
    let mut bytes =
        serde_json::to_vec_pretty(value).map_err(|_| B3rPublicationError::Serialization)?;
    bytes.push(b'\n');
    progress.emit("publication.serialization_completed", 1, 1);

    if let Some(parent) = output
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        fs::create_dir_all(parent)?;
    }
    if output.exists() {
        return if fs::read(output)? == bytes {
            progress.emit("publication.existing_identical", 1, 1);
            Ok(())
        } else {
            Err(B3rPublicationError::ExistingReportMismatch)
        };
    }

    let file_name = output
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::InvalidInput, "missing filename"))?;
    let pending_path =
        output.with_file_name(format!(".{file_name}.pending-{}", std::process::id()));
    let mut pending = PendingPublication {
        path: pending_path.clone(),
        armed: true,
    };
    progress.emit("publication.write_started", 0, 1);
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&pending_path)?;
    file.write_all(&bytes)?;
    file.sync_all()?;
    drop(file);
    fs::rename(&pending_path, output)?;
    pending.armed = false;
    progress.emit("publication.completed", 1, 1);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn atomic_publication_accepts_identical_output_and_rejects_mismatch() {
        let directory = std::env::temp_dir().join(format!(
            "loomlab-b3r-publication-test-{}",
            std::process::id()
        ));
        fs::create_dir_all(&directory).unwrap();
        let output = directory.join("report.json");
        let _ = fs::remove_file(&output);
        publish_b3r_json_atomically(&output, &vec![1_u8, 2, 3], B3rProgressLog::silent()).unwrap();
        publish_b3r_json_atomically(&output, &vec![1_u8, 2, 3], B3rProgressLog::silent()).unwrap();
        assert!(matches!(
            publish_b3r_json_atomically(&output, &vec![1_u8, 2, 4], B3rProgressLog::silent()),
            Err(B3rPublicationError::ExistingReportMismatch)
        ));
        fs::remove_file(output).unwrap();
        fs::remove_dir(directory).unwrap();
    }
}
