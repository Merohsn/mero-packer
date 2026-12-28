use std::path::PathBuf;

/// Everything that can go wrong inside the engine.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("file error: {0}")]
    Io(#[from] std::io::Error),

    #[error("7z error: {0}")]
    SevenZ(#[from] sevenz_rust2::Error),

    #[error("zip error: {0}")]
    Zip(#[from] zip::result::ZipError),

    #[error("rar error: {0}")]
    Rar(#[from] rars::Error),

    #[error("{} is not an archive Mero Packer can open", .0.display())]
    Unsupported(PathBuf),

    #[error("this archive needs a password")]
    PasswordRequired,

    #[error("{0}")]
    Message(String),
}

pub type Result<T> = std::result::Result<T, Error>;
