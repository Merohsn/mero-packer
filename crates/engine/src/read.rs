use std::fs::File;
use std::io::Read;
use std::path::Path;

use serde::Serialize;

use crate::error::{Error, Result};
use crate::format::{detect, ArchiveFormat};
use crate::listing::reader_for;

/// How much of a file the viewer reads. Big enough for a text file, small
/// enough that a 4 GB video never lands in the window.
pub const DEFAULT_LIMIT: u32 = 262_144;

/// One member's opening bytes, shaped for the viewer.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EntryData {
    pub path: String,
    /// Size as the archive records it.
    pub size: u64,
    /// How many bytes are in `text`/`hex`.
    pub shown: usize,
    pub truncated: bool,
    /// "text", "binary" or "toolarge".
    pub kind: String,
    pub text: String,
    pub hex: String,
}

pub fn read_entry(
    path: &Path,
    member: &str,
    password: Option<&str>,
    limit: Option<u32>,
) -> Result<EntryData> {
    let limit = limit.unwrap_or(DEFAULT_LIMIT).clamp(1, 8 * 1024 * 1024) as usize;
    let size = member_size(path, member, password)?.unwrap_or(0);
    let bytes = read_bytes(path, member, password, limit)?;
    Ok(shape(member, size, bytes, limit))
}

fn shape(member: &str, size: u64, bytes: Vec<u8>, limit: usize) -> EntryData {
    let shown = bytes.len();
    let truncated = size > shown as u64;

    let text = match std::str::from_utf8(&bytes) {
        Ok(text) if !looks_binary(&bytes) => text.to_string(),
        _ => String::new(),
    };

    let kind = if text.is_empty() {
        "binary".to_string()
    } else {
        "text".to_string()
    };

    let hex = if kind == "binary" {
        hex_preview(&bytes, 4096)
    } else {
        String::new()
    };

    EntryData {
        path: member.to_string(),
        size,
        shown: shown.min(limit),
        truncated,
        kind,
        text,
        hex,
    }
}

/// A file with a NUL in its first block is not text, whatever its encoding.
fn looks_binary(bytes: &[u8]) -> bool {
    bytes.iter().take(4096).any(|byte| *byte == 0)
}

fn hex_preview(bytes: &[u8], max: usize) -> String {
    let mut out = String::new();
    for (index, chunk) in bytes.chunks(16).take(max / 16 + 1).enumerate() {
        out.push_str(&format!("{:08x}  ", index * 16));
        let mut ascii = String::new();
        for byte in chunk {
            out.push_str(&format!("{byte:02x} "));
            ascii.push(if byte.is_ascii_graphic() || *byte == b' ' {
                *byte as char
            } else {
                '.'
            });
        }
        for _ in chunk.len()..16 {
            out.push_str("   ");
        }
        out.push(' ');
        out.push_str(&ascii);
        out.push('\n');
    }
    out
}

fn member_size(path: &Path, member: &str, password: Option<&str>) -> Result<Option<u64>> {
    let entries = crate::listing::list(path, password)?;
    Ok(entries
        .iter()
        .find(|entry| entry.path == member)
        .map(|entry| entry.size))
}

fn read_bytes(
    path: &Path,
    member: &str,
    password: Option<&str>,
    limit: usize,
) -> Result<Vec<u8>> {
    match detect(path) {
        ArchiveFormat::Zip => read_zip(path, member, password, limit),
        ArchiveFormat::SevenZ => read_sevenz(path, member, password, limit),
        ArchiveFormat::Rar => read_rar(path, member, password, limit),
        format if format.is_tar() => read_tar(path, member, format, limit),
        format if format.is_single_stream() => read_stream(path, format, limit),
        _ => Err(Error::Unsupported(path.to_path_buf())),
    }
}

/// Read at most `limit` bytes, without relying on `Read::take` on a trait
/// object.
fn take(reader: &mut dyn Read, limit: usize) -> Result<Vec<u8>> {
    let mut buffer = Vec::new();
    let mut chunk = [0u8; 64 * 1024];

    while buffer.len() < limit {
        let want = (limit - buffer.len()).min(chunk.len());
        let read = reader.read(&mut chunk[..want])?;
        if read == 0 {
            break;
        }
        buffer.extend_from_slice(&chunk[..read]);
    }
    Ok(buffer)
}

fn read_zip(path: &Path, member: &str, password: Option<&str>, limit: usize) -> Result<Vec<u8>> {
    let file = File::open(path)?;
    let mut zip = zip::ZipArchive::new(file)?;
    let password = password.unwrap_or("");

    for index in 0..zip.len() {
        let mut entry = if password.is_empty() {
            zip.by_index(index)?
        } else {
            match zip.by_index_decrypt(index, password.as_bytes()) {
                Ok(entry) => entry,
                Err(zip::result::ZipError::InvalidPassword) => return Err(Error::PasswordRequired),
                Err(error) => return Err(Error::Zip(error)),
            }
        };
        if entry.name()? != member {
            continue;
        }
        return take(&mut entry, limit);
    }
    Err(Error::Message(format!("{member} is not in this archive")))
}

fn read_sevenz(
    path: &Path,
    member: &str,
    password: Option<&str>,
    limit: usize,
) -> Result<Vec<u8>> {
    let password = sevenz_rust2::Password::from(password.unwrap_or(""));
    let mut reader = sevenz_rust2::ArchiveReader::open(path, password)?;
    let mut found: Option<Vec<u8>> = None;
    let mut failure: Option<String> = None;

    reader
        .for_each_entries(|entry, input| {
            if entry.name() != member {
                return Ok(true);
            }
            // The callback speaks sevenz_rust2's error type, so the read error
            // is carried out and turned back into ours below.
            match take(input, limit) {
                Ok(bytes) => found = Some(bytes),
                Err(error) => failure = Some(error.to_string()),
            }
            Ok(false)
        })
        .map_err(Error::SevenZ)?;

    if let Some(message) = failure {
        return Err(Error::Message(message));
    }
    found.ok_or_else(|| Error::Message(format!("{member} is not in this archive")))
}

fn read_rar(path: &Path, member: &str, password: Option<&str>, limit: usize) -> Result<Vec<u8>> {
    let archive = rars::ArchiveReader::read_path(path)?;
    let size = archive
        .members()
        .find(|m| m.meta.name_lossy() == member)
        .map(|m| m.meta.unpacked_size)
        .unwrap_or(0);

    // The RAR reader hands back whole members only; refuse to pull a huge one
    // into memory just to show its first line.
    if size > (limit as u64) * 8 {
        return Ok(Vec::new());
    }

    let bytes = match password {
        Some(password) => archive.read_member(member.as_bytes(), Some(password.as_bytes()))?,
        None => archive.read_member(member.as_bytes(), None)?,
    };
    let mut bytes = bytes.unwrap_or_default();
    bytes.truncate(limit);
    Ok(bytes)
}

fn read_tar(
    path: &Path,
    member: &str,
    format: ArchiveFormat,
    limit: usize,
) -> Result<Vec<u8>> {
    let mut archive = tar::Archive::new(reader_for(path, format)?);

    for entry in archive.entries()? {
        let mut entry = entry?;
        let name = entry
            .path()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_default();
        if name != member {
            continue;
        }
        return take(&mut entry, limit);
    }
    Err(Error::Message(format!("{member} is not in this archive")))
}

fn read_stream(path: &Path, format: ArchiveFormat, limit: usize) -> Result<Vec<u8>> {
    let mut reader = reader_for(path, format)?;
    take(&mut reader, limit)
}
