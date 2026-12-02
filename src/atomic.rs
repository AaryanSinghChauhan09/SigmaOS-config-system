//! Atomic file writes.
//!
//! All configuration persistence goes through [`atomic_write`]:
//! content is written to a temporary file in the same directory,
//! flushed and fsynced, then renamed over the target. Readers never
//! observe a partially-written file, and a crash mid-write leaves the
//! previous version intact (atomic-operations principle).

use crate::error::ConfigError;
use std::fs::{self, File};
use std::io::Write;
use std::path::Path;

/// Write `contents` to `path` atomically.
///
/// Steps: create `<path>.tmp-<pid>` in the same directory (same
/// filesystem, so `rename` is atomic), write, `sync_all`, then
/// `rename` over `path`. The temp file is removed on any error.
pub fn atomic_write(path: &Path, contents: &str) -> Result<(), ConfigError> {
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(parent)?;

    let tmp = parent.join(format!(
        ".{}.tmp-{}",
        path.file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "config".into()),
        std::process::id()
    ));

    let write_result = (|| -> std::io::Result<()> {
        let mut f = File::create(&tmp)?;
        f.write_all(contents.as_bytes())?;
        f.sync_all()?;
        drop(f);
        fs::rename(&tmp, path)?;
        Ok(())
    })();

    if write_result.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    write_result?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;

    fn tmp_file(tag: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("sigmaos-atomic-{tag}"));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d.join("config.toml")
    }

    #[test]
    fn write_creates_file_with_content() {
        // Arrange
        let path = tmp_file("basic");
        // Act
        atomic_write(&path, "key = \"value\"\n").unwrap();
        // Assert
        assert_eq!(fs::read_to_string(&path).unwrap(), "key = \"value\"\n");
    }

    #[test]
    fn write_replaces_existing_atomically() {
        // Arrange
        let path = tmp_file("replace");
        fs::write(&path, "old").unwrap();
        // Act
        atomic_write(&path, "new-content").unwrap();
        // Assert
        assert_eq!(fs::read_to_string(&path).unwrap(), "new-content");
    }

    #[test]
    fn write_creates_parent_dirs() {
        // Arrange
        let dir = std::env::temp_dir().join("sigmaos-atomic-nested");
        let _ = fs::remove_dir_all(&dir);
        let path = dir.join("deep").join("config.toml");
        // Act
        atomic_write(&path, "x=1").unwrap();
        // Assert
        assert!(path.exists());
    }

    #[test]
    fn write_leaves_no_temp_files() {
        // Arrange
        let dir = std::env::temp_dir().join("sigmaos-atomic-clean");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("c.toml");
        // Act
        atomic_write(&path, "data").unwrap();
        // Assert
        let leftovers: Vec<_> = fs::read_dir(&dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_name().to_string_lossy().contains(".tmp-"))
            .collect();
        assert!(leftovers.is_empty());
    }

    #[test]
    fn write_large_content_roundtrips() {
        // Arrange
        let path = tmp_file("large");
        let big = "x".repeat(1 << 20);
        // Act
        atomic_write(&path, &big).unwrap();
        // Assert
        let mut s = String::new();
        File::open(&path).unwrap().read_to_string(&mut s).unwrap();
        assert_eq!(s.len(), 1 << 20);
    }
}
