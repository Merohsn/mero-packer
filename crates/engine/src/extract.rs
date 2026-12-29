use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use crate::error::{Error, Result};
use crate::format::{detect, ArchiveFormat};
use crate::listing::{reader_for, single_stream_name};

/// How an extraction should behave.
#[derive(Debug, Clone, Default)]
pub struct ExtractOptions {
    pub password: Option<String>,
    /// Extract only these member paths. Empty means everything in the archive.
    pub only: Vec<String>,
}

impl ExtractOptions {
    /// A selected folder means everything under it, so a member matches on its
    /// own path or on the folder above it.
    fn wants(&self, member: &str) -> bool {
        if self.only.is_empty() {
            return true;
        }
        let member = member.replace('\\', "/");
        self.only.iter().any(|selected| {
            let selected = selected.replace('\\', "/");
            let folder = selected.trim_end_matches('/');
            member == selected || (!folder.is_empty() && member.starts_with(&format!("{folder}/")))
        })
    }
}

pub fn extract(archive: &Path, dest: &Path, options: &ExtractOptions) -> Result<()> {
    fs::create_dir_all(dest)?;

    match detect(archive) {
        ArchiveFormat::Zip => extract_zip(archive, dest, options),
        ArchiveFormat::SevenZ => extract_sevenz(archive, dest, options),
        ArchiveFormat::Rar => extract_rar(archive, dest, options),
        format if format.is_tar() => extract_tar(archive, dest, format, options),
        format if format.is_single_stream() => extract_single_stream(archive, dest, format),
        _ => Err(Error::Unsupported(archive.to_path_buf())),
    }
}

/// Archive members may not escape the destination: no absolute paths, no `..`.
fn safe_join(dest: &Path, member: &str) -> Option<PathBuf> {
    let mut out = dest.to_path_buf();

    for part in member.split(['/', '\\']) {
        if part.is_empty() || part == "." {
            continue;
        }
        if part == ".." || part.contains(':') {
            return None;
        }
        out.push(part);
    }
    Some(out)
}

fn extract_zip(archive: &Path, dest: &Path, options: &ExtractOptions) -> Result<()> {
    let file = File::open(archive)?;
    let mut zip = zip::ZipArchive::new(file)?;
    let password = options.password.as_deref().unwrap_or("");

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

        let name = member.name()?.to_string();
        if !options.wants(&name) {
            continue;
        }
        let Some(target) = safe_join(dest, &name) else {
            continue;
        };

        if member.is_dir() {
            fs::create_dir_all(&target)?;
            continue;
        }
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut out = File::create(&target)?;
        io::copy(&mut member, &mut out)?;
    }
    Ok(())
}

fn extract_sevenz(archive: &Path, dest: &Path, options: &ExtractOptions) -> Result<()> {
    let password = sevenz_rust2::Password::from(options.password.as_deref().unwrap_or(""));
    let mut reader = sevenz_rust2::ArchiveReader::open(archive, password)?;

    reader
        .for_each_entries(|entry, input| {
            let name = entry.name().to_string();
            let Some(target) = safe_join(dest, &name) else {
                return Ok(true);
            };

            if entry.is_directory() {
                let _ = fs::create_dir_all(&target);
                return Ok(true);
            }
            if !options.wants(&name) {
                return Ok(true);
            }
            if let Some(parent) = target.parent() {
                let _ = fs::create_dir_all(parent);
            }
            let mut out = File::create(&target)?;
            io::copy(input, &mut out)?;
            Ok(true)
        })
        .map_err(Error::SevenZ)?;

    Ok(())
}

fn extract_rar(archive: &Path, dest: &Path, options: &ExtractOptions) -> Result<()> {
    let rar = rars::ArchiveReader::read_path(archive)?;

    let mut read = rars::ArchiveReadOptions::new();
    if let Some(password) = &options.password {
        read = rars::ArchiveReadOptions::with_password(password.as_bytes());
    }
    let dir_options = rars::ExtractDirOptions::new()
        .with_read_options(read)
        .with_overwrite(rars::OverwritePolicy::Always);

    rar.extract_to_dir(dest, &dir_options)?;
    Ok(())
}

fn extract_tar(
    archive: &Path,
    dest: &Path,
    format: ArchiveFormat,
    options: &ExtractOptions,
) -> Result<()> {
    let mut tar = tar::Archive::new(reader_for(archive, format)?);

    if options.only.is_empty() {
        tar.unpack(dest)?;
        return Ok(());
    }

    for entry in tar.entries()? {
        let mut entry = entry?;
        let name = entry
            .path()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_default();
        if !options.wants(&name) {
            continue;
        }
        if let Some(target) = safe_join(dest, &name) {
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent)?;
            }
            entry.unpack(&target)?;
        }
    }
    Ok(())
}

fn extract_single_stream(archive: &Path, dest: &Path, format: ArchiveFormat) -> Result<()> {
    let name = single_stream_name(archive, format);
    let target = dest.join(name);

    let mut reader = reader_for(archive, format)?;
    let mut out = File::create(&target)?;
    io::copy(&mut reader, &mut out)?;
    out.flush()?;
    Ok(())
}
