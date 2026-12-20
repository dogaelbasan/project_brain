//! What the app sees of a `project_brain/` folder, and the validation that produces it.

use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;
use serde_json::{Map, Value};

use crate::blocks::{BlockKind, DOCS, Entry, INDEX, Markers, one_line};
use crate::frontmatter;
use crate::layout::{Layout, Position};
use crate::names;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum IssueCode {
    InvalidName,
    MissingFile,
    Unreadable,
    Frontmatter,
    MissingField,
    IdMismatch,
    InvalidList,
    InvalidLink,
    BrokenLink,
    SelfLink,
    DuplicateLink,
    /// A generated block has missing or broken markers. Repairable.
    Markers,
    /// A generated block is out of date. Repairable.
    Stale,
    Layout,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Issue {
    pub code: IssueCode,
    pub message: String,
}

impl Issue {
    pub fn new(code: IssueCode, message: impl Into<String>) -> Self {
        Issue {
            code,
            message: message.into(),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct Snapshot {
    pub brain: BrainFile,
    pub sections: Vec<Section>,
    pub positions: BTreeMap<String, Position>,
    #[serde(rename = "layoutIssues")]
    pub layout_issues: Vec<Issue>,
}

#[derive(Debug, Serialize)]
pub struct BrainFile {
    pub exists: bool,
    pub issues: Vec<Issue>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Section {
    /// The folder name.
    pub id: String,
    /// False if the folder name breaks the naming rules, which makes the section read-only.
    pub usable: bool,
    pub title: Option<String>,
    pub summary: Option<String>,
    pub tech: Vec<String>,
    /// Code paths relative to the project root. Never opened or checked: they are outside the folder.
    pub paths: Vec<String>,
    pub links: Vec<Link>,
    pub docs: Vec<Doc>,
    pub issues: Vec<Issue>,
    #[serde(skip)]
    pub has_file: bool,
}

#[derive(Debug, Serialize)]
pub struct Link {
    /// Position in the frontmatter list. Together with `to` it identifies the link.
    pub index: usize,
    pub to: Option<String>,
    pub label: Option<String>,
    pub issues: Vec<Issue>,
}

#[derive(Debug, Serialize)]
pub struct Doc {
    /// The file name without `.md`.
    pub name: String,
    /// False if the file name breaks the naming rules, which makes the doc read-only.
    pub usable: bool,
    pub title: Option<String>,
    pub summary: Option<String>,
    pub issues: Vec<Issue>,
}

/// The content of a file, or why it could not be read.
pub type Content = Result<String, Issue>;

pub struct RawSection {
    pub id: String,
    pub file: Content,
    pub docs: Vec<(String, Content)>,
}

pub struct RawBrain {
    pub brain: Content,
    pub sections: Vec<RawSection>,
    /// `None` if there is no layout file.
    pub layout: Option<Content>,
}

impl Snapshot {
    pub fn build(raw: &RawBrain) -> Self {
        let ids: BTreeSet<&str> = raw.sections.iter().map(|s| s.id.as_str()).collect();
        let sections: Vec<Section> = raw
            .sections
            .iter()
            .map(|s| build_section(s, &ids))
            .collect();

        let issues = match &raw.brain {
            Ok(text) => check_block(&INDEX, text, &index_lines(&sections)),
            Err(issue) => vec![issue.clone()],
        };
        let exists = !issues.iter().any(|i| i.code == IssueCode::MissingFile);

        let (positions, layout_issues) = match &raw.layout {
            None => (BTreeMap::new(), vec![]),
            Some(Err(issue)) => (BTreeMap::new(), vec![issue.clone()]),
            Some(Ok(text)) => match Layout::parse(text) {
                Ok(layout) => (layout.positions, vec![]),
                Err(e) => {
                    let message = format!(
                        "Saved node positions can't be read ({e}). Moving a node replaces the file."
                    );
                    (
                        BTreeMap::new(),
                        vec![Issue::new(IssueCode::Layout, message)],
                    )
                }
            },
        };

        Snapshot {
            brain: BrainFile { exists, issues },
            sections,
            positions,
            layout_issues,
        }
    }
}

/// The lines of the section index.
pub fn index_lines(sections: &[Section]) -> Vec<String> {
    let entries: Vec<Entry> = sections
        .iter()
        .filter(|s| s.usable && s.has_file)
        .map(|s| Entry {
            id: Some(&s.id),
            title: s.title.as_deref().unwrap_or(&s.id),
            path: format!("sections/{}/SECTION.md", s.id),
            summary: s.summary.as_deref(),
        })
        .collect();
    INDEX.lines(&entries)
}

/// The lines of a section's docs block.
pub fn docs_lines(docs: &[Doc]) -> Vec<String> {
    let entries: Vec<Entry> = docs
        .iter()
        .filter(|d| d.usable)
        .map(|d| Entry {
            id: None,
            title: d.title.as_deref().unwrap_or(&d.name),
            path: format!("{}.md", d.name),
            summary: d.summary.as_deref(),
        })
        .collect();
    DOCS.lines(&entries)
}

fn check_block(kind: &BlockKind, text: &str, lines: &[String]) -> Vec<Issue> {
    let (code, message) = match kind.find(text) {
        Markers::Valid(inner) if kind.is_current(&text[inner.clone()], lines) => return vec![],
        Markers::Valid(_) => (IssueCode::Stale, "The generated list is out of date"),
        Markers::Missing => (
            IssueCode::Markers,
            "The markers of the generated list are missing",
        ),
        Markers::Broken => (
            IssueCode::Markers,
            "The markers of the generated list are duplicated, unpaired or out of order",
        ),
    };
    vec![Issue::new(code, message)]
}

fn build_section(raw: &RawSection, ids: &BTreeSet<&str>) -> Section {
    let docs: Vec<Doc> = raw
        .docs
        .iter()
        .map(|(name, content)| build_doc(name, content))
        .collect();
    let mut section = Section {
        id: raw.id.clone(),
        usable: names::is_valid(&raw.id),
        title: None,
        summary: None,
        tech: vec![],
        paths: vec![],
        links: vec![],
        docs,
        issues: vec![],
        has_file: true,
    };
    if !section.usable {
        section.issues.push(invalid_name("folder"));
    }
    let text = match &raw.file {
        Ok(text) => text,
        Err(issue) => {
            section.has_file = issue.code != IssueCode::MissingFile;
            section.issues.push(issue.clone());
            return section;
        }
    };
    match frontmatter::parse(text) {
        Ok(map) => {
            if let Some(id) = required(&map, "id", &mut section.issues)
                && id != raw.id
            {
                section.issues.push(Issue::new(
                    IssueCode::IdMismatch,
                    format!("id is \"{id}\" but the folder is \"{}\"", raw.id),
                ));
            }
            section.title = required(&map, "title", &mut section.issues);
            section.summary = required(&map, "summary", &mut section.issues);
            section.tech = text_list(&map, "tech", &mut section.issues);
            section.paths = text_list(&map, "paths", &mut section.issues);
            section.links = links(&map, &raw.id, ids, &mut section.issues);
        }
        Err(message) => section
            .issues
            .push(Issue::new(IssueCode::Frontmatter, message)),
    }
    section.issues.extend(check_block(
        &DOCS,
        frontmatter::body_of(text),
        &docs_lines(&section.docs),
    ));
    section
}

fn build_doc(name: &str, content: &Content) -> Doc {
    let mut doc = Doc {
        name: name.to_string(),
        usable: names::is_valid_doc(name),
        title: None,
        summary: None,
        issues: vec![],
    };
    if !doc.usable {
        doc.issues.push(invalid_name("file"));
    }
    match content.as_ref().map(|text| frontmatter::parse(text)) {
        Ok(Ok(map)) => {
            doc.title = required(&map, "title", &mut doc.issues);
            doc.summary = required(&map, "summary", &mut doc.issues);
        }
        Ok(Err(message)) => doc.issues.push(Issue::new(IssueCode::Frontmatter, message)),
        Err(issue) => doc.issues.push(issue.clone()),
    }
    doc
}

fn invalid_name(what: &str) -> Issue {
    Issue::new(
        IssueCode::InvalidName,
        format!("The {what} name is not valid kebab-case, so the app can't open or change it"),
    )
}

fn required(map: &Map<String, Value>, key: &str, issues: &mut Vec<Issue>) -> Option<String> {
    let problem = match map.get(key) {
        Some(Value::String(s)) if !s.trim().is_empty() => return Some(s.clone()),
        None | Some(Value::Null | Value::String(_)) => format!("{key} is missing"),
        Some(_) => format!("{key} is not text. Put quotes around the value."),
    };
    issues.push(Issue::new(IssueCode::MissingField, problem));
    None
}

/// The usable entries of an optional list of short texts, each on one line.
pub fn text_list(map: &Map<String, Value>, key: &str, issues: &mut Vec<Issue>) -> Vec<String> {
    let list = match map.get(key) {
        None | Some(Value::Null) => return vec![],
        Some(Value::Array(list)) => list,
        Some(_) => {
            let message = format!("{key} is not a list");
            issues.push(Issue::new(IssueCode::InvalidList, message));
            return vec![];
        }
    };
    let texts = list.iter().filter_map(Value::as_str).map(one_line);
    let texts: Vec<String> = texts.filter(|text| !text.is_empty()).collect();
    if texts.len() < list.len() {
        let message =
            format!("{key} has an entry that is empty or not text. Put quotes around each entry.");
        issues.push(Issue::new(IssueCode::InvalidList, message));
    }
    texts
}

fn links(
    map: &Map<String, Value>,
    own_id: &str,
    ids: &BTreeSet<&str>,
    issues: &mut Vec<Issue>,
) -> Vec<Link> {
    let list = match map.get("links") {
        None | Some(Value::Null) => return vec![],
        Some(Value::Array(list)) => list,
        Some(_) => {
            issues.push(Issue::new(IssueCode::InvalidLink, "links is not a list"));
            return vec![];
        }
    };
    let mut seen = BTreeSet::new();
    list.iter()
        .enumerate()
        .map(|(index, entry)| {
            let mut issues = vec![];
            let mut add = |code, message: String| issues.push(Issue::new(code, message));
            let to = entry.get("to").and_then(Value::as_str).map(str::to_string);
            match to.as_deref() {
                None => add(
                    IssueCode::InvalidLink,
                    "This link has no target: \"to\" is missing or not text".into(),
                ),
                Some(to) if to == own_id => {
                    add(IssueCode::SelfLink, "This section links to itself".into())
                }
                Some(to) if !ids.contains(to) => add(
                    IssueCode::BrokenLink,
                    format!("This link points to \"{to}\", which does not exist"),
                ),
                Some(to) if !seen.insert(to.to_string()) => add(
                    IssueCode::DuplicateLink,
                    format!("\"{to}\" is linked more than once"),
                ),
                Some(_) => {}
            }
            let label = match entry.get("label") {
                Some(Value::String(s)) if !s.trim().is_empty() => Some(s.clone()),
                None | Some(Value::Null | Value::String(_)) => None,
                Some(_) => {
                    add(IssueCode::InvalidLink, "The link label is not text".into());
                    None
                }
            };
            Link {
                index,
                to,
                label,
                issues,
            }
        })
        .collect()
}
