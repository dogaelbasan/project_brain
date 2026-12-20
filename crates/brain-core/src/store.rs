//! All access to the files of one `project_brain/` folder.
//!
//! Callers name files by section id and doc name and never by path. `Brain::resolve` is the only
//! place that turns those names into paths.

use std::collections::BTreeMap;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::blocks::{BlockKind, DOCS, INDEX, one_line};
use crate::frontmatter::{self, Edit};
use crate::layout::{Layout, Position};
use crate::model::{self, Content, Issue, IssueCode, RawBrain, RawSection, Snapshot};
use crate::{Error, Result, names};

pub const BRAIN_DIR: &str = "project_brain";
const BRAIN_FILE: &str = "BRAIN.md";
const SECTION_FILE: &str = "SECTION.md";
const LAYOUT_FILE: &str = ".layout.json";
const SECTIONS_DIR: &str = "sections";

/// The body of a new section above its docs block. Matches the headings in docs/FORMAT.md.
const SECTION_BODY: &str = "\
## What it does

## Tech

## How it works

## Key files

## Connections

";

/// The text of a new BRAIN.md around the index. Matches the template in BRAIN_SETUP.md.
const STARTER: &str = "\
# Project brain

Describe the project here in a few sentences.

## How to use this folder

1. Read this file first.
2. Pick the sections you need by their summary in the index below and open their `SECTION.md`.
3. Follow `links` in the frontmatter to related sections, and open detail docs only when you need them.

## Sections

<!-- brain:index:start -->
<!-- brain:index:end -->

## Changing these files

- `SECTION.md` and detail docs start with YAML frontmatter. Put values in double quotes.
- A section's `id` equals its folder name. `links` point to the ids of other sections.
- In a `SECTION.md`, `tech` names the technologies used and `paths` the code it covers. The body has the
  parts What it does, Tech, How it works, Key files and Connections, in this order. Keep all of them
  up to date, and put anything deeper into a detail doc.
- The lists between the `brain:` marker lines repeat titles and summaries from the frontmatter. When you
  add, rename or remove a file, or change a title or summary, update the matching list: sections in
  this file, detail docs in their `SECTION.md`. Keep the marker lines and the sort order.
";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum FileRef {
    Brain,
    Section { section: String },
    Doc { section: String, doc: String },
}

#[derive(Debug, Serialize)]
pub struct FileView {
    /// The whole file, frontmatter included.
    pub content: String,
    /// The part to render as Markdown.
    pub body: String,
    /// From the frontmatter. `None` if missing, not text, or in BRAIN.md.
    pub title: Option<String>,
    pub summary: Option<String>,
    pub tech: Vec<String>,
    pub paths: Vec<String>,
}

/// The frontmatter values that `Brain::update_fields` sets.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct Fields {
    pub title: String,
    pub summary: String,
    /// `tech` and `paths` belong to sections. `None` leaves the list in the file alone.
    pub tech: Option<Vec<String>>,
    pub paths: Option<Vec<String>>,
}

#[derive(Debug)]
pub struct Brain {
    /// Canonical path of the `project_brain` folder.
    root: PathBuf,
}

impl Brain {
    /// Opens the brain of a project. Returns `None` if the project has no `project_brain` folder.
    pub fn open(project: &Path) -> Result<Option<Brain>> {
        let project = project
            .canonicalize()
            .map_err(|e| io_error(&project.display().to_string(), e))?;
        let root = project.join(BRAIN_DIR);
        match fs::symlink_metadata(&root) {
            Ok(meta) if meta.is_symlink() => Err(Error::OutsideBrain(BRAIN_DIR.into())),
            Ok(meta) if meta.is_dir() => Ok(Some(Brain { root })),
            Ok(_) => Err(Error::Invalid(format!("{BRAIN_DIR} is not a folder"))),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
            Err(e) => Err(io_error(BRAIN_DIR, e)),
        }
    }

    // ---- Paths ----

    /// Turns path components into a path inside the brain folder. Nothing on the way, including the
    /// last component, may be a symbolic link. The path itself does not have to exist.
    fn resolve(&self, components: &[&str]) -> Result<PathBuf> {
        let mut path = self.root.clone();
        for component in components {
            let plain = !matches!(*component, "" | "." | "..")
                && !component.contains(['/', '\\', ':', '\0']);
            if !plain {
                return Err(Error::OutsideBrain(components.join("/")));
            }
            path.push(component);
            match fs::symlink_metadata(&path) {
                Ok(meta) if meta.is_symlink() => {
                    return Err(Error::OutsideBrain(components.join("/")));
                }
                Ok(_) => {}
                Err(e) if e.kind() == ErrorKind::NotFound => {}
                Err(e) => return Err(io_error(&components.join("/"), e)),
            }
        }
        // The checks above already rule an escape out. This one doesn't depend on their reasoning.
        let existing = path
            .ancestors()
            .find(|p| p.exists())
            .and_then(|p| p.canonicalize().ok());
        if !existing.is_some_and(|p| p.starts_with(&self.root)) {
            return Err(Error::OutsideBrain(components.join("/")));
        }
        Ok(path)
    }

    fn section_dir(&self, id: &str) -> Result<PathBuf> {
        names::check_section(id)?;
        self.resolve(&[SECTIONS_DIR, id])
    }

    fn file_path(&self, file: &FileRef) -> Result<PathBuf> {
        match file {
            FileRef::Brain => self.resolve(&[BRAIN_FILE]),
            FileRef::Section { section } => {
                names::check_section(section)?;
                self.resolve(&[SECTIONS_DIR, section, SECTION_FILE])
            }
            FileRef::Doc { section, doc } => {
                names::check_section(section)?;
                names::check_doc(doc)?;
                self.resolve(&[SECTIONS_DIR, section, &format!("{doc}.md")])
            }
        }
    }

    // ---- Reading ----

    /// How many sections there are, without reading them.
    pub fn section_count(&self) -> Result<usize> {
        let entries = self.list(&[SECTIONS_DIR])?;
        Ok(entries.iter().filter(|(_, is_dir)| *is_dir).count())
    }

    /// Reads and validates the whole folder. Problems end up in the snapshot, not in an error.
    pub fn snapshot(&self) -> Result<Snapshot> {
        Ok(Snapshot::build(&self.read_raw()?))
    }

    fn read_raw(&self) -> Result<RawBrain> {
        if !self.root.is_dir() {
            return Err(Error::NotFound(BRAIN_DIR.into()));
        }
        let layout = match self.read_content(&[LAYOUT_FILE]) {
            Err(issue) if issue.code == IssueCode::MissingFile => None,
            content => Some(content.map_err(|i| Issue::new(IssueCode::Layout, i.message))),
        };
        let mut sections = Vec::new();
        for (id, is_dir) in self.list(&[SECTIONS_DIR])? {
            if is_dir {
                sections.push(self.read_section(id));
            }
        }
        Ok(RawBrain {
            brain: self.read_content(&[BRAIN_FILE]),
            sections,
            layout,
        })
    }

    fn read_section(&self, id: String) -> RawSection {
        let entries = match self.list(&[SECTIONS_DIR, &id]) {
            Ok(entries) => entries,
            Err(e) => {
                return RawSection {
                    id,
                    file: Err(Issue::new(IssueCode::Unreadable, e.to_string())),
                    docs: vec![],
                };
            }
        };
        let files = || entries.iter().filter(|(_, is_dir)| !is_dir);
        // Compare names exactly: a case-insensitive file system would also find section.md.
        let file = if files().any(|(name, _)| name == SECTION_FILE) {
            self.read_content(&[SECTIONS_DIR, &id, SECTION_FILE])
        } else {
            Err(missing(SECTION_FILE))
        };
        let docs = files()
            .filter(|(name, _)| name != SECTION_FILE)
            .filter_map(|(name, _)| {
                let stem = name.strip_suffix(".md")?;
                let content = self.read_content(&[SECTIONS_DIR, &id, name]);
                Some((stem.to_string(), content))
            })
            .collect();
        RawSection { id, file, docs }
    }

    /// Names in a folder, sorted, with whether each is a folder. Skips symbolic links and names that
    /// are not Unicode. A folder that does not exist is empty.
    fn list(&self, components: &[&str]) -> Result<Vec<(String, bool)>> {
        let label = components.join("/");
        let entries = match fs::read_dir(self.resolve(components)?) {
            Ok(entries) => entries,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(vec![]),
            Err(e) => return Err(io_error(&label, e)),
        };
        let mut names = Vec::new();
        for entry in entries {
            let entry = entry.map_err(|e| io_error(&label, e))?;
            let kind = entry.file_type().map_err(|e| io_error(&label, e))?;
            if let Ok(name) = entry.file_name().into_string()
                && !kind.is_symlink()
            {
                names.push((name, kind.is_dir()));
            }
        }
        // By name without the extension, so that docs sort the same way everywhere.
        names.sort_by(|a, b| {
            let stem = |n: &str| n.strip_suffix(".md").unwrap_or(n).to_string();
            stem(&a.0).cmp(&stem(&b.0))
        });
        Ok(names)
    }

    fn read_content(&self, components: &[&str]) -> Content {
        let name = components.last().copied().unwrap_or_default();
        let path = self
            .resolve(components)
            .map_err(|e| Issue::new(IssueCode::Unreadable, e.to_string()))?;
        match fs::read(path) {
            Ok(bytes) => String::from_utf8(bytes).map_err(|_| {
                Issue::new(IssueCode::Unreadable, format!("{name} is not UTF-8 text"))
            }),
            Err(e) if e.kind() == ErrorKind::NotFound => Err(missing(name)),
            Err(e) => Err(Issue::new(
                IssueCode::Unreadable,
                format!("{name} can't be read: {e}"),
            )),
        }
    }

    pub fn read_file(&self, file: &FileRef) -> Result<FileView> {
        let content = self.read_text(file)?;
        if *file == FileRef::Brain {
            return Ok(FileView {
                body: content.clone(),
                content,
                title: None,
                summary: None,
                tech: vec![],
                paths: vec![],
            });
        }
        let fields = frontmatter::parse(&content).unwrap_or_default();
        let text = |key| fields.get(key).and_then(Value::as_str).map(str::to_string);
        // Problems are reported by the snapshot.
        let list = |key| model::text_list(&fields, key, &mut vec![]);
        Ok(FileView {
            body: frontmatter::body_of(&content).to_string(),
            title: text("title"),
            summary: text("summary"),
            tech: list("tech"),
            paths: list("paths"),
            content,
        })
    }

    fn read_text(&self, file: &FileRef) -> Result<String> {
        let bytes = fs::read(self.file_path(file)?).map_err(|e| io_error(&file.label(), e))?;
        String::from_utf8(bytes)
            .map_err(|_| Error::Invalid(format!("{} is not UTF-8 text", file.label())))
    }

    // ---- Writing ----

    fn write_text(&self, file: &FileRef, text: &str) -> Result<()> {
        fs::write(self.file_path(file)?, text).map_err(|e| io_error(&file.label(), e))
    }

    /// Fails if the file is not the one the caller started from. `None` skips the check.
    fn check_base(&self, file: &FileRef, base: Option<&str>) -> Result<()> {
        let Some(base) = base else { return Ok(()) };
        match self.read_text(file) {
            Ok(current) if current == base => Ok(()),
            Ok(_) | Err(Error::NotFound(_)) => Err(Error::Conflict(file.label())),
            Err(e) => Err(e),
        }
    }

    /// Saves the whole text of a file. `base` is the text the edit started from; saving over a file
    /// that has changed since is a conflict unless `base` is `None`.
    pub fn save_file(&self, file: &FileRef, text: &str, base: Option<&str>) -> Result<()> {
        self.check_base(file, base)?;
        let before = self.read_text(file).unwrap_or_default();
        self.write_text(file, text)?;
        self.sync_after_edit(file, &before, text)
    }

    /// Sets values in the frontmatter. `base` works as in `save_file`.
    pub fn update_fields(&self, file: &FileRef, fields: &Fields, base: Option<&str>) -> Result<()> {
        if *file == FileRef::Brain {
            return Err(Error::Invalid("BRAIN.md has no title or summary".into()));
        }
        self.check_base(file, base)?;
        let before = self.read_text(file)?;
        let current = frontmatter::parse(&before).map_err(Error::Invalid)?;
        let mut edits = Vec::new();
        for (key, value) in [("title", &fields.title), ("summary", &fields.summary)] {
            let value = required(key, value)?;
            // Leave an unchanged value alone, however it is written in the file.
            let same = current
                .get(key)
                .and_then(Value::as_str)
                .is_some_and(|old| one_line(old) == value);
            if !same {
                edits.push(Edit::Set(key, value));
            }
        }
        for (key, values) in [("tech", &fields.tech), ("paths", &fields.paths)] {
            let Some(values) = values else { continue };
            let values = values.iter().map(|v| one_line(v));
            let values: Vec<String> = values.filter(|v| !v.is_empty()).collect();
            if values != model::text_list(&current, key, &mut vec![]) {
                edits.push(Edit::SetList(key, values));
            }
        }
        let after = frontmatter::edit(&before, &edits)?;
        if after != before {
            self.write_text(file, &after)?;
        }
        self.sync_after_edit(file, &before, &after)
    }

    /// Updates the generated list that shows this file, if its title or summary changed.
    fn sync_after_edit(&self, file: &FileRef, before: &str, after: &str) -> Result<()> {
        let fields = |text: &str| {
            let map = frontmatter::parse(text).unwrap_or_default();
            (map.get("title").cloned(), map.get("summary").cloned())
        };
        if *file == FileRef::Brain || fields(before) == fields(after) {
            return Ok(());
        }
        match file {
            FileRef::Doc { section, .. } => self.sync_docs(section),
            _ => self.sync_index(),
        }
    }

    // ---- Generated blocks ----

    /// Regenerates the section index, unless BRAIN.md is missing or its markers are not valid.
    fn sync_index(&self) -> Result<()> {
        let lines = model::index_lines(&self.snapshot()?.sections);
        self.sync_block(&FileRef::Brain, &INDEX, &lines)
    }

    fn sync_docs(&self, section: &str) -> Result<()> {
        let lines = self.docs_lines(section)?;
        self.sync_block(&section_ref(section), &DOCS, &lines)
    }

    fn docs_lines(&self, section: &str) -> Result<Vec<String>> {
        let snapshot = self.snapshot()?;
        let found = snapshot.sections.iter().find(|s| s.id == section);
        let section = found.ok_or_else(|| Error::NotFound(format!("Section \"{section}\"")))?;
        Ok(model::docs_lines(&section.docs))
    }

    fn sync_block(&self, file: &FileRef, kind: &BlockKind, lines: &[String]) -> Result<()> {
        // An unreadable or missing file is already reported as a warning and needs a decision.
        let Ok(text) = self.read_text(file) else {
            return Ok(());
        };
        match on_body(file, &text, |body| kind.regenerate(body, lines)) {
            Some(updated) if updated != text => self.write_text(file, &updated),
            _ => Ok(()),
        }
    }

    pub fn repair_index(&self) -> Result<()> {
        let lines = model::index_lines(&self.snapshot()?.sections);
        let text = match self.read_text(&FileRef::Brain) {
            Ok(text) => text,
            Err(Error::NotFound(_)) => STARTER.to_string(),
            Err(e) => return Err(e),
        };
        self.write_text(&FileRef::Brain, &INDEX.repair(&text, &lines))
    }

    pub fn repair_docs(&self, section: &str) -> Result<()> {
        let lines = self.docs_lines(section)?;
        let file = section_ref(section);
        let text = self.read_text(&file)?;
        let repaired = on_body(&file, &text, |body| Some(DOCS.repair(body, &lines)));
        self.write_text(&file, &repaired.unwrap_or(text))
    }

    // ---- Sections ----

    pub fn create_section(&self, id: &str, title: &str, summary: &str) -> Result<()> {
        let dir = self.section_dir(id)?;
        let template = "---\nid: x\ntitle: x\nsummary: x\nlinks: []\n---\n\n";
        // Through the editor, because an id like 404 needs quotes to stay text.
        let template = frontmatter::edit(template, &[Edit::Set("id", id.to_string())])?;
        let body = SECTION_BODY.to_string() + &DOCS.render(&DOCS.lines(&[]), "\n");
        let text = new_file(&template, title, summary, &body)?;
        fs::create_dir_all(self.resolve(&[SECTIONS_DIR])?)
            .map_err(|e| io_error(SECTIONS_DIR, e))?;
        fs::create_dir(&dir).map_err(|e| match e.kind() {
            ErrorKind::AlreadyExists => Error::AlreadyExists(format!("Section \"{id}\"")),
            _ => io_error(id, e),
        })?;
        self.write_text(&section_ref(id), &text)?;
        self.sync_index()
    }

    /// Renames a section: its folder, its id, every link to it, its saved position and the index.
    pub fn rename_section(&self, from: &str, to: &str) -> Result<()> {
        let from_dir = self.section_dir(from)?;
        let to_dir = self.section_dir(to)?;
        if from == to {
            return Ok(());
        }
        if !from_dir.is_dir() {
            return Err(Error::NotFound(format!("Section \"{from}\"")));
        }
        if to_dir.exists() {
            return Err(Error::AlreadyExists(format!("Section \"{to}\"")));
        }

        // Work out every change before making the first one.
        let mut changes = Vec::new();
        for section in self.snapshot()?.sections.iter().filter(|s| s.usable) {
            let mut edits = Vec::new();
            if section.id == from {
                edits.push(Edit::Set("id", to.to_string()));
            }
            let to_update = section
                .links
                .iter()
                .filter(|l| l.to.as_deref() == Some(from));
            edits.extend(to_update.map(|l| Edit::SetLinkTarget(l.index, to.to_string())));
            if edits.is_empty() {
                continue;
            }
            let text = self.read_text(&section_ref(&section.id))?;
            let text = frontmatter::edit(&text, &edits)
                .map_err(|e| Error::Invalid(format!("Section \"{}\": {e}", section.id)))?;
            let new_id = if section.id == from { to } else { &section.id };
            changes.push((section_ref(new_id), text));
        }

        fs::rename(&from_dir, &to_dir).map_err(|e| io_error(from, e))?;
        for (file, text) in &changes {
            self.write_text(file, text)?;
        }
        self.update_layout(false, |positions| {
            if let Some(position) = positions.remove(from) {
                positions.insert(to.to_string(), position);
            }
        })?;
        self.sync_index()
    }

    /// Deletes a section folder with everything in it, and every link to it in other sections.
    pub fn delete_section(&self, id: &str) -> Result<()> {
        let dir = self.section_dir(id)?;
        if !dir.is_dir() {
            return Err(Error::NotFound(format!("Section \"{id}\"")));
        }

        // Work out every change before making the first one.
        let mut changes = Vec::new();
        for section in self.snapshot()?.sections.iter().filter(|s| s.id != id) {
            // From the last to the first, because removing a link moves the ones after it.
            let links = section.links.iter().rev();
            let edits: Vec<Edit> = links
                .filter(|l| l.to.as_deref() == Some(id))
                .map(|l| Edit::RemoveLink(l.index))
                .collect();
            if edits.is_empty() {
                continue;
            }
            let file = section_ref(&section.id);
            let text = self
                .read_text(&file)
                .and_then(|text| frontmatter::edit(&text, &edits))
                .map_err(|e| {
                    Error::Invalid(format!(
                        "The link from section \"{}\" can't be removed, so nothing was deleted: {e}",
                        section.id
                    ))
                })?;
            changes.push((file, text));
        }

        for (file, text) in &changes {
            self.write_text(file, text)?;
        }
        fs::remove_dir_all(dir).map_err(|e| io_error(&format!("Section \"{id}\""), e))?;
        self.update_layout(false, |positions| {
            positions.remove(id);
        })?;
        self.sync_index()
    }

    // ---- Detail docs ----

    pub fn create_doc(&self, section: &str, doc: &str, title: &str, summary: &str) -> Result<()> {
        let file = doc_ref(section, doc);
        let path = self.file_path(&file)?;
        if !self.section_dir(section)?.is_dir() {
            return Err(Error::NotFound(format!("Section \"{section}\"")));
        }
        if path.exists() {
            return Err(Error::AlreadyExists(file.label()));
        }
        let text = new_file("---\ntitle: x\nsummary: x\n---\n\n", title, summary, "")?;
        self.write_text(&file, &text)?;
        self.sync_docs(section)
    }

    /// Renames the file of a detail doc. Its title stays the same.
    pub fn rename_doc(&self, section: &str, from: &str, to: &str) -> Result<()> {
        let from_path = self.file_path(&doc_ref(section, from))?;
        let to_path = self.file_path(&doc_ref(section, to))?;
        if from == to {
            return Ok(());
        }
        if to_path.exists() {
            return Err(Error::AlreadyExists(doc_ref(section, to).label()));
        }
        fs::rename(from_path, to_path).map_err(|e| io_error(&doc_ref(section, from).label(), e))?;
        self.sync_docs(section)
    }

    pub fn delete_doc(&self, section: &str, doc: &str) -> Result<()> {
        let file = doc_ref(section, doc);
        fs::remove_file(self.file_path(&file)?).map_err(|e| io_error(&file.label(), e))?;
        self.sync_docs(section)
    }

    // ---- Links ----

    pub fn add_link(&self, from: &str, to: &str, label: Option<&str>) -> Result<()> {
        if from == to {
            return Err(Error::Invalid("A section can't link to itself".into()));
        }
        if !self.section_dir(to)?.is_dir() {
            return Err(Error::NotFound(format!("Section \"{to}\"")));
        }
        self.edit_links(from, |links| {
            if links.iter().any(|l| l["to"] == to) {
                return Err(Error::AlreadyExists(format!(
                    "A link from \"{from}\" to \"{to}\""
                )));
            }
            Ok(Edit::AddLink {
                to: to.to_string(),
                label: label_text(label),
            })
        })
    }

    /// `index` and `to` must both match the file, so that a link list that changed on disk is never
    /// edited in the wrong place.
    pub fn relabel_link(
        &self,
        from: &str,
        index: usize,
        to: Option<&str>,
        label: Option<&str>,
    ) -> Result<()> {
        self.edit_links(from, |links| {
            check_link(links, from, index, to)?;
            Ok(Edit::SetLinkLabel(index, label_text(label)))
        })
    }

    /// See `relabel_link` for `index` and `to`.
    pub fn remove_link(&self, from: &str, index: usize, to: Option<&str>) -> Result<()> {
        self.edit_links(from, |links| {
            check_link(links, from, index, to)?;
            Ok(Edit::RemoveLink(index))
        })
    }

    fn edit_links(&self, from: &str, change: impl Fn(&[Value]) -> Result<Edit>) -> Result<()> {
        let file = section_ref(from);
        let text = self.read_text(&file)?;
        let map = frontmatter::parse(&text).map_err(Error::Invalid)?;
        let links = map.get("links").and_then(Value::as_array);
        let edit = change(links.map_or(&[], Vec::as_slice))?;
        self.write_text(&file, &frontmatter::edit(&text, &[edit])?)
    }

    // ---- Layout ----

    /// Stores positions for the given sections and keeps the others.
    pub fn save_positions(&self, new: BTreeMap<String, Position>) -> Result<()> {
        self.update_layout(true, |positions| positions.extend(new))
    }

    /// `replace_invalid` allows a layout file that can't be read to be replaced.
    fn update_layout(
        &self,
        replace_invalid: bool,
        change: impl FnOnce(&mut BTreeMap<String, Position>),
    ) -> Result<()> {
        let path = self.resolve(&[LAYOUT_FILE])?;
        let mut layout = match self.read_content(&[LAYOUT_FILE]) {
            Ok(text) => match Layout::parse(&text) {
                Ok(layout) => layout,
                Err(_) if replace_invalid => Layout::default(),
                Err(_) => return Ok(()),
            },
            Err(issue) if issue.code == IssueCode::MissingFile || replace_invalid => {
                Layout::default()
            }
            Err(_) => return Ok(()),
        };
        let before = layout.positions.clone();
        change(&mut layout.positions);
        if layout.positions == before {
            return Ok(());
        }
        fs::write(path, layout.render()).map_err(|e| io_error(LAYOUT_FILE, e))
    }
}

impl FileRef {
    fn label(&self) -> String {
        match self {
            FileRef::Brain => BRAIN_FILE.into(),
            FileRef::Section { section } => format!("{section}/{SECTION_FILE}"),
            FileRef::Doc { section, doc } => format!("{section}/{doc}.md"),
        }
    }
}

fn section_ref(id: &str) -> FileRef {
    FileRef::Section { section: id.into() }
}

fn doc_ref(section: &str, doc: &str) -> FileRef {
    FileRef::Doc {
        section: section.into(),
        doc: doc.into(),
    }
}

fn missing(name: &str) -> Issue {
    Issue::new(IssueCode::MissingFile, format!("{name} is missing"))
}

fn io_error(what: &str, e: std::io::Error) -> Error {
    match e.kind() {
        ErrorKind::NotFound => Error::NotFound(what.into()),
        _ => Error::Io {
            path: what.into(),
            source: e,
        },
    }
}

/// Runs `change` on the part of a file that may hold a generated block: everything but frontmatter.
fn on_body(
    file: &FileRef,
    text: &str,
    change: impl FnOnce(&str) -> Option<String>,
) -> Option<String> {
    let body = match file {
        FileRef::Brain => text,
        _ => frontmatter::body_of(text),
    };
    let head = &text[..text.len() - body.len()];
    change(body).map(|body| format!("{head}{body}"))
}

fn required(key: &str, value: &str) -> Result<String> {
    let value = one_line(value);
    if value.is_empty() {
        return Err(Error::Invalid(format!("The {key} can't be empty")));
    }
    Ok(value)
}

fn new_file(template: &str, title: &str, summary: &str, body: &str) -> Result<String> {
    let edits = [
        Edit::Set("title", required("title", title)?),
        Edit::Set("summary", required("summary", summary)?),
    ];
    Ok(frontmatter::edit(template, &edits)? + body)
}

fn label_text(label: Option<&str>) -> Option<String> {
    label.map(one_line).filter(|l| !l.is_empty())
}

fn check_link(links: &[Value], from: &str, index: usize, to: Option<&str>) -> Result<()> {
    match links.get(index) {
        Some(link) if link.get("to").and_then(Value::as_str) == to => Ok(()),
        _ => Err(Error::Conflict(section_ref(from).label())),
    }
}
