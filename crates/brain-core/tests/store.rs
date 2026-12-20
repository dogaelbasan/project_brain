//! Runs `Brain` against real folders.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use brain_core::{Brain, Error, Fields, FileRef, IssueCode, Position};
use tempfile::TempDir;

struct Project {
    dir: TempDir,
    brain: Brain,
}

impl Project {
    /// A valid brain with `auth` (one doc, links to `db`) and `db`.
    fn new() -> Self {
        let dir = TempDir::new().unwrap();
        for (path, text) in [
            (
                "BRAIN.md",
                "# Shop\n\nIntro.\n\n<!-- brain:index:start -->\n- `auth` [Auth](sections/auth/SECTION.md): Signs users in.\n- `db` [Database](sections/db/SECTION.md): Stores users.\n<!-- brain:index:end -->\n\nOutro.\n",
            ),
            (
                "sections/auth/SECTION.md",
                "---\nid: auth\nowner: team-a # keep\ntitle: Auth\nsummary: Signs users in.\nlinks:\n  - to: db\n    label: reads users\n---\n\nAbout auth.\n\n<!-- brain:docs:start -->\n- [Tokens](tokens.md): How tokens work.\n<!-- brain:docs:end -->\n\nNotes.\n",
            ),
            (
                "sections/auth/tokens.md",
                "---\ntitle: Tokens\nsummary: How tokens work.\n---\n\nSee `src/token.rs`.\n",
            ),
            (
                "sections/db/SECTION.md",
                "---\nid: db\ntitle: Database\nsummary: Stores users.\n---\n\n<!-- brain:docs:start -->\n_No detail docs yet._\n<!-- brain:docs:end -->\n",
            ),
        ] {
            write(&dir.path().join("project_brain").join(path), text);
        }
        let brain = Brain::open(dir.path()).unwrap().unwrap();
        Project { dir, brain }
    }

    fn path(&self, path: &str) -> PathBuf {
        self.dir.path().join("project_brain").join(path)
    }

    fn read(&self, path: &str) -> String {
        fs::read_to_string(self.path(path)).unwrap()
    }

    fn write(&self, path: &str, text: &str) {
        write(&self.path(path), text);
    }

    /// Every issue in the folder, as `item: code`.
    fn issues(&self) -> Vec<String> {
        let s = self.brain.snapshot().unwrap();
        let mut all = Vec::new();
        let mut add = |item: String, issues: &[brain_core::Issue]| {
            all.extend(issues.iter().map(|i| format!("{item}: {:?}", i.code)));
        };
        add("BRAIN".into(), &s.brain.issues);
        add("layout".into(), &s.layout_issues);
        for section in &s.sections {
            add(section.id.clone(), &section.issues);
            for link in &section.links {
                add(format!("{}#{}", section.id, link.index), &link.issues);
            }
            for doc in &section.docs {
                add(format!("{}/{}", section.id, doc.name), &doc.issues);
            }
        }
        all
    }

    fn assert_clean(&self) {
        assert_eq!(self.issues(), Vec::<String>::new());
    }
}

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn section(id: &str) -> FileRef {
    FileRef::Section { section: id.into() }
}

fn doc(section: &str, doc: &str) -> FileRef {
    FileRef::Doc {
        section: section.into(),
        doc: doc.into(),
    }
}

fn fields(title: &str, summary: &str) -> Fields {
    Fields {
        title: title.into(),
        summary: summary.into(),
        ..Fields::default()
    }
}

// ---- Reading and validation ----

#[test]
fn reads_a_valid_brain() {
    let p = Project::new();
    p.assert_clean();
    let s = p.brain.snapshot().unwrap();
    assert!(s.brain.exists);
    assert_eq!(s.sections.len(), 2);
    assert_eq!(p.brain.section_count().unwrap(), 2);
    let auth = &s.sections[0];
    assert_eq!(auth.title.as_deref(), Some("Auth"));
    assert_eq!(auth.links[0].to.as_deref(), Some("db"));
    assert_eq!(auth.links[0].label.as_deref(), Some("reads users"));
    assert_eq!(auth.docs[0].summary.as_deref(), Some("How tokens work."));
    let file = p.brain.read_file(&doc("auth", "tokens")).unwrap();
    assert_eq!(file.body, "\nSee `src/token.rs`.\n");
    assert!(file.content.starts_with("---\ntitle: Tokens"));
    assert_eq!(file.title.as_deref(), Some("Tokens"));
    assert_eq!(file.summary.as_deref(), Some("How tokens work."));
}

#[test]
fn a_project_without_a_brain_is_not_an_error() {
    let dir = TempDir::new().unwrap();
    assert!(Brain::open(dir.path()).unwrap().is_none());
    assert!(Brain::open(&dir.path().join("nope")).is_err());
}

#[test]
fn an_empty_brain_loads() {
    let dir = TempDir::new().unwrap();
    fs::create_dir(dir.path().join("project_brain")).unwrap();
    let brain = Brain::open(dir.path()).unwrap().unwrap();
    let s = brain.snapshot().unwrap();
    assert!(!s.brain.exists && s.sections.is_empty());
    assert_eq!(s.brain.issues[0].code, IssueCode::MissingFile);
}

#[test]
fn problems_are_reported_on_the_item_they_affect() {
    let p = Project::new();
    const DOCS: &str =
        "<!-- brain:docs:start -->\n_No detail docs yet._\n<!-- brain:docs:end -->\n";
    p.write(
        "sections/malformed/SECTION.md",
        &format!("---\ntitle: [\n---\n{DOCS}"),
    );
    p.write(
        "sections/plain/SECTION.md",
        &format!("# No frontmatter\n{DOCS}"),
    );
    p.write(
        "sections/fields/SECTION.md",
        &format!("---\nid: other\ntitle: 5\nsummary: ' '\nlinks: x\ntech: Stripe\npaths: [src, 5, '']\n---\n{DOCS}"),
    );
    p.write("sections/links/SECTION.md", &format!("---\nid: links\ntitle: L\nsummary: S\nlinks: [{{to: db}}, {{to: ghost}}, {{to: links}}, {{to: db}}, {{label: x}}, auth, {{to: auth, label: 3}}]\n---\n{DOCS}"));
    p.write(
        "sections/Bad_Name/SECTION.md",
        &format!("---\nid: Bad_Name\ntitle: B\nsummary: S\n---\n{DOCS}"),
    );
    p.write("sections/auth/broken.md", "---\ntitle: \"\n---\n");
    p.write(
        "sections/auth/My Doc.md",
        "---\ntitle: T\nsummary: S\n---\n",
    );
    fs::write(p.path("sections/auth/binary.md"), [0xff, 0xfe, 0x00]).unwrap();
    fs::create_dir(p.path("sections/empty")).unwrap();
    p.write("sections/stray.txt", "ignored");
    p.write(".layout.json", "{oops");

    let mut issues = p.issues();
    issues.sort();
    let mut expected = vec![
        "BRAIN: Stale",
        "layout: Layout",
        "Bad_Name: InvalidName",
        "auth: Stale",
        "auth/My Doc: InvalidName",
        "auth/binary: Unreadable",
        "auth/broken: Frontmatter",
        "empty: MissingFile",
        "fields: IdMismatch",
        "fields: InvalidLink",
        "fields: InvalidList",
        "fields: InvalidList",
        "fields: MissingField",
        "fields: MissingField",
        "links#1: BrokenLink",
        "links#2: SelfLink",
        "links#3: DuplicateLink",
        "links#4: InvalidLink",
        "links#5: InvalidLink",
        "links#6: InvalidLink",
        "malformed: Frontmatter",
        "plain: Frontmatter",
    ];
    expected.sort();
    assert_eq!(issues, expected);
}

#[test]
fn marker_problems_are_reported() {
    let p = Project::new();
    p.write("BRAIN.md", "# No markers\n");
    let text = p.read("sections/db/SECTION.md");
    p.write(
        "sections/db/SECTION.md",
        &text.replace("<!-- brain:docs:end -->\n", ""),
    );
    assert_eq!(p.issues(), ["BRAIN: Markers", "db: Markers"]);
}

// ---- Path safety ----

#[test]
fn names_that_escape_are_rejected() {
    let p = Project::new();
    write(&p.dir.path().join("secret.md"), "secret");
    write(&p.dir.path().join("project_brain/outside.md"), "x");
    for bad in [
        "..", "../..", "../../..", "/etc", "a/../..", "..\\..", "C:\\x", "C:", "", ".", "a\0b",
    ] {
        assert!(p.brain.read_file(&section(bad)).is_err(), "{bad:?}");
        assert!(p.brain.read_file(&doc("auth", bad)).is_err(), "{bad:?}");
        assert!(p.brain.read_file(&doc(bad, "secret")).is_err(), "{bad:?}");
        assert!(
            p.brain.save_file(&doc("auth", bad), "x", None).is_err(),
            "{bad:?}"
        );
        assert!(p.brain.create_section(bad, "T", "S").is_err(), "{bad:?}");
        assert!(p.brain.rename_section("auth", bad).is_err(), "{bad:?}");
        assert!(p.brain.rename_section(bad, "new").is_err(), "{bad:?}");
        assert!(p.brain.delete_section(bad).is_err(), "{bad:?}");
        assert!(
            p.brain.create_doc("auth", bad, "T", "S").is_err(),
            "{bad:?}"
        );
        assert!(
            p.brain.rename_doc("auth", "tokens", bad).is_err(),
            "{bad:?}"
        );
        assert!(p.brain.delete_doc("auth", bad).is_err(), "{bad:?}");
        assert!(p.brain.add_link("auth", bad, None).is_err(), "{bad:?}");
        assert!(p.brain.repair_docs(bad).is_err(), "{bad:?}");
    }
    assert_eq!(
        fs::read_to_string(p.dir.path().join("secret.md")).unwrap(),
        "secret"
    );
    p.assert_clean();
}

#[cfg(unix)]
#[test]
fn symbolic_links_are_never_followed() {
    use std::os::unix::fs::symlink;

    let p = Project::new();
    let outside = TempDir::new().unwrap();
    let secret = outside.path().join("SECTION.md");
    fs::write(&secret, "secret").unwrap();
    fs::write(outside.path().join("doc.md"), "secret").unwrap();

    symlink(outside.path(), p.path("sections/linked")).unwrap();
    symlink(&secret, p.path("sections/auth/leak.md")).unwrap();
    symlink(
        outside.path().join("new.md"),
        p.path("sections/auth/dangling.md"),
    )
    .unwrap();

    for file in [
        section("linked"),
        doc("linked", "doc"),
        doc("auth", "leak"),
        doc("auth", "dangling"),
    ] {
        assert!(
            matches!(p.brain.read_file(&file), Err(Error::OutsideBrain(_))),
            "{file:?}"
        );
        assert!(
            matches!(
                p.brain.save_file(&file, "x", None),
                Err(Error::OutsideBrain(_))
            ),
            "{file:?}"
        );
    }
    assert!(p.brain.delete_section("linked").is_err());
    assert!(p.brain.create_doc("linked", "new", "T", "S").is_err());
    assert!(p.brain.create_doc("auth", "dangling", "T", "S").is_err());
    assert_eq!(fs::read_to_string(&secret).unwrap(), "secret");
    assert!(!outside.path().join("new.md").exists());
    p.assert_clean();

    // The top-level entries can be links too.
    fs::remove_file(p.path("BRAIN.md")).unwrap();
    symlink(&secret, p.path("BRAIN.md")).unwrap();
    symlink(outside.path().join("layout"), p.path(".layout.json")).unwrap();
    assert!(p.brain.repair_index().is_err());
    assert!(
        p.brain
            .save_positions(BTreeMap::from([(
                "auth".into(),
                Position { x: 1.0, y: 1.0 }
            )]))
            .is_err()
    );
    assert!(!outside.path().join("layout").exists());
    assert_eq!(fs::read_to_string(&secret).unwrap(), "secret");

    let other = TempDir::new().unwrap();
    symlink(p.path(""), other.path().join("project_brain")).unwrap();
    assert!(matches!(
        Brain::open(other.path()),
        Err(Error::OutsideBrain(_))
    ));
}

// ---- Editing ----

#[test]
fn saving_detects_changes_on_disk() {
    let p = Project::new();
    let file = doc("auth", "tokens");
    let base = p.brain.read_file(&file).unwrap().content;
    let agent = base.replace("See", "Read");
    p.write("sections/auth/tokens.md", &agent);

    assert!(matches!(
        p.brain.save_file(&file, "mine", Some(&base)),
        Err(Error::Conflict(_))
    ));
    assert!(matches!(
        p.brain.update_fields(&file, &fields("T", "S"), Some(&base)),
        Err(Error::Conflict(_))
    ));
    assert_eq!(p.read("sections/auth/tokens.md"), agent);

    let mine = base.replace("See", "Mine");
    p.brain.save_file(&file, &mine, None).unwrap();
    assert_eq!(p.read("sections/auth/tokens.md"), mine);

    fs::remove_file(p.path("sections/auth/tokens.md")).unwrap();
    assert!(matches!(
        p.brain.save_file(&file, "x", Some(&mine)),
        Err(Error::Conflict(_))
    ));
}

#[test]
fn editing_fields_keeps_the_rest_and_updates_the_lists() {
    let p = Project::new();
    let before = p.read("sections/auth/SECTION.md");
    let brain = p.read("BRAIN.md");
    p.brain
        .update_fields(
            &section("auth"),
            &fields("Sign-in: v2", "Signs users in."),
            Some(&before),
        )
        .unwrap();
    assert_eq!(
        p.read("sections/auth/SECTION.md"),
        before.replace("title: Auth", "title: 'Sign-in: v2'")
    );
    assert_eq!(p.read("BRAIN.md"), brain.replace("[Auth]", "[Sign-in: v2]"));

    p.brain
        .update_fields(
            &doc("auth", "tokens"),
            &fields("Tokens", "New summary."),
            None,
        )
        .unwrap();
    assert!(
        p.read("sections/auth/SECTION.md")
            .contains("- [Tokens](tokens.md): New summary.\n")
    );
    p.assert_clean();

    assert!(
        p.brain
            .update_fields(&section("auth"), &fields(" ", "S"), None)
            .is_err()
    );
    assert!(
        p.brain
            .update_fields(&FileRef::Brain, &fields("T", "S"), None)
            .is_err()
    );
}

#[test]
fn tech_and_paths_are_read_and_edited() {
    let p = Project::new();
    let file = section("auth");
    let edit = |tech: Option<&[&str]>, paths: Option<&[&str]>| {
        let list = |l: &[&str]| l.iter().map(|v| v.to_string()).collect();
        let fields = Fields {
            tech: tech.map(list),
            paths: paths.map(list),
            ..fields("Auth", "Signs users in.")
        };
        p.brain.update_fields(&file, &fields, None).unwrap();
    };
    // Empty lists are not added to a section that has none.
    let before = p.read("sections/auth/SECTION.md");
    edit(Some(&[]), Some(&[" "]));
    assert_eq!(p.read("sections/auth/SECTION.md"), before);

    edit(Some(&[" Argon2 ", "", "404"]), Some(&["src/auth/"]));
    p.assert_clean();
    let s = &p.brain.snapshot().unwrap().sections[0];
    assert_eq!(s.tech, ["Argon2", "404"]);
    assert_eq!(s.paths, ["src/auth/"]);
    let view = p.brain.read_file(&file).unwrap();
    assert_eq!((view.tech, view.paths), (s.tech.clone(), s.paths.clone()));

    // Without a list, or with the same one, the file keeps its own spelling.
    let text = p
        .read("sections/auth/SECTION.md")
        .replace("- Argon2\n", "- \"Argon2\" # hashing\n- 5\n");
    p.write("sections/auth/SECTION.md", &text);
    assert_eq!(p.issues(), ["auth: InvalidList"]);
    edit(None, None);
    edit(Some(&["Argon2", "404"]), Some(&["src/auth/"]));
    assert_eq!(p.read("sections/auth/SECTION.md"), text);

    edit(Some(&[]), Some(&["src/auth/", "src/token.rs"]));
    p.assert_clean();
    assert!(p.brain.snapshot().unwrap().sections[0].tech.is_empty());
}

#[test]
fn raw_saves_update_the_lists_only_when_a_field_changed() {
    let p = Project::new();
    let text = p.read("sections/db/SECTION.md");
    p.brain
        .save_file(
            &section("db"),
            &text.replace("Stores users.", "Stores all."),
            Some(&text),
        )
        .unwrap();
    assert!(p.read("BRAIN.md").contains("SECTION.md): Stores all.\n"));
    p.assert_clean();

    // A stale list is not repaired by an unrelated save.
    let stale = p.read("BRAIN.md").replace("Stores all.", "Old.");
    p.write("BRAIN.md", &stale);
    let text = p.read("sections/db/SECTION.md");
    p.brain
        .save_file(&section("db"), &(text.clone() + "\nMore.\n"), Some(&text))
        .unwrap();
    assert_eq!(p.read("BRAIN.md"), stale);
}

// ---- Generated lists ----

#[test]
fn lists_without_valid_markers_are_left_alone_until_repaired() {
    let p = Project::new();
    p.write("BRAIN.md", "# Shop");
    let auth = p
        .read("sections/auth/SECTION.md")
        .replace("<!-- brain:docs:start -->\n", "");
    p.write("sections/auth/SECTION.md", &auth);

    p.brain
        .create_section("web", "Web", "Serves pages.")
        .unwrap();
    p.brain
        .create_doc("auth", "audit", "Audit", "Logs.")
        .unwrap();
    assert_eq!(p.read("BRAIN.md"), "# Shop");
    assert_eq!(p.read("sections/auth/SECTION.md"), auth);
    assert_eq!(p.issues(), ["BRAIN: Markers", "auth: Markers"]);

    p.brain.repair_index().unwrap();
    p.brain.repair_docs("auth").unwrap();
    p.assert_clean();
    assert!(
        p.read("BRAIN.md")
            .starts_with("# Shop\n\n<!-- brain:index:start -->\n- `auth`")
    );
    let repaired = p.read("sections/auth/SECTION.md");
    assert!(repaired.starts_with(&auth.replace("<!-- brain:docs:end -->\n", "")));
    assert!(repaired.contains("- [Audit](audit.md): Logs.\n- [Tokens](tokens.md)"));
}

#[test]
fn a_missing_brain_file_is_only_created_by_repair() {
    let p = Project::new();
    fs::remove_file(p.path("BRAIN.md")).unwrap();
    p.brain
        .create_section("web", "Web", "Serves pages.")
        .unwrap();
    assert!(!p.path("BRAIN.md").exists());
    p.brain.repair_index().unwrap();
    assert!(
        p.read("BRAIN.md")
            .contains("- `web` [Web](sections/web/SECTION.md): Serves pages.\n")
    );
    p.assert_clean();
}

#[test]
fn lists_written_by_the_rules_in_the_setup_prompt_are_current() {
    let p = Project::new();
    for name in ["logger", "log2", "log", "log-rotation"] {
        p.write(
            &format!("sections/db/{name}.md"),
            "---\ntitle: \"A \\\"b\\\" [c]\"\nsummary: \"1:  x \\\\ y:\"\n---\n",
        );
    }
    let list: String = ["log", "log-rotation", "log2", "logger"]
        .map(|name| format!("- [A \"b\" \\[c\\]]({name}.md): 1: x \\ y:\n"))
        .concat();
    let text = p.read("sections/db/SECTION.md");
    p.write(
        "sections/db/SECTION.md",
        &text.replace("_No detail docs yet._\n", &list),
    );
    p.assert_clean();
}

// ---- Sections and docs ----

#[test]
fn sections_can_be_created_and_deleted() {
    let p = Project::new();
    let brain = p.read("BRAIN.md");
    p.brain
        .create_section("web", "Web: UI", "Serves pages.")
        .unwrap();
    p.assert_clean();
    assert!(p.read("sections/web/SECTION.md").ends_with(
        "---\n\n## What it does\n\n## Tech\n\n## How it works\n\n## Key files\n\n## Connections\n\n\
         <!-- brain:docs:start -->\n_No detail docs yet._\n<!-- brain:docs:end -->\n"
    ));
    assert!(matches!(
        p.brain.create_section("web", "W", "S"),
        Err(Error::AlreadyExists(_))
    ));
    assert!(p.brain.create_section("x", "", "S").is_err());
    assert!(!p.path("sections/x").exists());

    p.brain
        .save_positions(BTreeMap::from([(
            "web".into(),
            Position { x: 1.0, y: 2.0 },
        )]))
        .unwrap();
    p.brain.delete_section("web").unwrap();
    assert!(p.brain.snapshot().unwrap().positions.is_empty());
    assert_eq!(p.read("BRAIN.md"), brain);

    assert!(matches!(
        p.brain.delete_section("ghost"),
        Err(Error::NotFound(_))
    ));
}

#[test]
fn deleting_a_section_removes_every_link_to_it() {
    let p = Project::new();
    p.brain
        .create_section("web", "Web", "Serves pages.")
        .unwrap();
    let text = |links: &str| {
        p.read("sections/auth/SECTION.md")
            .replace("  - to: db\n    label: reads users\n", links)
    };
    let before = text(
        "  - to: db\n    label: reads users\n  # the site\n  - { to: web, label: \"serves\" } # keep\n  - to: db\n",
    );
    let after = text("  # the site\n  - { to: web, label: \"serves\" } # keep\n");
    p.write("sections/auth/SECTION.md", &before);
    p.brain.add_link("web", "db", None).unwrap();

    p.brain.delete_section("db").unwrap();

    assert!(!p.path("sections/db").exists());
    assert_eq!(p.read("sections/auth/SECTION.md"), after);
    p.assert_clean();
}

#[test]
fn a_section_is_not_deleted_if_a_link_to_it_would_stay() {
    let p = Project::new();
    let auth = p.read("sections/auth/SECTION.md");
    p.write(
        "sections/Bad_Name/SECTION.md",
        "---\nid: Bad_Name\ntitle: B\nsummary: S\nlinks: [{to: db}]\n---\n",
    );
    let error = p.brain.delete_section("db").unwrap_err().to_string();
    assert!(error.contains("Bad_Name"), "{error}");
    assert!(p.path("sections/db/SECTION.md").exists());
    assert_eq!(p.read("sections/auth/SECTION.md"), auth);
}

#[test]
fn ids_that_yaml_would_not_read_as_text_are_quoted() {
    let p = Project::new();
    let ids = ["404", "true", "null", "yes", "1e3", "0x1f", "2026-01-01"];
    for id in ids {
        p.brain.create_section(id, id, id).unwrap();
        p.brain.add_link("auth", id, Some(id)).unwrap();
        p.brain.create_doc("db", id, id, id).unwrap();
    }
    p.assert_clean();
    p.brain.rename_section("404", "405").unwrap();
    p.assert_clean();
}

#[test]
fn renaming_a_section_updates_everything_that_points_to_it() {
    let p = Project::new();
    p.brain
        .create_section("web", "Web", "Serves pages.")
        .unwrap();
    p.brain.add_link("web", "auth", None).unwrap();
    p.brain
        .add_link("web", "db", Some("stores: sessions"))
        .unwrap();
    p.brain
        .save_positions(BTreeMap::from([
            ("auth".into(), Position { x: 5.0, y: 6.0 }),
            ("db".into(), Position { x: 1.0, y: 2.0 }),
        ]))
        .unwrap();
    let auth = p.read("sections/auth/SECTION.md");
    let db = p.read("sections/db/SECTION.md");
    let brain = p.read("BRAIN.md");

    p.brain.rename_section("db", "storage").unwrap();

    p.assert_clean();
    assert!(!p.path("sections/db").exists());
    assert_eq!(
        p.read("sections/storage/SECTION.md"),
        db.replace("id: db", "id: storage")
    );
    assert_eq!(
        p.read("sections/auth/SECTION.md"),
        auth.replace("to: db", "to: storage")
    );
    assert_eq!(
        p.read("BRAIN.md"),
        brain.replace(
            "- `db` [Database](sections/db/SECTION.md)",
            "- `storage` [Database](sections/storage/SECTION.md)"
        )
    );
    let s = p.brain.snapshot().unwrap();
    let web = s.sections.iter().find(|s| s.id == "web").unwrap();
    assert_eq!(web.links[1].to.as_deref(), Some("storage"));
    assert_eq!(web.links[1].label.as_deref(), Some("stores: sessions"));
    assert_eq!(s.positions["storage"], Position { x: 1.0, y: 2.0 });
    assert!(!s.positions.contains_key("db"));
}

#[test]
fn a_rename_that_cannot_finish_changes_nothing() {
    let p = Project::new();
    assert!(matches!(
        p.brain.rename_section("auth", "db"),
        Err(Error::AlreadyExists(_))
    ));
    assert!(matches!(
        p.brain.rename_section("ghost", "x"),
        Err(Error::NotFound(_))
    ));
    p.assert_clean();

    p.write("sections/db/SECTION.md", "---\nid: [\n---\n");
    let auth = p.read("sections/auth/SECTION.md");
    assert!(p.brain.rename_section("db", "storage").is_err());
    assert!(p.path("sections/db").exists());
    assert_eq!(p.read("sections/auth/SECTION.md"), auth);
}

#[test]
fn docs_can_be_created_renamed_and_deleted() {
    let p = Project::new();
    let before = p.read("sections/auth/SECTION.md");
    p.brain
        .create_doc("auth", "audit", "Audit", "Logs.")
        .unwrap();
    assert!(matches!(
        p.brain.create_doc("auth", "audit", "A", "S"),
        Err(Error::AlreadyExists(_))
    ));
    assert!(p.brain.create_doc("auth", "section", "A", "S").is_err());
    assert!(matches!(
        p.brain.create_doc("ghost", "a", "A", "S"),
        Err(Error::NotFound(_))
    ));
    assert!(matches!(
        p.brain.rename_doc("auth", "audit", "tokens"),
        Err(Error::AlreadyExists(_))
    ));
    p.brain.rename_doc("auth", "audit", "audit-log").unwrap();
    p.assert_clean();
    assert!(
        p.read("sections/auth/SECTION.md")
            .contains("- [Audit](audit-log.md): Logs.\n")
    );
    p.brain.delete_doc("auth", "audit-log").unwrap();
    assert_eq!(p.read("sections/auth/SECTION.md"), before);
}

// ---- Links and layout ----

#[test]
fn links_can_be_added_relabelled_and_removed() {
    let p = Project::new();
    let db = p.read("sections/db/SECTION.md");
    p.brain.add_link("db", "auth", Some(" notifies ")).unwrap();
    assert_eq!(
        p.read("sections/db/SECTION.md"),
        db.replace(
            "users.\n---",
            "users.\nlinks:\n- to: auth\n  label: notifies\n---"
        )
    );
    assert!(matches!(
        p.brain.add_link("db", "auth", None),
        Err(Error::AlreadyExists(_))
    ));
    assert!(matches!(
        p.brain.add_link("db", "ghost", None),
        Err(Error::NotFound(_))
    ));
    assert!(p.brain.add_link("db", "db", None).is_err());

    p.brain
        .relabel_link("db", 0, Some("auth"), Some("calls"))
        .unwrap();
    assert!(p.read("sections/db/SECTION.md").contains("label: calls"));
    p.brain
        .relabel_link("db", 0, Some("auth"), Some("  "))
        .unwrap();
    assert!(!p.read("sections/db/SECTION.md").contains("label"));

    // The list changed on disk: the index now means another link.
    assert!(matches!(
        p.brain.remove_link("db", 0, Some("web")),
        Err(Error::Conflict(_))
    ));
    assert!(matches!(
        p.brain.remove_link("db", 1, Some("auth")),
        Err(Error::Conflict(_))
    ));
    p.brain.remove_link("db", 0, Some("auth")).unwrap();
    p.assert_clean();
}

#[test]
fn positions_are_merged_and_replace_a_corrupt_file() {
    let p = Project::new();
    let at = |x| Position { x, y: 0.0 };
    p.brain
        .save_positions(BTreeMap::from([("auth".into(), at(1.0))]))
        .unwrap();
    p.brain
        .save_positions(BTreeMap::from([("db".into(), at(2.0))]))
        .unwrap();
    assert_eq!(p.brain.snapshot().unwrap().positions.len(), 2);

    p.write(".layout.json", "garbage");
    p.brain.create_section("web", "Web", "S").unwrap();
    p.brain.rename_section("web", "site").unwrap();
    p.brain.delete_section("site").unwrap();
    assert_eq!(p.read(".layout.json"), "garbage");
    p.brain
        .save_positions(BTreeMap::from([("auth".into(), at(3.0))]))
        .unwrap();
    assert_eq!(p.brain.snapshot().unwrap().positions["auth"], at(3.0));
    p.assert_clean();
}
