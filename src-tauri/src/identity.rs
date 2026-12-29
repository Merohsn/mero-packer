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
//! administrator rights, so this always runs elevated and always writes down
//! what happened: the log is the point, not a side effect.
//!
//! The work itself lives in MeroPacker-register.ps1, shipped next to the exe.
//! The installer runs that file from its install sequence and this module runs
//! it for the Settings button, both with -File. Nothing puts the script body on
//! a command line any more: the installer service re-quoted such a line, and
//! the registration silently never ran.

#[cfg(windows)]
pub use imp::{log_path, registered, repair, script_path};

#[cfg(not(windows))]
pub use stub::{log_path, registered, repair, script_path};

#[cfg(windows)]
mod imp {
    use std::os::windows::process::CommandExt;
    use std::path::PathBuf;
    use std::process::Command;

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    pub fn install_directory() -> PathBuf {
        std::env::current_exe()
            .ok()
            .and_then(|exe| exe.parent().map(|parent| parent.to_path_buf()))
            .unwrap_or_default()
    }

    /// The registration script that ships next to the exe.
    pub fn script_path() -> PathBuf {
        install_directory().join("MeroPacker-register.ps1")
    }

    /// Where the registration run writes what it did. ProgramData because the
    /// elevated half can write there and the app can read it back afterwards.
    pub fn log_path() -> PathBuf {
        let base = std::env::var("ProgramData").unwrap_or_else(|_| r"C:\ProgramData".to_string());
        PathBuf::from(base).join("Mero Packer").join("identity.log")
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

    /// Run the shipped script elevated, once, and return what it wrote down:
    /// "OK", or the real error text.
    pub fn repair() -> Result<String, String> {
        let directory = install_directory();
        let log = log_path();
        let script = script_path();

        if !script.is_file() {
            return Ok(format!(
                "FAILED\nthe registration script is missing:\n{}\n\nReinstall Mero Packer, then press Register now again.",
                script.display()
            ));
        }

        // A log left over from an earlier run would be read back as if it were
        // this run's answer.
        let _ = std::fs::remove_file(&log);

        let launch = format!(
            "try {{ Start-Process -FilePath 'powershell.exe' -Verb RunAs -Wait -WindowStyle Hidden \
             -ArgumentList '-NoLogo -NoProfile -NonInteractive -ExecutionPolicy Bypass -File \"{script}\" -InstallDir \"{dir}\"' }} \
             catch {{ 'declined: ' + $_.Exception.Message | Set-Content -LiteralPath '{log}' -Encoding UTF8 }}",
            script = script.display(),
            dir = directory.display(),
            log = log.display(),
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
                &launch,
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .status()
            .map_err(|error| error.to_string())?;

        let text = std::fs::read_to_string(&log)
            .unwrap_or_else(|_| format!("no log written (launcher exit {status})"));
        Ok(text)
    }
}

#[cfg(not(windows))]
mod stub {
    use std::path::PathBuf;

    pub fn log_path() -> PathBuf {
        PathBuf::from("identity.log")
    }

    pub fn script_path() -> PathBuf {
        PathBuf::from("MeroPacker-register.ps1")
    }

    pub fn registered() -> bool {
        false
    }

    pub fn repair() -> Result<String, String> {
        Err("the Windows 11 menu is a Windows feature".to_string())
    }
}
