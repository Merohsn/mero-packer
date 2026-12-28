use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use tauri::{Manager, State};

use mero_archive as engine;

/// A shell verb passed on the command line when Explorer launches us.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Verb {
    /// extractHere | extractTo | add | addFolder
    pub kind: String,
    pub path: String,
}

struct StartupState(Mutex<Option<Verb>>);

fn parse_verb() -> Option<Verb> {
    let mut args = std::env::args().skip(1);
    let flag = args.next()?;
    let kind = match flag.as_str() {
        "--extract-here" => "extractHere",
        "--extract-to" => "extractTo",
        "--add" => "add",
        "--add-folder" => "addFolder",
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
            });
        }
    };
    let path = args.next()?;
    Some(Verb {
        kind: kind.to_string(),
        path,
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

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(StartupState(Mutex::new(verb)))
        .setup(|_app| {
            // The installers write the Explorer entries for the user who ran
            // them. This covers any other Windows user on the machine, and puts
            // them back if something removed them, unless the user turned them
            // off in Settings.
            if let Ok(exe) = std::env::current_exe() {
                let _ = shell_verbs::ensure(&exe);
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_startup,
            open_archive,
            extract_archive,
            create_archive,
            shell_menu_enabled,
            set_shell_menu,
            menu_registered,
            register_menu,
            menu_log_path,
            reveal,
            sibling_folder,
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
