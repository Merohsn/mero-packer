use std::path::Path;

use serde::{Deserialize, Serialize};

/// The archive families Mero Packer can read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ArchiveFormat {
    SevenZ,
    Zip,
    Rar,
    Tar,
    TarGz,
    TarBz2,
    TarXz,
    TarZst,
    Gzip,
    Bzip2,
    Xz,
    Zstd,
    Unknown,
}

impl ArchiveFormat {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::SevenZ => "7z",
            Self::Zip => "zip",
            Self::Rar => "rar",
            Self::Tar => "tar",
            Self::TarGz => "tar.gz",
            Self::TarBz2 => "tar.bz2",
            Self::TarXz => "tar.xz",
            Self::TarZst => "tar.zst",
            Self::Gzip => "gz",
            Self::Bzip2 => "bz2",
            Self::Xz => "xz",
            Self::Zstd => "zst",
            Self::Unknown => "unknown",
        }
    }

    /// Single-stream formats wrap one file and have no index.
    pub fn is_single_stream(self) -> bool {
        matches!(self, Self::Gzip | Self::Bzip2 | Self::Xz | Self::Zstd)
    }

    pub fn is_tar(self) -> bool {
        matches!(self, Self::Tar | Self::TarGz | Self::TarBz2 | Self::TarXz | Self::TarZst)
    }
}

/// Detect by content first, then by extension. Content wins: a .zip that is
/// really a 7z is opened as a 7z.
pub fn detect(path: &Path) -> ArchiveFormat {
    let by_magic = std::fs::read(path)
        .ok()
        .map(|bytes| detect_magic(&bytes))
        .unwrap_or(ArchiveFormat::Unknown);

    if by_magic != ArchiveFormat::Unknown && !by_magic.is_tar() {
        return by_magic;
    }

    let by_name = detect_extension(path);
    if by_name != ArchiveFormat::Unknown {
        return by_name;
    }
    by_magic
}

fn detect_magic(bytes: &[u8]) -> ArchiveFormat {
    let starts = |sig: &[u8]| bytes.len() >= sig.len() && &bytes[..sig.len()] == sig;

    if starts(b"7z\xbc\xaf\x27\x1c") {
        return ArchiveFormat::SevenZ;
    }
    if starts(b"Rar!\x1a\x07") {
        return ArchiveFormat::Rar;
    }
    if starts(b"PK\x03\x04") || starts(b"PK\x05\x06") || starts(b"PK\x07\x08") {
        return ArchiveFormat::Zip;
    }
    if starts(&[0x1f, 0x8b]) {
        return ArchiveFormat::TarGz;
    }
    if starts(b"BZh") {
        return ArchiveFormat::TarBz2;
    }
    if starts(&[0xfd, b'7', b'z', b'X', b'Z', 0x00]) {
        return ArchiveFormat::TarXz;
    }
    if starts(&[0x28, 0xb5, 0x2f, 0xfd]) {
        return ArchiveFormat::TarZst;
    }
    if bytes.len() > 262 && &bytes[257..262] == b"ustar" {
        return ArchiveFormat::Tar;
    }
    ArchiveFormat::Unknown
}

fn detect_extension(path: &Path) -> ArchiveFormat {
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();

    let ends = |suffix: &str| name.ends_with(suffix);

    if ends(".7z") {
        ArchiveFormat::SevenZ
    } else if ends(".zip") || ends(".zipx") || ends(".jar") || ends(".apk") || ends(".docx")
        || ends(".xlsx") || ends(".pptx")
    {
        ArchiveFormat::Zip
    } else if ends(".rar") || ends(".r00") {
        ArchiveFormat::Rar
    } else if ends(".tar.gz") || ends(".tgz") {
        ArchiveFormat::TarGz
    } else if ends(".tar.bz2") || ends(".tbz2") || ends(".tbz") {
        ArchiveFormat::TarBz2
    } else if ends(".tar.xz") || ends(".txz") {
        ArchiveFormat::TarXz
    } else if ends(".tar.zst") || ends(".tzst") {
        ArchiveFormat::TarZst
    } else if ends(".tar") {
        ArchiveFormat::Tar
    } else if ends(".gz") {
        ArchiveFormat::Gzip
    } else if ends(".bz2") {
        ArchiveFormat::Bzip2
    } else if ends(".xz") {
        ArchiveFormat::Xz
    } else if ends(".zst") {
        ArchiveFormat::Zstd
    } else {
        ArchiveFormat::Unknown
    }
}
