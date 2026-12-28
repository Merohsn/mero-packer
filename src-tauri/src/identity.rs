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

#[cfg(windows)]
pub use imp::{log_path, registered, repair};

#[cfg(not(windows))]
pub use stub::{log_path, registered, repair};

#[cfg(windows)]
mod imp {
    use std::io;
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

    /// Trust the certificate and register the package, asking for elevation
    /// once, and return what the run wrote down: "OK", or the real error text.
    pub fn repair() -> Result<String, String> {
        let directory = install_directory();
        let log = log_path();
        let script_path = std::env::temp_dir().join("mero-packer-register.ps1");

        let script = format!(
            r#"$ErrorActionPreference = 'Stop'
$log = '{log}'
$dir = '{dir}'
$cert = Join-Path $dir 'MeroPacker-Certificate.cer'
$msix = Join-Path $dir 'MeroPacker.msix'
$lines = New-Object System.Collections.Generic.List[string]
function Write-Log {{ $lines | Set-Content -Path $log -Encoding UTF8 }}
try {{
  New-Item -ItemType Directory -Force (Split-Path $log) | Out-Null
  "Mero Packer identity registration" | ForEach-Object {{ $lines.Add($_) }}
  "folder: $dir" | ForEach-Object {{ $lines.Add($_) }}
  "certificate present: $(Test-Path $cert)" | ForEach-Object {{ $lines.Add($_) }}
  "package present: $(Test-Path $msix)" | ForEach-Object {{ $lines.Add($_) }}
  "windows: $([System.Environment]::OSVersion.Version)" | ForEach-Object {{ $lines.Add($_) }}
  "elevated: $(([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator))" | ForEach-Object {{ $lines.Add($_) }}

  Import-Certificate -FilePath $cert -CertStoreLocation Cert:\LocalMachine\TrustedPeople | Out-Null
  "certificate: imported to LocalMachine\TrustedPeople" | ForEach-Object {{ $lines.Add($_) }}
  $thumb = (Get-PfxCertificate -FilePath $cert).Thumbprint
  $found = Get-ChildItem Cert:\LocalMachine\TrustedPeople | Where-Object {{ $_.Thumbprint -eq $thumb }}
  "certificate: found in store afterwards: $([bool]$found)" | ForEach-Object {{ $lines.Add($_) }}

  Add-AppxPackage -Path $msix -ExternalLocation $dir
  $pkg = Get-AppxPackage MeroPacker
  "package: $($pkg.PackageFullName)" | ForEach-Object {{ $lines.Add($_) }}
  "OK" | ForEach-Object {{ $lines.Add($_) }}
}} catch {{
  "FAILED" | ForEach-Object {{ $lines.Add($_) }}
  "error: $($_.Exception.Message)" | ForEach-Object {{ $lines.Add($_) }}
  "type: $($_.Exception.GetType().FullName)" | ForEach-Object {{ $lines.Add($_) }}
  "hresult: 0x{{0:X8}}" -f $_.Exception.HResult | ForEach-Object {{ $lines.Add($_) }}
  if ($_.ScriptStackTrace) {{ "at: $($_.ScriptStackTrace)" | ForEach-Object {{ $lines.Add($_) }} }}
}}
Write-Log
"#,
            log = log.display(),
            dir = directory.display(),
        );

        std::fs::write(&script_path, script).map_err(|error| error.to_string())?;

        let status = Command::new("powershell.exe")
            .args([
                "-NoLogo",
                "-NoProfile",
                "-NonInteractive",
                "-ExecutionPolicy",
                "Bypass",
                "-Command",
                &format!(
                    "try {{ Start-Process powershell.exe -Verb RunAs -Wait -WindowStyle Hidden \
                     -ArgumentList '-NoProfile','-ExecutionPolicy','Bypass','-File','{}' }} \
                     catch {{ 'declined: ' + $_.Exception.Message | Set-Content -Path '{}' -Encoding UTF8 }}",
                    script_path.display(),
                    log.display()
                ),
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

    pub fn registered() -> bool {
        false
    }

    pub fn repair() -> Result<String, String> {
        Err("the Windows 11 menu is a Windows feature".to_string())
    }
}
