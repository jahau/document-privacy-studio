// Hide the console window on Windows release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! Desktop shell around `document-privacy-core`.
//!
//! The webview only presents reports. It can call three commands and listen to
//! events; file dialogs are shown from Rust, so the webview never chooses a path
//! to read or write. Documents are opened read-only by the core; reports are
//! written only to a path the user picked in a save dialog, never over the
//! inspected document.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use document_privacy_core::{Limits, Report, inspect_path, render};
use tauri::{AppHandle, DragDropEvent, Emitter, Manager, State, WindowEvent};
use tauri_plugin_dialog::DialogExt;

/// The last inspection: the report and the path it came from (the path stays on
/// the Rust side and is never sent to the webview).
#[derive(Default)]
struct AppState {
    current: Mutex<Option<(PathBuf, Report)>>,
}

const DOCUMENT_EXTENSIONS: &[&str] = &[
    "docx", "docm", "dotx", "dotm", "xlsx", "xlsm", "xltx", "xltm", "xlam", "pptx", "pptm", "potx",
    "potm", "ppsx", "ppsm", "odt", "ott",
];

fn inspect(path: &Path) -> Report {
    inspect_path(path, &Limits::default())
}

fn store(state: &AppState, path: PathBuf, report: &Report) {
    if let Ok(mut current) = state.current.lock() {
        *current = Some((path, report.clone()));
    }
}

#[tauri::command]
async fn open_document(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<Option<Report>, String> {
    let picked = app
        .dialog()
        .file()
        .set_title("Open a document to inspect")
        .add_filter("Office and OpenDocument files", DOCUMENT_EXTENSIONS)
        .add_filter("All files", &["*"])
        .blocking_pick_file();
    let Some(picked) = picked else {
        return Ok(None);
    };
    let path = picked
        .into_path()
        .map_err(|e| format!("The chosen file cannot be opened: {e}"))?;
    let inspected = path.clone();
    let report = tauri::async_runtime::spawn_blocking(move || inspect(&inspected))
        .await
        .map_err(|e| format!("The inspection stopped unexpectedly: {e}"))?;
    store(&state, path, &report);
    Ok(Some(report))
}

#[tauri::command]
fn current_report(state: State<'_, AppState>) -> Option<Report> {
    state
        .current
        .lock()
        .ok()
        .and_then(|c| c.as_ref().map(|(_, r)| r.clone()))
}

fn same_file(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => false,
    }
}

#[tauri::command]
async fn save_report(
    app: AppHandle,
    state: State<'_, AppState>,
    format: String,
) -> Result<Option<String>, String> {
    let (doc_path, report) = state
        .current
        .lock()
        .map_err(|_| "The app state is unavailable.".to_owned())?
        .clone()
        .ok_or("Inspect a document first.")?;
    let (ext, label, text) = match format.as_str() {
        "json" => ("json", "JSON report", render::to_json(&report)),
        "html" => ("html", "HTML report", render::to_html(&report)),
        "markdown" => ("md", "Markdown report", render::to_markdown(&report)),
        _ => return Err("Unknown report format.".into()),
    };
    let stem = doc_path
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "document".into());
    let mut dialog = app
        .dialog()
        .file()
        .set_title("Save inspection report")
        .set_file_name(format!("{stem}.privacy-report.{ext}"))
        .add_filter(label, &[ext]);
    if let Some(dir) = doc_path.parent() {
        dialog = dialog.set_directory(dir);
    }
    let Some(target) = dialog.blocking_save_file() else {
        return Ok(None);
    };
    let target = target
        .into_path()
        .map_err(|e| format!("The chosen location cannot be used: {e}"))?;
    if same_file(&target, &doc_path) {
        return Err(
            "The report was not saved: that would overwrite the inspected document.".into(),
        );
    }
    let has_document_extension = target
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| DOCUMENT_EXTENSIONS.contains(&e.to_ascii_lowercase().as_str()));
    if has_document_extension {
        return Err(
            "The report was not saved: choose a file name ending in .json, .html or .md.".into(),
        );
    }
    std::fs::write(&target, text).map_err(|e| format!("The report could not be saved: {e}"))?;
    Ok(Some(
        target
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default(),
    ))
}

/// Inspects a dropped file on a worker thread and reports through events.
fn inspect_dropped(app: &AppHandle, paths: &[PathBuf]) {
    let [path] = paths else {
        let _ = app.emit("inspection-failed", "Drop one file at a time.");
        return;
    };
    if !path.is_file() {
        let _ = app.emit(
            "inspection-failed",
            "Only files can be inspected, not folders.",
        );
        return;
    }
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let _ = app.emit("inspection-started", name);
    let app = app.clone();
    let path = path.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let report = inspect(&path);
        store(&app.state::<AppState>(), path, &report);
        let _ = app.emit("inspection-finished", report);
    });
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(AppState::default())
        .setup(|app| {
            // A document given on the command line ("Open with") is inspected at start.
            if let Some(arg) = std::env::args_os().nth(1) {
                let path = PathBuf::from(arg);
                if path.is_file() {
                    let report = inspect(&path);
                    store(&app.state::<AppState>(), path, &report);
                }
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::DragDrop(drag) = event {
                let app = window.app_handle();
                match drag {
                    DragDropEvent::Enter { .. } => {
                        let _ = app.emit("drag-state", true);
                    }
                    DragDropEvent::Leave => {
                        let _ = app.emit("drag-state", false);
                    }
                    DragDropEvent::Drop { paths, .. } => {
                        let _ = app.emit("drag-state", false);
                        inspect_dropped(app, paths);
                    }
                    _ => {}
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            open_document,
            current_report,
            save_report
        ])
        .run(tauri::generate_context!())
        .expect("error while running Document Privacy Studio");
}
