//! Package identity for the Windows 11 context menu.
//!
//! The menu commands live in mero-packer-shell.dll, and Explorer only loads
//! them for an app that has package identity. That identity comes from the
//! small "sparse" package shipped next to the exe (MeroPacker.msix): it carries
//! no files of its own, it points back at this folder.
//!
//! Registering it is a per-user action, so the app does it itself the first
//! time it runs after an install or an update, instead of asking for elevation
//! or a manual step. The certificate that signs the package has to be trusted
//! first, which is why it is imported into the current user's TrustedPeople
//! store in the same step.

#[cfg(windows)]
pub use imp::ensure;

#[cfg(not(windows))]
pub use stub::ensure;

#[cfg(windows)]
mod imp {
    use std::io;
    use std::os::windows::process::CommandExt;
    use std::path::Path;
    use std::process::Command;

    use winreg::enums::HKEY_CURRENT_USER;
    use winreg::RegKey;

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    const MARKER_KEY: &str = r"Software\Mero Packer";
    const MARKER_NAME: &str = "Identity";

    fn already_done(version: &str) -> bool {
        RegKey::predef(HKEY_CURRENT_USER)
            .open_subkey(MARKER_KEY)
            .and_then(|key| key.get_value::<String, _>(MARKER_NAME))
            .map(|value| value == version)
            .unwrap_or(false)
    }

    fn record(version: &str) -> io::Result<()> {
        let (key, _) = RegKey::predef(HKEY_CURRENT_USER).create_subkey(MARKER_KEY)?;
        key.set_value(MARKER_NAME, &version.to_string())
    }

    /// Register the identity package once per version. Errors are returned so
    /// the caller can leave the marker unset and try again next launch.
    pub fn ensure(directory: &Path) -> io::Result<()> {
        let version = env!("CARGO_PKG_VERSION");
        let package = directory.join("MeroPacker.msix");
        let certificate = directory.join("MeroPacker-Certificate.cer");
        if !package.exists() || !certificate.exists() {
            return Ok(());
        }
        if already_done(version) {
            return Ok(());
        }

        let script = format!(
            "$ErrorActionPreference='Stop'; \
             Import-Certificate -FilePath '{cert}' -CertStoreLocation Cert:\\CurrentUser\\TrustedPeople | Out-Null; \
             Add-AppxPackage -Path '{package}' -ExternalLocation '{dir}'",
            cert = certificate.display(),
            package = package.display(),
            dir = directory.display(),
        );

        let status = Command::new("powershell.exe")
            .args([
                "-NoLogo",
                "-NoProfile",
                "-NonInteractive",
                "-WindowStyle",
                "Hidden",
                "-ExecutionPolicy",
                "Bypass",
                "-Command",
                &script,
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .status()?;

        if status.success() {
            record(version)?;
        }
        Ok(())
    }
}

#[cfg(not(windows))]
mod stub {
    use std::io;
    use std::path::Path;

    pub fn ensure(_directory: &Path) -> io::Result<()> {
        Ok(())
    }
}
