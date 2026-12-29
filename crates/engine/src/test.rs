use std::fs::File;
use std::io::{self};
use std::path::Path;

use serde::Serialize;

use crate::error::{Error, Result};
use crate::format::{detect, ArchiveFormat};
use crate::listing::reader_for;

/// What a test run found. A damaged archive is a result, not a failure of the
/// call: the window shows the message either way.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TestReport {
    pub ok: bool,
    pub entries_checked: usize,
    pub message: String,
}

pub fn test(path: &Path, password: Option<&str>) -> Result<TestReport> {
    let mut checked = 0usize;

    match run(path, password, &mut checked) {
        Ok(()) => Ok(TestReport {
            ok: true,
            entries_checked: checked,
            message: "Every file read back and matched its checksum.".to_string(),
        }),
        Err(error) => Ok(TestReport {
            ok: false,
            entries_checked: checked,
            message: error.to_string(),
        }),
    }
}

fn run(path: &Path, password: Option<&str>, checked: &mut usize) -> Result<()> {
    match detect(path) {
        ArchiveFormat::Zip => test_zip(path, password, checked),
        ArchiveFormat::SevenZ => test_sevenz(path, password, checked),
        ArchiveFormat::Rar => test_rar(path, password, checked),
        format if format.is_tar() => test_tar(path, format, checked),
        format if format.is_single_stream() => test_stream(path, format),
        _ => Err(Error::Unsupported(path.to_path_buf())),
    }
}

fn test_zip(path: &Path, password: Option<&str>, checked: &mut usize) -> Result<()> {
    let file = File::open(path)?;
    let mut zip = zip::ZipArchive::new(file)?;
    let password = password.unwrap_or("");

    for index in 0..zip.len() {
        let mut member = if password.is_empty() {
            zip.by_index(index)?
        } else {
            match zip.by_index_decrypt(index, password.as_bytes()) {
                Ok(member) => member,
                Err(zip::result::ZipError::InvalidPassword) => return Err(Error::PasswordRequired),
                Err(error) => return Err(Error::Zip(error)),
            }
        };
        if member.is_dir() {
            continue;
        }
        // The reader checks the stored CRC as it reaches the end.
        io::copy(&mut member, &mut io::sink())?;
        *checked += 1;
    }
    Ok(())
}

fn test_sevenz(path: &Path, password: Option<&str>, checked: &mut usize) -> Result<()> {
    let password = sevenz_rust2::Password::from(password.unwrap_or(""));
    let mut reader = sevenz_rust2::ArchiveReader::open(path, password)?;

    reader
        .for_each_entries(|entry, input| {
            if entry.is_directory() {
                return Ok(true);
            }
            io::copy(input, &mut io::sink())?;
            *checked += 1;
            Ok(true)
        })
        .map_err(Error::SevenZ)?;

    Ok(())
}

fn test_rar(path: &Path, password: Option<&str>, checked: &mut usize) -> Result<()> {
    let archive = rars::ArchiveReader::read_path(path)?;
    *checked = archive.members().count();

    match password {
        Some(password) => archive.test(Some(password.as_bytes()))?,
        None => archive.test(None)?,
    }
    Ok(())
}

fn test_tar(path: &Path, format: ArchiveFormat, checked: &mut usize) -> Result<()> {
    let mut archive = tar::Archive::new(reader_for(path, format)?);

    for entry in archive.entries()? {
        let mut entry = entry?;
        if entry.header().entry_type().is_dir() {
            continue;
        }
        io::copy(&mut entry, &mut io::sink())?;
        *checked += 1;
    }
    Ok(())
}

fn test_stream(path: &Path, format: ArchiveFormat) -> Result<()> {
    let mut reader = reader_for(path, format)?;
    io::copy(&mut reader, &mut io::sink())?;
    Ok(())
}
