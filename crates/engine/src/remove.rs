use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::error::{Error, Result};
use crate::format::{detect, ArchiveFormat};
use crate::listing::reader_for;

/// Remove members from an archive by writing a fresh copy beside it and
/// swapping it in.
///
/// RAR is the exception: `rars` can write RAR, but its writer is young, so a
/// RAR archive is refused with a plain message instead of being rewritten into
/// something that might not open in WinRAR.
pub fn remove(path: &Path, members: &[String], password: Option<&str>) -> Result<()> {
    if members.is_empty() {
        return Err(Error::Message("nothing selected to delete".to_string()));
    }

    let temp = temp_path(path);
    let result = match detect(path) {
        ArchiveFormat::Zip => remove_zip(path, members, &temp),
        ArchiveFormat::SevenZ => remove_sevenz(path, members, password, &temp),
        ArchiveFormat::Rar => Err(Error::Message(
            "RAR archives cannot be changed yet; extract what you need instead".to_string(),
        )),
        format if format.is_tar() => remove_tar(path, format, members, &temp),
        _ => Err(Error::Message(
            "this archive holds a single file, so there is nothing to delete inside it".to_string(),
        )),
    };

    if let Err(error) = result {
        let _ = fs::remove_file(&temp);
        return Err(error);
    }

    swap_in(&temp, path)
}

/// A sibling file, so the swap is a rename on the same volume.
fn temp_path(path: &Path) -> PathBuf {
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "archive".to_string());
    let parent = path.parent().map(|p| p.to_path_buf()).unwrap_or_default();
    parent.join(format!(".{name}.mero-new"))
}

fn swap_in(temp: &Path, path: &Path) -> Result<()> {
    let backup = path.with_extension("mero-backup");

    fs::copy(path, &backup)?;
    fs::remove_file(path)?;

    match fs::rename(temp, path) {
        Ok(()) => {
            let _ = fs::remove_file(&backup);
            Ok(())
        }
        Err(error) => {
            let _ = fs::rename(&backup, path);
            Err(Error::Io(error))
        }
    }
}

fn remove_zip(path: &Path, members: &[String], out: &Path) -> Result<()> {
    let file = File::open(path)?;
    let mut zip = zip::ZipArchive::new(file)?;
    let target = File::create(out)?;
    let mut writer = zip::ZipWriter::new(target);

    for index in 0..zip.len() {
        let entry = zip.by_index_raw(index)?;
        let name = entry.name()?.to_string();
        if members.iter().any(|member| member == &name) {
            continue;
        }
        // Raw copy keeps the original compression and any encryption as it is.
        writer.raw_copy_file(entry)?;
    }

    writer.finish()?.sync_all()?;
    Ok(())
}

fn remove_sevenz(
    path: &Path,
    members: &[String],
    password: Option<&str>,
    out: &Path,
) -> Result<()> {
    let password = sevenz_rust2::Password::from(password.unwrap_or(""));
    let mut reader = sevenz_rust2::ArchiveReader::open(path, password)?;
    let mut writer = sevenz_rust2::ArchiveWriter::create(out)?;

    reader
        .for_each_entries(|entry, input| {
            let name = entry.name().to_string();
            if members.iter().any(|member| member == &name) {
                return Ok(true);
            }

            let mut copy = sevenz_rust2::ArchiveEntry::new();
            copy.name = name;
            copy.is_directory = entry.is_directory();
            copy.has_stream = !entry.is_directory();
            copy.size = entry.size();
            copy.compressed_size = entry.size();

            if entry.is_directory() {
                writer.push_archive_entry::<&[u8]>(copy, None)?;
            } else {
                writer.push_archive_entry(copy, Some(input))?;
            }
            Ok(true)
        })
        .map_err(Error::SevenZ)?;

    writer.finish()?;
    Ok(())
}

fn remove_tar(
    path: &Path,
    format: ArchiveFormat,
    members: &[String],
    out: &Path,
) -> Result<()> {
    let mut archive = tar::Archive::new(reader_for(path, format)?);
    let target = File::create(out)?;

    let writer: Box<dyn Write> = match format {
        ArchiveFormat::TarGz => Box::new(flate2::write::GzEncoder::new(
            target,
            flate2::Compression::default(),
        )),
        ArchiveFormat::TarBz2 => Box::new(bzip2::write::BzEncoder::new(
            target,
            bzip2::Compression::default(),
        )),
        ArchiveFormat::TarXz => Box::new(xz2::write::XzEncoder::new(target, 6)),
        ArchiveFormat::TarZst => Box::new(
            zstd::stream::write::Encoder::new(target, 3)
                .map_err(|e| Error::Message(format!("zstd: {e}")))?
                .auto_finish(),
        ),
        _ => Box::new(target),
    };

    let mut builder = tar::Builder::new(writer);

    for entry in archive.entries()? {
        let mut entry = entry?;
        let name = entry
            .path()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_default();
        if members.iter().any(|member| member == &name) {
            continue;
        }
        let header = entry.header().clone();
        builder.append(&header, &mut entry)?;
    }

    builder.into_inner()?.flush()?;
    Ok(())
}
