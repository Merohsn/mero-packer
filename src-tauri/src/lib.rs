use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use tauri::{Manager, State};

use mero_archive as engine;

/// A shell verb passed on the command line when Explorer launches us.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Verb {
    /// extractHere | extractTo | add | addFolder | addFormat | archiveHere
    pub kind: String,
    pub path: String,
    /// Only for addFormat: zip, sevenZ, tar or tarGz.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<String>,
}

struct StartupState(Mutex<Option<Verb>>);

fn parse_verb() -> Option<Verb> {
    let mut args = std::env::args().skip(1);
    let flag = args.next()?;

    // "Add to zip" and its siblings name a format before the path.
    if flag == "--add-format" {
        let format = args.next()?;
        let path = args.next()?;
        return Some(Verb {
            kind: "addFormat".to_string(),
            path,
            format: Some(format),
        });
    }

    let kind = match flag.as_str() {
        "--extract-here" => "extractHere",
        "--extract-to" => "extractTo",
        "--add" => "add",
        "--add-folder" => "addFolder",
        "--archive-here" => "archiveHere",
        other => {
            // A plain path: how Windows launches us from "Open with" and from
            // the archive association. Anything else that looks like a switch
            // is not ours to act on.
            if other.starts_with('-') {
                return None;
            }
            return Some(Verb {
                kind: "open".to_string(),
                path: other.to_string(),
                format: None,
            });
        }
    };
    let path = args.next()?;
    Some(Verb {
        kind: kind.to_string(),
        path,
        format: None,
    })
}

#[tauri::command]
fn get_startup(state: State<'_, StartupState>) -> Option<Verb> {
    state.0.lock().ok().and_then(|verb| verb.clone())
}

#[tauri::command]
async fn open_archive(
    path: String,
    password: Option<String>,
) -> Result<engine::ArchiveInfo, String> {
    tauri::async_runtime::spawn_blocking(move || {
        engine::info(Path::new(&path), password.as_deref())
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| e.to_string())
}

#[tauri::command]
async fn extract_archive(
    path: String,
    dest: String,
    only: Vec<String>,
    password: Option<String>,
) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        let options = engine::ExtractOptions { password, only };
        engine::extract(Path::new(&path), Path::new(&dest), &options)
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| e.to_string())
}

#[tauri::command]
async fn create_archive(
    out: String,
    format: String,
    inputs: Vec<String>,
    level: u8,
    password: Option<String>,
) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        let format = match format.as_str() {
            "zip" => engine::CreateFormat::Zip,
            "tar" => engine::CreateFormat::Tar,
            "tarGz" => engine::CreateFormat::TarGz,
            "rar" => engine::CreateFormat::Rar,
            _ => engine::CreateFormat::SevenZ,
        };
        let options = engine::CreateOptions {
            format,
            level,
            password,
        };
        let inputs: Vec<PathBuf> = inputs.into_iter().map(PathBuf::from).collect();
        engine::create(Path::new(&out), &inputs, &options)
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| e.to_string())
}

#[tauri::command]
fn shell_menu_enabled() -> bool {
    shell_verbs::enabled()
}

#[tauri::command]
fn set_shell_menu(enabled: bool) -> Result<bool, String> {
    std::env::current_exe()
        .map_err(|e| e.to_string())
        .and_then(|exe| shell_verbs::set(&exe, enabled).map_err(|e| e.to_string()))
        .map(|_| enabled)
}

#[tauri::command]
fn menu_registered() -> bool {
    identity::registered()
}

/// Run the registration and hand back exactly what it wrote down, so the
/// Settings page can show the real failure instead of a silent retry.
#[tauri::command]
fn register_menu() -> Result<String, String> {
    identity::repair()
}

#[tauri::command]
fn menu_log_path() -> String {
    identity::log_path().to_string_lossy().to_string()
}

#[tauri::command]
fn reveal(path: String) -> Result<(), String> {
    #[cfg(windows)]
    {
        use std::process::Command;
        Command::new("explorer")
            .arg(format!("/select,{path}"))
            .spawn()
            .map(|_| ())
            .map_err(|e| e.to_string())
    }
    #[cfg(not(windows))]
    {
        let _ = path;
        Err("reveal is only wired for Windows".to_string())
    }
}

/// Where "Extract Here" puts things: a folder beside the archive.
#[tauri::command]
fn sibling_folder(path: String) -> String {
    let path = PathBuf::from(path);
    let stem = path
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "extracted".to_string());
    let parent = path.parent().map(|p| p.to_path_buf()).unwrap_or_default();
    parent.join(stem).to_string_lossy().to_string()
}

/// Read every member and check its checksum: the Test button.
#[tauri::command]
async fn test_archive(path: String, password: Option<String>) -> Result<engine::TestReport, String> {
    tauri::async_runtime::spawn_blocking(move || engine::test(Path::new(&path), password.as_deref()))
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())
}

/// The first part of one member, for the viewer: the View button.
#[tauri::command]
async fn read_entry(
    path: String,
    member: String,
    password: Option<String>,
    max_bytes: Option<u32>,
) -> Result<engine::EntryData, String> {
    tauri::async_runtime::spawn_blocking(move || {
        engine::read_entry(Path::new(&path), &member, password.as_deref(), max_bytes)
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| e.to_string())
}

/// Drop members from the archive by rewriting it: the Delete button.
#[tauri::command]
async fn delete_entries(
    path: String,
    members: Vec<String>,
    password: Option<String>,
) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        engine::remove(Path::new(&path), &members, password.as_deref())
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| e.to_string())
}

/// Rebuild an archive from its recovery records: the Repair button.
#[tauri::command]
async fn repair_archive(
    path: String,
    password: Option<String>,
) -> Result<engine::RepairReport, String> {
    tauri::async_runtime::spawn_blocking(move || {
        engine::repair(Path::new(&path), password.as_deref())
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| e.to_string())
}

/* ---------- window ---------- */

/// Turn the window into the dialog a shell verb needs: no room for a file
/// list, no taskbar button, the dialog's own title. The page hides the rest of
/// its chrome at the same time.
#[tauri::command]
fn prepare_dialog_window(
    window: tauri::WebviewWindow,
    width: f64,
    height: f64,
    title: String,
) -> Result<(), String> {
    window.set_resizable(false).map_err(|e| e.to_string())?;
    window
        .set_size(tauri::LogicalSize::new(width, height))
        .map_err(|e| e.to_string())?;
    window.set_skip_taskbar(true).map_err(|e| e.to_string())?;
    window.set_title(&title).map_err(|e| e.to_string())?;
    window.center().map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn show_window(window: tauri::WebviewWindow) -> Result<(), String> {
    window.show().map_err(|e| e.to_string())
}

/// End the process. A shell-launched dialog is the whole app, so closing it
/// closes the app.
#[tauri::command]
fn quit_app(app: tauri::AppHandle) {
    app.exit(0);
}

/* ---------- settings ---------- */

/// %APPDATA%\Mero Packer\settings.json. The Interface page writes here, and
/// the window reads it back at startup.
fn settings_file() -> PathBuf {
    let base = std::env::var("APPDATA")
        .map(PathBuf::from)
        .or_else(|_| std::env::var("XDG_CONFIG_HOME").map(PathBuf::from))
        .or_else(|_| std::env::var("HOME").map(PathBuf::from))
        .unwrap_or_else(|_| std::env::temp_dir());
    base.join("Mero Packer").join("settings.json")
}

#[tauri::command]
fn settings_path() -> String {
    settings_file().to_string_lossy().to_string()
}

#[tauri::command]
fn load_settings() -> serde_json::Value {
    std::fs::read_to_string(settings_file())
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_else(|| serde_json::json!({}))
}

#[tauri::command]
fn save_settings(settings: serde_json::Value) -> Result<(), String> {
    let path = settings_file();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let text = serde_json::to_string_pretty(&settings).map_err(|e| e.to_string())?;
    std::fs::write(&path, text).map_err(|e| e.to_string())
}

/* ---------- window ---------- */

#[tauri::command]
fn set_always_on_top(window: tauri::WebviewWindow, on_top: bool) -> Result<(), String> {
    window.set_always_on_top(on_top).map_err(|e| e.to_string())
}

#[tauri::command]
fn set_window_title(window: tauri::WebviewWindow, title: String) -> Result<(), String> {
    window.set_title(&title).map_err(|e| e.to_string())
}

/// Where "Add to zip" and friends put the new archive: beside the thing being
/// archived, named after it, and never on top of a file that is already there.
#[tauri::command]
fn archive_target(path: String, format: String) -> Result<String, String> {
    let source = PathBuf::from(&path);
    let extension = match format.as_str() {
        "zip" => "zip",
        "tar" => "tar",
        "tarGz" => "tar.gz",
        "rar" => "rar",
        _ => "7z",
    };

    let meta = std::fs::metadata(&source).map_err(|e| e.to_string())?;
    let parent = source.parent().map(|p| p.to_path_buf()).unwrap_or_default();

    let stem = if meta.is_dir() {
        source
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "archive".to_string())
    } else {
        source
            .file_stem()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "archive".to_string())
    };

    let mut candidate = parent.join(format!("{stem}.{extension}"));
    let mut index = 2;
    while candidate.exists() {
        candidate = parent.join(format!("{stem} ({index}).{extension}"));
        index += 1;
    }
    Ok(candidate.to_string_lossy().to_string())
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub name: String,
    pub version: String,
    pub author: String,
    pub email: String,
    pub handle: String,
    pub site: String,
    pub components: Vec<Component>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Component {
    pub name: String,
    pub licence: String,
    pub usage: String,
}

#[tauri::command]
fn app_info() -> AppInfo {
    AppInfo {
        name: "Mero Packer".into(),
        version: env!("CARGO_PKG_VERSION").into(),
        author: "Amr Hassan".into(),
        email: "amrhassan23@yahoo.com".into(),
        handle: "@AmrHassanESL".into(),
        site: "https://github.com/Merohsn/mero-packer".into(),
        components: vec![
            Component {
                name: "rars".into(),
                licence: "Apache-2.0".into(),
                usage: "RAR reading, extraction and repair".into(),
            },
            Component {
                name: "sevenz-rust2".into(),
                licence: "Apache-2.0".into(),
                usage: "7z reading and writing".into(),
            },
            Component {
                name: "zip".into(),
                licence: "MIT".into(),
                usage: "zip reading and writing".into(),
            },
            Component {
                name: "tar".into(),
                licence: "MIT OR Apache-2.0".into(),
                usage: "tar archives".into(),
            },
            Component {
                name: "Tauri".into(),
                licence: "MIT OR Apache-2.0".into(),
                usage: "application shell".into(),
            },
        ],
    }
}

pub fn run() {
    let verb = parse_verb();

    // Add, Add folder and Extract to open a dialog and nothing else. Extract
    // Here shows no window at all.
    let shell_dialog_launch = verb
        .as_ref()
        .map(|verb| {
            matches!(
                verb.kind.as_str(),
                "add" | "addFolder" | "extractTo" | "extractHere" | "addFormat" | "archiveHere"
            )
        })
        .unwrap_or(false);

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(StartupState(Mutex::new(verb)))
        .setup(move |app| {
            // The installers write the Explorer entries for the user who ran
            // them. This covers any other Windows user on the machine, and puts
            // them back if something removed them, unless the user turned them
            // off in Settings.
            if let Ok(exe) = std::env::current_exe() {
                let _ = shell_verbs::ensure(&exe);
            }

            // The window is created hidden. A plain launch shows it here; a
            // shell launch leaves it hidden until the page has sized it to the
            // dialog it is about to show, so nothing flashes and no empty main
            // window is ever on screen.
            if !shell_dialog_launch {
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.show();
                }
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_startup,
            open_archive,
            extract_archive,
            create_archive,
            test_archive,
            read_entry,
            delete_entries,
            repair_archive,
            shell_menu_enabled,
            set_shell_menu,
            menu_registered,
            register_menu,
            menu_log_path,
            reveal,
            sibling_folder,
            archive_target,
            settings_path,
            load_settings,
            save_settings,
            set_always_on_top,
            set_window_title,
            prepare_dialog_window,
            show_window,
            quit_app,
            app_info
        ])
        .run(tauri::generate_context!())
        .expect("Mero Packer failed to start");
}

#[allow(dead_code)]
fn main_window(app: &tauri::AppHandle) -> Option<tauri::WebviewWindow> {
    app.get_webview_window("main")
}

mod identity;
mod shell_verbs;
