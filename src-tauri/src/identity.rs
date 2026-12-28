//! Package identity for the Windows 11 context menu.
//!
//! The menu commands live in mero-packer-shell.dll, and Explorer only loads
//! them for an app that has package identity. That identity comes from the
//! small "sparse" package shipped next to the exe (MeroPacker.msix): it carries
//! no files of its own, it points back at this folder.
//!
//! Registering it needs the package certificate trusted in a Local Computer
//! store - the package installer ignores user certificate stores entirely, so a
//! per-user import fails with CERT_E_CHAINING (0x800B010A). That needs
//! administrator rights, which is why the installers do it and the app only
//! reports the state and offers a repair that asks for elevation.

#[cfg(windows)]
pub use imp::{registered, repair};

#[cfg(not(windows))]
pub use stub::{registered, repair};

#[cfg(windows)]
mod imp {
    use std::io;
    use std::os::windows::process::CommandExt;
    use std::path::PathBuf;
    use std::process::Command;

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    fn install_directory() -> PathBuf {
        std::env::current_exe()
            .ok()
            .and_then(|exe| exe.parent().map(|parent| parent.to_path_buf()))
            .unwrap_or_default()
    }

    /// Whether this user has the identity package registered.
    pub fn registered() -> bool {
        let output = Command::new("powershell.exe")
            .args([
                "-NoLogo",
                "-NoProfile",
                "-NonInteractive",
                "-WindowStyle",
                "Hidden",
                "-ExecutionPolicy",
                "Bypass",
                "-Command",
                "(Get-AppxPackage MeroPacker).Name",
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .output();

        match output {
            Ok(result) => String::from_utf8_lossy(&result.stdout).contains("MeroPacker"),
            Err(_) => false,
        }
    }

    /// Trust the certificate and register the package, asking for elevation
    /// once. Used by the Settings repair button and by anyone who installed
    /// without letting the installer do it.
    pub fn repair() -> io::Result<()> {
        let directory = install_directory();
        let script = format!(
            "$ErrorActionPreference='Stop'; \
             Import-Certificate -FilePath '{dir}MeroPacker-Certificate.cer' -CertStoreLocation Cert:\\LocalMachine\\TrustedPeople | Out-Null; \
             Add-AppxPackage -Path '{dir}MeroPacker.msix' -ExternalLocation '{dir}'",
            dir = directory.display(),
        );
        // runas raises the UAC prompt; the shell decides the rest.
        let status = Command::new("powershell.exe")
            .args([
                "-NoProfile",
                "-ExecutionPolicy",
                "Bypass",
                "-Command",
                &format!(
                    "Start-Process powershell.exe -Verb RunAs -WindowStyle Hidden -ArgumentList '-NoProfile','-ExecutionPolicy','Bypass','-Command','{}'",
                    script.replace('\'', "''")
                ),
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .status()?;
        if status.success() {
            Ok(())
        } else {
            Err(io::Error::new(io::ErrorKind::Other, "the repair was declined"))
        }
    }
}

#[cfg(not(windows))]
mod stub {
    use std::io;

    pub fn registered() -> bool {
        false
    }

    pub fn repair() -> io::Result<()> {
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "the Windows 11 menu is a Windows feature",
        ))
    }
}
