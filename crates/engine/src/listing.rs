use std::fs::File;
use std::io::{BufReader, Read, Seek, SeekFrom};
use std::path::Path;

use serde::Serialize;

use crate::error::{Error, Result};
use crate::format::{detect, ArchiveFormat};

/// One member of an archive, in the form the list view needs.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    pub path: String,
    pub is_dir: bool,
    pub size: u64,
    pub packed: u64,
    /// Unix seconds, when the format stores a usable time.
    pub modified: Option<i64>,
}

/// What the window shows after an archive is opened.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveInfo {
    pub path: String,
    pub format: ArchiveFormat,
    pub format_name: String,
    pub entries: Vec<Entry>,
    pub file_count: usize,
    pub dir_count: usize,
    pub total_size: u64,
    pub packed_size: u64,
}

pub fn info(path: &Path, password: Option<&str>) -> Result<ArchiveInfo> {
    let entries = list(path, password)?;
    let format = detect(path);
    let file_count = entries.iter().filter(|e| !e.is_dir).count();
    let dir_count = entries.len() - file_count;
    let total_size = entries.iter().filter(|e| !e.is_dir).map(|e| e.size).sum();
    let packed_size = entries.iter().map(|e| e.packed).sum();

    Ok(ArchiveInfo {
        path: path.to_string_lossy().to_string(),
        format,
        format_name: format.as_str().to_string(),
        entries,
        file_count,
        dir_count,
        total_size,
        packed_size,
    })
}

pub fn list(path: &Path, password: Option<&str>) -> Result<Vec<Entry>> {
    match detect(path) {
        ArchiveFormat::Zip => list_zip(path),
        ArchiveFormat::SevenZ => list_sevenz(path, password),
        ArchiveFormat::Rar => list_rar(path),
        f if f.is_tar() => list_tar(path, f),
        f if f.is_single_stream() => list_single_stream(path, f),
        _ => Err(Error::Unsupported(path.to_path_buf())),
    }
}

fn list_zip(path: &Path) -> Result<Vec<Entry>> {
    let file = File::open(path)?;
    let mut zip = zip::ZipArchive::new(file)?;
    let mut entries = Vec::with_capacity(zip.len());

    for index in 0..zip.len() {
        let member = zip.by_index_raw(index)?;
        entries.push(Entry {
            path: member.name()?.to_string(),
            is_dir: member.is_dir(),
            size: member.size(),
            packed: member.compressed_size(),
            modified: None,
        });
    }
    Ok(entries)
}

fn list_sevenz(path: &Path, password: Option<&str>) -> Result<Vec<Entry>> {
    let password = sevenz_rust2::Password::from(password.unwrap_or(""));
    let archive = sevenz_rust2::Archive::open_with_password(path, &password)?;

    Ok(archive
        .files
        .iter()
        .map(|entry| Entry {
            path: entry.name().to_string(),
            is_dir: entry.is_directory(),
            size: entry.size(),
            packed: 0,
            modified: None,
        })
        .collect())
}

fn list_rar(path: &Path) -> Result<Vec<Entry>> {
    let archive = rars::ArchiveReader::read_path(path)?;
    let mut entries = Vec::new();

    for member in archive.members() {
        let meta = &member.meta;
        entries.push(Entry {
            path: meta.name_lossy(),
            is_dir: meta.is_directory,
            size: meta.unpacked_size,
            packed: meta.packed_size,
            modified: None,
        });
    }
    Ok(entries)
}

fn list_tar(path: &Path, format: ArchiveFormat) -> Result<Vec<Entry>> {
    let mut entries = Vec::new();
    let mut archive = tar::Archive::new(reader_for(path, format)?);

    for entry in archive.entries()? {
        let entry = entry?;
        let header = entry.header();
        let is_dir = header.entry_type().is_dir();
        let size = header.size().unwrap_or(0);
        let modified = header.mtime().ok().map(|t| t as i64);
        let entry_path = entry
            .path()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_default();

        entries.push(Entry {
            path: entry_path,
            is_dir,
            size,
            packed: 0,
            modified,
        });
    }
    Ok(entries)
}

fn list_single_stream(path: &Path, format: ArchiveFormat) -> Result<Vec<Entry>> {
    let name = single_stream_name(path, format);
    let size = match format {
        ArchiveFormat::Gzip => gzip_trailer_size(path).unwrap_or(0),
        _ => 0,
    };

    Ok(vec![Entry {
        path: name,
        is_dir: false,
        size,
        packed: std::fs::metadata(path).map(|m| m.len()).unwrap_or(0),
        modified: None,
    }])
}

/// `report.tar.gz` inside a gzip stream is `report.tar`; a bare `notes.txt.gz`
/// is `notes.txt`.
pub(crate) fn single_stream_name(path: &Path, format: ArchiveFormat) -> String {
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "data".to_string());

    let suffix = match format {
        ArchiveFormat::Gzip => ".gz",
        ArchiveFormat::Bzip2 => ".bz2",
        ArchiveFormat::Xz => ".xz",
        ArchiveFormat::Zstd => ".zst",
        _ => "",
    };

    let stem = name
        .strip_suffix(suffix)
        .map(|s| s.to_string())
        .unwrap_or_else(|| format!("{name}.out"));

    if stem.is_empty() {
        "data".to_string()
    } else {
        stem
    }
}

/// The last four bytes of a gzip file are the uncompressed size, modulo 2^32.
fn gzip_trailer_size(path: &Path) -> Option<u64> {
    let mut file = File::open(path).ok()?;
    let length = file.metadata().ok()?.len();
    if length < 4 {
        return None;
    }
    file.seek(SeekFrom::End(-4)).ok()?;
    let mut buf = [0u8; 4];
    file.read_exact(&mut buf).ok()?;
    Some(u32::from_le_bytes(buf) as u64)
}

/// A reader over the (possibly compressed) tar stream.
pub(crate) fn reader_for(path: &Path, format: ArchiveFormat) -> Result<Box<dyn Read>> {
    let file = BufReader::new(File::open(path)?);
    let reader: Box<dyn Read> = match format {
        ArchiveFormat::Tar => Box::new(file),
        ArchiveFormat::TarGz | ArchiveFormat::Gzip => Box::new(flate2::read::GzDecoder::new(file)),
        ArchiveFormat::TarBz2 | ArchiveFormat::Bzip2 => {
            Box::new(bzip2::read::BzDecoder::new(file))
        }
        ArchiveFormat::TarXz | ArchiveFormat::Xz => Box::new(xz2::read::XzDecoder::new(file)),
        ArchiveFormat::TarZst | ArchiveFormat::Zstd => Box::new(
            zstd::stream::read::Decoder::new(file)
                .map_err(|e| Error::Message(format!("zstd: {e}")))?,
        ),
        _ => return Err(Error::Unsupported(path.to_path_buf())),
    };
    Ok(reader)
}
