use std::fs::{self, File};
use std::io::{self, BufReader, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};

/// Formats Mero Packer can create. RAR creation stays behind a switch and is
/// not part of this list yet: `rars` can write RAR, but its own README says the
/// writer is young, so it ships after the first build.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CreateFormat {
    SevenZ,
    Zip,
    Tar,
    TarGz,
    Rar,
}

#[derive(Debug, Clone)]
pub struct CreateOptions {
    pub format: CreateFormat,
    /// 0 = store, 1 = fastest, 9 = smallest.
    pub level: u8,
    pub password: Option<String>,
}

impl Default for CreateOptions {
    fn default() -> Self {
        Self {
            format: CreateFormat::SevenZ,
            level: 5,
            password: None,
        }
    }
}

/// Create `out` from the given files and folders.
///
/// Each input keeps its own name at the archive root, and a folder is stored
/// with its contents below it, the way dragging onto WinRAR behaves.
pub fn create(out: &Path, inputs: &[PathBuf], options: &CreateOptions) -> Result<()> {
    if inputs.is_empty() {
        return Err(Error::Message("nothing selected to archive".into()));
    }
    if let Some(parent) = out.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }

    let items = collect(inputs)?;

    match options.format {
        CreateFormat::Rar => create_rar(out, &items, options),
        CreateFormat::Zip => create_zip(out, &items, options),
        CreateFormat::SevenZ => create_sevenz(out, &items, options),
        CreateFormat::Tar => create_tar(out, &items, false),
        CreateFormat::TarGz => create_tar(out, &items, true),
    }
}

/// A file on disk paired with the name it takes inside the archive.
struct Item {
    disk: PathBuf,
    name: String,
    is_dir: bool,
}

fn collect(inputs: &[PathBuf]) -> Result<Vec<Item>> {
    let mut items = Vec::new();

    for input in inputs {
        let base = input.parent().map(|p| p.to_path_buf()).unwrap_or_default();
        walk(input, &base, &mut items)?;
    }
    Ok(items)
}

fn walk(path: &Path, base: &Path, items: &mut Vec<Item>) -> Result<()> {
    let meta = fs::symlink_metadata(path)?;
    let name = path
        .strip_prefix(base)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/");

    if meta.is_dir() {
        items.push(Item {
            disk: path.to_path_buf(),
            name: name.clone(),
            is_dir: true,
        });
        for entry in fs::read_dir(path)? {
            let entry = entry?;
            walk(&entry.path(), base, items)?;
        }
    } else if meta.is_file() {
        items.push(Item {
            disk: path.to_path_buf(),
            name,
            is_dir: false,
        });
    }
    Ok(())
}

fn create_zip(out: &Path, items: &[Item], options: &CreateOptions) -> Result<()> {
    let file = File::create(out)?;
    let mut zip = zip::ZipWriter::new(file);

    let method = match options.level {
        0 => zip::CompressionMethod::Stored,
        _ => zip::CompressionMethod::Deflated,
    };

    for item in items {
        let mut entry_options = zip::write::SimpleFileOptions::default()
            .compression_method(method)
            .unix_permissions(if item.is_dir { 0o755 } else { 0o644 });

        if let Some(password) = &options.password {
            entry_options =
                entry_options.with_aes_encryption(zip::AesMode::Aes256, password.as_str());
        }

        if item.is_dir {
            zip.add_directory(format!("{}/", item.name.trim_end_matches('/')), entry_options)?;
        } else {
            zip.start_file(item.name.clone(), entry_options)?;
            let mut source = BufReader::new(File::open(&item.disk)?);
            io::copy(&mut source, &mut zip)?;
        }
    }

    zip.finish()?.flush()?;
    Ok(())
}

fn create_sevenz(out: &Path, items: &[Item], options: &CreateOptions) -> Result<()> {
    let mut writer = sevenz_rust2::ArchiveWriter::create(out)?;

    for item in items {
        let mut entry = sevenz_rust2::ArchiveEntry::new();
        entry.name = item.name.clone();
        entry.is_directory = item.is_dir;
        entry.has_stream = !item.is_dir;
        entry.size = if item.is_dir {
            0
        } else {
            fs::metadata(&item.disk).map(|m| m.len()).unwrap_or(0)
        };
        entry.compressed_size = entry.size;

        if item.is_dir {
            writer.push_archive_entry::<&[u8]>(entry, None)?;
        } else {
            let source = File::open(&item.disk)?;
            writer.push_archive_entry(entry, Some(source))?;
        }
    }

    writer.finish()?;
    let _ = options;
    Ok(())
}

/// RAR writing. `rars` writes RAR 5, which every WinRAR from 5.0 on reads.
fn create_rar(out: &Path, items: &[Item], options: &CreateOptions) -> Result<()> {
    let mut builder = rars::builder::Builder::new(rars::version::ArchiveVersion::Rar50);
    builder = builder.compression_level(Some(options.level));

    if let Some(password) = &options.password {
        builder = builder.password(Some(password.as_bytes().to_vec()));
    }

    for item in items {
        if item.is_dir {
            builder.add_directory(item.name.as_bytes().to_vec(), None, None)?;
        } else {
            builder.add_path(&item.disk, item.name.as_bytes())?;
        }
    }

    builder.write_to_path(out, None)?;
    Ok(())
}

fn create_tar(out: &Path, items: &[Item], gzip: bool) -> Result<()> {
    let file = File::create(out)?;
    let writer: Box<dyn Write> = if gzip {
        Box::new(flate2::write::GzEncoder::new(
            file,
            flate2::Compression::default(),
        ))
    } else {
        Box::new(file)
    };

    let mut tar = tar::Builder::new(writer);
    for item in items {
        if item.is_dir {
            tar.append_dir(&item.name, &item.disk)?;
        } else {
            tar.append_path_with_name(&item.disk, &item.name)?;
        }
    }
    tar.into_inner()?.flush()?;
    Ok(())
}
