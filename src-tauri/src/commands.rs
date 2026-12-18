//! The commands the frontend can call. They add no file logic of their own: `brain-core` does the
//! work and makes sure it stays inside the `project_brain` folder of the open project.
//!
//! Commands that change something return the whole project again, so the UI always shows what is on
//! disk.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use brain_core::{Brain, Error, FileRef, FileView, Position, Result, Snapshot};
use serde::Serialize;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_dialog::DialogExt;

use crate::recents;

/// The project folder that is open. The lock also keeps commands from running at the same time.
#[derive(Default)]
pub struct OpenProject(Mutex<Option<PathBuf>>);

#[derive(Serialize)]
pub struct ProjectView {
    name: String,
    path: PathBuf,
    /// `None` if the project has no `project_brain` folder yet.
    snapshot: Option<Snapshot>,
}

#[derive(Serialize)]
pub struct RecentProject {
    name: String,
    path: PathBuf,
}

fn name_of(project: &Path) -> String {
    let name = project.file_name().unwrap_or(project.as_os_str());
    name.to_string_lossy().into_owned()
}

fn view(project: &Path) -> Result<ProjectView> {
    Ok(ProjectView {
        name: name_of(project),
        path: project.to_path_buf(),
        snapshot: Brain::open(project)?.map(|b| b.snapshot()).transpose()?,
    })
}

impl OpenProject {
    /// Runs `action` on the brain of the open project.
    fn with<T>(&self, action: impl FnOnce(&Path, &Brain) -> Result<T>) -> Result<T> {
        let guard = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let project = guard.as_deref().ok_or_else(no_project)?;
        let brain = Brain::open(project)?
            .ok_or_else(|| Error::NotFound(format!("The {} folder", brain_core::BRAIN_DIR)))?;
        action(project, &brain)
    }

    fn change(&self, action: impl FnOnce(&Brain) -> Result<()>) -> Result<ProjectView> {
        self.with(|project, brain| {
            action(brain)?;
            view(project)
        })
    }
}

fn no_project() -> Error {
    Error::Invalid("No project is open".into())
}

fn config_dir(app: &AppHandle) -> Result<PathBuf> {
    app.path()
        .app_config_dir()
        .map_err(|e| Error::Invalid(format!("The app config folder can't be found: {e}")))
}

fn open(app: &AppHandle, state: &OpenProject, project: PathBuf) -> Result<ProjectView> {
    let mut guard = state.0.lock().unwrap_or_else(PoisonError::into_inner);
    let opened = view(&project)?;
    recents::remember(&config_dir(app)?, &project)?;
    *guard = Some(project);
    Ok(opened)
}

// ---- Projects ----

/// Recent projects whose folder still exists.
#[tauri::command(async)]
pub fn recent_projects(app: AppHandle) -> Result<Vec<RecentProject>> {
    let list = recents::load(&config_dir(&app)?);
    let existing = list.into_iter().filter(|path| path.is_dir());
    Ok(existing
        .map(|path| RecentProject {
            name: name_of(&path),
            path,
        })
        .collect())
}

/// Lets the user choose a folder. Returns `None` if they cancel.
#[tauri::command(async)]
pub fn pick_project(app: AppHandle, state: State<OpenProject>) -> Result<Option<ProjectView>> {
    let dialog = app.dialog().file().set_title("Open a project folder");
    let Some(folder) = dialog.blocking_pick_folder() else {
        return Ok(None);
    };
    let folder = folder
        .into_path()
        .map_err(|e| Error::Invalid(e.to_string()))?;
    open(&app, &state, folder).map(Some)
}

/// Opens a project from the recent list. Other paths are refused: a folder can only get on the list
/// through the folder picker.
#[tauri::command(async)]
pub fn open_recent(
    app: AppHandle,
    state: State<OpenProject>,
    path: PathBuf,
) -> Result<ProjectView> {
    if !recents::load(&config_dir(&app)?).contains(&path) {
        return Err(Error::Invalid(
            "This project is not on the recent list".into(),
        ));
    }
    open(&app, &state, path)
}

#[tauri::command(async)]
pub fn reload(state: State<OpenProject>) -> Result<ProjectView> {
    let guard = state.0.lock().unwrap_or_else(PoisonError::into_inner);
    view(guard.as_deref().ok_or_else(no_project)?)
}

// ---- Files ----

#[tauri::command(async)]
pub fn read_file(state: State<OpenProject>, file: FileRef) -> Result<FileView> {
    state.with(|_, brain| brain.read_file(&file))
}

/// The part of an unsaved text that the preview renders.
#[tauri::command(async)]
pub fn preview_body(file: FileRef, text: String) -> String {
    match file {
        FileRef::Brain => text,
        _ => brain_core::body_of(&text).to_string(),
    }
}

#[tauri::command(async)]
pub fn save_file(
    state: State<OpenProject>,
    file: FileRef,
    text: String,
    base: Option<String>,
) -> Result<ProjectView> {
    state.change(|brain| brain.save_file(&file, &text, base.as_deref()))
}

#[tauri::command(async)]
pub fn update_fields(
    state: State<OpenProject>,
    file: FileRef,
    title: String,
    summary: String,
    base: Option<String>,
) -> Result<ProjectView> {
    state.change(|brain| brain.update_fields(&file, &title, &summary, base.as_deref()))
}

#[tauri::command(async)]
pub fn repair_index(state: State<OpenProject>) -> Result<ProjectView> {
    state.change(Brain::repair_index)
}

#[tauri::command(async)]
pub fn repair_docs(state: State<OpenProject>, section: String) -> Result<ProjectView> {
    state.change(|brain| brain.repair_docs(&section))
}

// ---- Sections and docs ----

#[tauri::command(async)]
pub fn create_section(
    state: State<OpenProject>,
    id: String,
    title: String,
    summary: String,
) -> Result<ProjectView> {
    state.change(|brain| brain.create_section(&id, &title, &summary))
}

#[tauri::command(async)]
pub fn rename_section(state: State<OpenProject>, from: String, to: String) -> Result<ProjectView> {
    state.change(|brain| brain.rename_section(&from, &to))
}

#[tauri::command(async)]
pub fn delete_section(state: State<OpenProject>, id: String) -> Result<ProjectView> {
    state.change(|brain| brain.delete_section(&id))
}

#[tauri::command(async)]
pub fn create_doc(
    state: State<OpenProject>,
    section: String,
    doc: String,
    title: String,
    summary: String,
) -> Result<ProjectView> {
    state.change(|brain| brain.create_doc(&section, &doc, &title, &summary))
}

#[tauri::command(async)]
pub fn rename_doc(
    state: State<OpenProject>,
    section: String,
    from: String,
    to: String,
) -> Result<ProjectView> {
    state.change(|brain| brain.rename_doc(&section, &from, &to))
}

#[tauri::command(async)]
pub fn delete_doc(state: State<OpenProject>, section: String, doc: String) -> Result<ProjectView> {
    state.change(|brain| brain.delete_doc(&section, &doc))
}

// ---- Diagram ----

#[tauri::command(async)]
pub fn add_link(
    state: State<OpenProject>,
    from: String,
    to: String,
    label: Option<String>,
) -> Result<ProjectView> {
    state.change(|brain| brain.add_link(&from, &to, label.as_deref()))
}

#[tauri::command(async)]
pub fn relabel_link(
    state: State<OpenProject>,
    from: String,
    index: usize,
    to: Option<String>,
    label: Option<String>,
) -> Result<ProjectView> {
    state.change(|brain| brain.relabel_link(&from, index, to.as_deref(), label.as_deref()))
}

#[tauri::command(async)]
pub fn remove_link(
    state: State<OpenProject>,
    from: String,
    index: usize,
    to: Option<String>,
) -> Result<ProjectView> {
    state.change(|brain| brain.remove_link(&from, index, to.as_deref()))
}

#[tauri::command(async)]
pub fn save_positions(
    state: State<OpenProject>,
    positions: BTreeMap<String, Position>,
) -> Result<ProjectView> {
    state.change(|brain| brain.save_positions(positions))
}
