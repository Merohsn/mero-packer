//! Explorer right-click entries for Mero Packer.
//!
//! These are plain registry verbs written per user under HKCU\Software\Classes,
//! so there is no shell extension DLL, no COM server and nothing to sign. On
//! Windows 11 they show up under "Show more options"; the new top-level menu
//! needs an IExplorerCommand inside a signed sparse package, which is a later
//! job.
//!
//! Writes stay in the current user's hive, which needs no elevation. The
//! installers write the same keys (src-tauri/windows/fragments/shell_verbs.wxs
//! for the MSI, src-tauri/windows/hooks.nsh for the setup exe), so the entries
//! are there before the app is first launched. `ensure` covers a second Windows
//! user on the same machine, who never ran the installer.

#[cfg(windows)]
pub use imp::{disable, enable, enabled, ensure, set};

#[cfg(not(windows))]
pub use stub::{disable, enable, enabled, ensure, set};

#[cfg(windows)]
mod imp {
    use std::io;
    use std::path::Path;

    use winreg::enums::*;
    use winreg::RegKey;

    const ADD_ON_FILE: &str = r"Software\Classes\*\shell\MeroPackerAdd";
    const EXTRACT_ON_FILE: &str = r"Software\Classes\*\shell\MeroPackerExtract";
    const ADD_ON_DIR: &str = r"Software\Classes\Directory\shell\MeroPackerAdd";
    const EXTRACT_ON_DIR: &str = r"Software\Classes\Directory\shell\MeroPackerExtract";
    const ADD_ON_BACKGROUND: &str = r"Software\Classes\Directory\Background\shell\MeroPackerAdd";
    const ADD_ON_DRIVE: &str = r"Software\Classes\Drive\shell\MeroPackerAdd";

    /// Set when the user turns the entries off, so a later launch does not put
    /// them back.
    const OFF_MARKER_KEY: &str = r"Software\Mero Packer";
    const OFF_MARKER_NAME: &str = "ShellVerbs";

    /// The extract verbs only make sense on something that is an archive. The
    /// Advanced Query Syntax filter hides them everywhere else, so a right
    /// click on a photo does not offer "Extract Here".
    const ARCHIVE_FILTER: &str = "System.FileExtension:=.7z OR \
        System.FileExtension:=.zip OR System.FileExtension:=.zipx OR \
        System.FileExtension:=.rar OR System.FileExtension:=.tar OR \
        System.FileExtension:=.gz OR System.FileExtension:=.tgz OR \
        System.FileExtension:=.bz2 OR System.FileExtension:=.xz OR \
        System.FileExtension:=.zst";

    fn quote(path: &Path) -> String {
        format!("\"{}\"", path.display())
    }

    fn write_group(
        hkcu: &RegKey,
        base: &str,
        label: &str,
        exe: &Path,
        filter: Option<&str>,
        verbs: &[(&str, &str, String)],
    ) -> io::Result<()> {
        let (key, _) = hkcu.create_subkey(base)?;
        key.set_value("MUIVerb", &label)?;
        key.set_value("Icon", &format!("{},0", quote(exe)))?;
        key.set_value("MultiSelectModel", &"Player")?;
        if let Some(filter) = filter {
            key.set_value("AppliesTo", &filter)?;
        }

        let (shell, _) = key.create_subkey("shell")?;
        for (id, verb_label, command) in verbs {
            let (verb, _) = shell.create_subkey(id)?;
            verb.set_value("MUIVerb", verb_label)?;
            let (run, _) = verb.create_subkey("command")?;
            run.set_value("", command)?;
        }
        Ok(())
    }

    pub fn enable(exe: &Path) -> io::Result<()> {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let exe = quote(exe);

        let extract_verbs = vec![
            (
                "01extracthere",
                "Extract Here",
                format!("{exe} --extract-here \"%1\""),
            ),
            (
                "02extractto",
                "Extract to folder",
                format!("{exe} --extract-to \"%1\""),
            ),
        ];
        let add_verbs = vec![(
            "01add",
            "Add to archive...",
            format!("{exe} --add \"%1\""),
        )];
        let add_folder_verbs = vec![(
            "01addfolder",
            "Add to archive...",
            format!("{exe} --add-folder \"%V\""),
        )];

        write_group(
            &hkcu,
            EXTRACT_ON_FILE,
            "Mero Packer",
            Path::new(&exe.trim_matches('"')),
            Some(ARCHIVE_FILTER),
            &extract_verbs,
        )?;
        write_group(
            &hkcu,
            EXTRACT_ON_DIR,
            "Mero Packer",
            Path::new(&exe.trim_matches('"')),
            None,
            &extract_verbs,
        )?;
        write_group(
            &hkcu,
            ADD_ON_FILE,
            "Mero Packer",
            Path::new(&exe.trim_matches('"')),
            None,
            &add_verbs,
        )?;
        write_group(
            &hkcu,
            ADD_ON_DIR,
            "Mero Packer",
            Path::new(&exe.trim_matches('"')),
            None,
            &add_verbs,
        )?;
        write_group(
            &hkcu,
            ADD_ON_BACKGROUND,
            "Mero Packer",
            Path::new(&exe.trim_matches('"')),
            None,
            &add_folder_verbs,
        )?;
        write_group(
            &hkcu,
            ADD_ON_DRIVE,
            "Mero Packer",
            Path::new(&exe.trim_matches('"')),
            None,
            &add_folder_verbs,
        )?;

        Ok(())
    }

    pub fn disable() -> io::Result<()> {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        for base in [
            ADD_ON_FILE,
            EXTRACT_ON_FILE,
            ADD_ON_DIR,
            EXTRACT_ON_DIR,
            ADD_ON_BACKGROUND,
            ADD_ON_DRIVE,
        ] {
            match hkcu.delete_subkey_all(base) {
                Ok(()) => {}
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(error) => return Err(error),
            }
        }
        Ok(())
    }

    pub fn enabled() -> bool {
        RegKey::predef(HKEY_CURRENT_USER)
            .open_subkey(EXTRACT_ON_FILE)
            .is_ok()
    }

    fn set_off_marker(off: bool) -> io::Result<()> {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        if off {
            let (key, _) = hkcu.create_subkey(OFF_MARKER_KEY)?;
            key.set_value(OFF_MARKER_NAME, &"off")?;
        } else if let Ok(key) = hkcu.open_subkey(OFF_MARKER_KEY) {
            match key.delete_value(OFF_MARKER_NAME) {
                Ok(()) => {}
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(error) => return Err(error),
            }
        }
        Ok(())
    }

    /// Put the entries in place unless they are already there or the user
    /// turned them off. Called once at startup, which is what covers a Windows
    /// user who never ran the installer.
    pub fn ensure(exe: &Path) -> io::Result<()> {
        if enabled() {
            return Ok(());
        }
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        if let Ok(key) = hkcu.open_subkey(OFF_MARKER_KEY) {
            if let Ok(value) = key.get_value::<String, _>(OFF_MARKER_NAME) {
                if value == "off" {
                    return Ok(());
                }
            }
        }
        enable(exe)
    }

    /// What the Settings toggle calls: writes or removes the entries and
    /// records the choice either way.
    pub fn set(exe: &Path, on: bool) -> io::Result<()> {
        if on {
            enable(exe)?;
            set_off_marker(false)
        } else {
            disable()?;
            set_off_marker(true)
        }
    }
}

#[cfg(not(windows))]
mod stub {
    use std::io;
    use std::path::Path;

    pub fn enable(_exe: &Path) -> io::Result<()> {
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "Explorer verbs are a Windows feature",
        ))
    }

    pub fn disable() -> io::Result<()> {
        Ok(())
    }

    pub fn enabled() -> bool {
        false
    }

    pub fn ensure(_exe: &Path) -> io::Result<()> {
        Ok(())
    }

    pub fn set(_exe: &Path, _on: bool) -> io::Result<()> {
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "Explorer verbs are a Windows feature",
        ))
    }
}
