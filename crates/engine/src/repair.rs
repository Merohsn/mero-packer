use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::error::Result;
use crate::format::{detect, ArchiveFormat};

/// What a repair attempt did.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RepairReport {
    pub ok: bool,
    pub message: String,
    /// Where the rebuilt archive was written, when one was.
    pub output: Option<String>,
}

/// Rebuild an archive from its recovery records, beside the original. The
/// damaged file is left alone: a repair that overwrites its own evidence is
/// worse than no repair.
///
/// Only RAR carries recovery records, so only RAR can be repaired here.
pub fn repair(path: &Path, _password: Option<&str>) -> Result<RepairReport> {
    match detect(path) {
        ArchiveFormat::Rar => repair_rar(path),
        ArchiveFormat::Zip | ArchiveFormat::SevenZ => Ok(RepairReport {
            ok: false,
            message: "This archive has no recovery records to rebuild from. Repair works on RAR archives that were created with recovery records; for other formats, run Test to see which files are damaged, then extract the rest."
                .to_string(),
            output: None,
        }),
        _ => Ok(RepairReport {
            ok: false,
            message: "Repair works on RAR archives that carry recovery records.".to_string(),
            output: None,
        }),
    }
}

fn repair_rar(path: &Path) -> Result<RepairReport> {
    let archive = rars::ArchiveReader::read_path(path)?;
    let out = rebuilt_path(path);
    let mut file = fs::File::create(&out)?;
    let result = archive.repair_recovery_to(&mut file);
    drop(file);

    match result {
        Ok(()) => {
            let bytes = fs::metadata(&out).map(|m| m.len()).unwrap_or(0);
            Ok(RepairReport {
                ok: true,
                message: format!(
                    "Rebuilt {bytes} bytes from the recovery records. The original is untouched."
                ),
                output: Some(out.to_string_lossy().to_string()),
            })
        }
        Err(error) => {
            let _ = fs::remove_file(&out);
            Ok(RepairReport {
                ok: false,
                message: format!(
                    "This archive did not rebuild: {error}. Either it has no recovery records, or the damage is past what they cover."
                ),
                output: None,
            })
        }
    }
}

fn rebuilt_path(path: &Path) -> PathBuf {
    let stem = path
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "archive".to_string());
    let parent = path.parent().map(|p| p.to_path_buf()).unwrap_or_default();
    parent.join(format!("{stem} rebuilt.rar"))
}
