//! The commands the frontend can call. They add no file logic of their own: `brain-core` does the
//! work and makes sure it stays inside the `project_brain` folder of the open project.
//!
//! Commands that change something return the whole project again, so the UI always shows what is on
//! disk.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use brain_core::{Brain, Error, Fields, FileRef, FileView, Position, Result, SetupFile, Snapshot};
use serde::Serialize;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_dialog::DialogExt;

use crate::projects;

/// The project that is open. The lock also keeps commands from running at the same time.
#[derive(Default)]
pub struct OpenProject(Mutex<Option<Opened>>);

struct Opened {
    path: PathBuf,
    /// Whether the user has just chosen the folder in the folder picker. Only then may the app write
    /// the setup prompt into it.
    picked: bool,
}

#[derive(Serialize)]
pub struct ProjectView {
    name: String,
    path: PathBuf,
    /// `None` if the project has no `project_brain` folder yet.
    snapshot: Option<Snapshot>,
    /// Whether the setup prompt is in the project. `None` if the project has a brain.
    setup: Option<SetupFile>,
}

#[derive(Serialize)]
pub struct SavedProject {
    name: String,
    path: PathBuf,
    /// Whether the folder no longer exists.
    missing: bool,
}

fn name_of(project: &Path) -> String {
    let name = project.file_name().unwrap_or(project.as_os_str());
    name.to_string_lossy().into_owned()
}

fn view(project: &Path) -> Result<ProjectView> {
    let snapshot = Brain::open(project)?.map(|b| b.snapshot()).transpose()?;
    let setup = match snapshot {
        Some(_) => None,
        None => Some(brain_core::setup_file(project)?),
    };
    Ok(ProjectView {
        name: name_of(project),
        path: project.to_path_buf(),
        snapshot,
        setup,
    })
}

impl OpenProject {
    /// Runs `action` on the brain of the open project.
    fn with<T>(&self, action: impl FnOnce(&Path, &Brain) -> Result<T>) -> Result<T> {
        let guard = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let project = &guard.as_ref().ok_or_else(no_project)?.path;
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

fn open(app: &AppHandle, state: &OpenProject, project: Opened) -> Result<ProjectView> {
    let mut guard = state.0.lock().unwrap_or_else(PoisonError::into_inner);
    let opened = view(&project.path)?;
    projects::remember(&config_dir(app)?, &project.path)?;
    *guard = Some(project);
    Ok(opened)
}

/// Refuses a path that isn't on the list. A folder only gets there through the folder picker, so the
/// frontend can't make the app open any other.
fn check_saved(app: &AppHandle, path: &Path) -> Result<()> {
    let list = projects::load(&config_dir(app)?);
    if !list.iter().any(|saved| saved == path) {
        return Err(Error::Invalid("This project is not on the list".into()));
    }
    Ok(())
}

// ---- Projects ----

#[tauri::command(async)]
pub fn saved_projects(app: AppHandle) -> Result<Vec<SavedProject>> {
    let list = projects::load(&config_dir(&app)?);
    Ok(list
        .into_iter()
        .map(|path| SavedProject {
            name: name_of(&path),
            missing: !path.is_dir(),
            path,
        })
        .collect())
}

/// How many sections a saved project has, or `None` if it has no brain yet. A command of its own,
/// because the system may first ask the user for access to the folder.
#[tauri::command(async)]
pub fn count_sections(app: AppHandle, path: PathBuf) -> Result<Option<usize>> {
    check_saved(&app, &path)?;
    Brain::open(&path)?.map(|b| b.section_count()).transpose()
}

/// Takes a project off the list. Its files stay as they are.
#[tauri::command(async)]
pub fn remove_project(app: AppHandle, path: PathBuf) -> Result<()> {
    projects::remove(&config_dir(&app)?, &path)
}

/// Lets the user choose a folder, saves it on the list and opens it. If it has no brain and no setup
/// prompt, the prompt is copied into it. Returns `None` if the user cancels.
#[tauri::command(async)]
pub fn new_project(app: AppHandle, state: State<OpenProject>) -> Result<Option<ProjectView>> {
    let dialog = app.dialog().file().set_title("Choose a project folder");
    let Some(folder) = dialog.blocking_pick_folder() else {
        return Ok(None);
    };
    let path = folder
        .into_path()
        .map_err(|e| Error::Invalid(e.to_string()))?;
    if view(&path)?.setup == Some(SetupFile::Missing) {
        brain_core::write_setup_file(&path, false)?;
    }
    open(&app, &state, Opened { path, picked: true }).map(Some)
}

/// Opens a project from the list.
#[tauri::command(async)]
pub fn open_project(
    app: AppHandle,
    state: State<OpenProject>,
    path: PathBuf,
) -> Result<ProjectView> {
    check_saved(&app, &path)?;
    let picked = false;
    open(&app, &state, Opened { path, picked })
}

/// Replaces another file that has the name of the setup prompt, after the user agreed. Takes no path:
/// it works only on the folder that was just chosen in the folder picker.
#[tauri::command(async)]
pub fn replace_setup_file(state: State<OpenProject>) -> Result<ProjectView> {
    let guard = state.0.lock().unwrap_or_else(PoisonError::into_inner);
    let project = guard.as_ref().ok_or_else(no_project)?;
    if !project.picked {
        return Err(Error::Invalid(
            "Choose the folder again with New project first".into(),
        ));
    }
    brain_core::write_setup_file(&project.path, true)?;
    view(&project.path)
}

#[tauri::command(async)]
pub fn reload(state: State<OpenProject>) -> Result<ProjectView> {
    let guard = state.0.lock().unwrap_or_else(PoisonError::into_inner);
    view(&guard.as_ref().ok_or_else(no_project)?.path)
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
    fields: Fields,
    base: Option<String>,
) -> Result<ProjectView> {
    state.change(|brain| brain.update_fields(&file, &fields, base.as_deref()))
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
