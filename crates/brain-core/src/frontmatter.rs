//! Splits files into frontmatter and body, and edits the frontmatter in place.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::str::FromStr;

use serde_json::{Map, Value, json};
use yaml_edit::{Document, Sequence};

use crate::{Error, Result};

pub struct Parts<'a> {
    /// The opening line, with a byte order mark if there is one.
    pub open: &'a str,
    pub yaml: &'a str,
    /// The closing line.
    pub close: &'a str,
    pub body: &'a str,
}

pub fn split(text: &str) -> Option<Parts<'_>> {
    let bom = if text.starts_with('\u{feff}') { 3 } else { 0 };
    let first_len = text[bom..].split_inclusive('\n').next()?.len();
    let open_end = bom + first_len;
    if text[bom..open_end].trim_end() != "---" {
        return None;
    }
    let mut pos = open_end;
    for line in text[open_end..].split_inclusive('\n') {
        let end = pos + line.len();
        if line.trim_end() == "---" {
            return Some(Parts {
                open: &text[..open_end],
                yaml: &text[open_end..pos],
                close: &text[pos..end],
                body: &text[end..],
            });
        }
        pos = end;
    }
    None
}

/// The Markdown body of a file: everything after the frontmatter, or the whole text without one.
pub fn body_of(text: &str) -> &str {
    split(text).map_or(text, |parts| parts.body)
}

/// Parses the frontmatter of a file into a JSON object, or explains why it can't be.
pub fn parse(text: &str) -> std::result::Result<Map<String, Value>, String> {
    let Some(parts) = split(text) else {
        return Err("The file does not start with frontmatter between two --- lines".into());
    };
    parse_yaml(parts.yaml)
}

fn parse_yaml(yaml: &str) -> std::result::Result<Map<String, Value>, String> {
    if yaml
        .lines()
        .all(|l| l.trim().is_empty() || l.trim_start().starts_with('#'))
    {
        return Ok(Map::new());
    }
    // The extra line stands for the opening ---, so that errors count lines like an editor does.
    let options = serde_saphyr::options! { with_snippet: false };
    match serde_saphyr::from_str_with_options::<Value>(&format!("\n{yaml}"), options) {
        Ok(Value::Object(map)) => Ok(map),
        Ok(_) => Err("The frontmatter is not a list of key: value pairs".into()),
        Err(e) => Err(format!("The frontmatter is not valid YAML: {e}")),
    }
}

/// A change to one part of the frontmatter.
#[derive(Debug, Clone)]
pub enum Edit {
    Set(&'static str, String),
    SetList(&'static str, Vec<String>),
    AddLink { to: String, label: Option<String> },
    SetLinkTarget(usize, String),
    SetLinkLabel(usize, Option<String>),
    RemoveLink(usize),
}

/// Applies `edits` to the frontmatter of `text` and leaves every other part of the file as it is.
///
/// The result is parsed again and compared with the intended outcome, so a YAML construct the editor
/// can't handle leads to an error and never to a damaged file.
pub fn edit(text: &str, edits: &[Edit]) -> Result<String> {
    let parts = split(text).ok_or_else(|| {
        Error::Invalid("The file has no frontmatter. Add it in the editor.".into())
    })?;
    let mut yaml = parts.yaml.to_string();
    for edit in edits {
        let before = parse_yaml(&yaml).map_err(Error::Invalid)?;
        let mut expected = before.clone();
        apply_to_value(&mut expected, edit)?;

        // The editor panics on nothing we know of, but a panic must not take the app down.
        let edited = catch_unwind(AssertUnwindSafe(|| apply_to_yaml(&yaml, edit, &before)))
            .ok()
            .flatten()
            .filter(|out| parse_yaml(out).is_ok_and(|after| after == expected))
            .filter(|out| split(&format!("---\n{out}---\n")).is_some_and(|p| p.yaml == out));
        yaml = edited.ok_or_else(|| {
            Error::Invalid(
                "This frontmatter can't be changed without risking its other content. \
                 Change it in the editor."
                    .into(),
            )
        })?;
    }
    Ok([parts.open, &yaml, parts.close, parts.body].concat())
}

fn link_value(to: &str, label: Option<&str>) -> Value {
    match label {
        Some(label) => json!({ "to": to, "label": label }),
        None => json!({ "to": to }),
    }
}

fn apply_to_value(map: &mut Map<String, Value>, edit: &Edit) -> Result<()> {
    let bad_links = || Error::Invalid("links is not a list. Fix it in the editor.".to_string());
    let gone = || Error::Invalid("This link no longer exists".to_string());

    if let Edit::Set(key, value) = edit {
        map.insert(key.to_string(), json!(value));
        return Ok(());
    }
    if let Edit::SetList(key, values) = edit {
        map.insert(key.to_string(), json!(values));
        return Ok(());
    }
    if let Edit::AddLink { to, label } = edit {
        let links = map.entry("links").or_insert(Value::Null);
        if links.is_null() {
            *links = json!([]);
        }
        let list = links.as_array_mut().ok_or_else(bad_links)?;
        list.push(link_value(to, label.as_deref()));
        return Ok(());
    }

    let list = map
        .get_mut("links")
        .and_then(Value::as_array_mut)
        .ok_or_else(bad_links)?;
    if let Edit::RemoveLink(i) = edit {
        if *i >= list.len() {
            return Err(gone());
        }
        list.remove(*i);
        return Ok(());
    }
    let (i, key, value) = match edit {
        Edit::SetLinkTarget(i, to) => (*i, "to", Some(to)),
        Edit::SetLinkLabel(i, label) => (*i, "label", label.as_ref()),
        Edit::Set(..) | Edit::SetList(..) | Edit::AddLink { .. } | Edit::RemoveLink(_) => {
            unreachable!()
        }
    };
    let link = list
        .get_mut(i)
        .ok_or_else(gone)?
        .as_object_mut()
        .ok_or_else(|| Error::Invalid("This link is not a to/label pair".into()))?;
    match value {
        Some(value) => link.insert(key.into(), json!(value)),
        None => link.remove(key),
    };
    Ok(())
}

/// `before` is the parsed form of `yaml`.
fn apply_to_yaml(yaml: &str, edit: &Edit, before: &Map<String, Value>) -> Option<String> {
    if before.is_empty() {
        // Nothing but blank lines and comments: there is no mapping to edit, so start one below.
        let seed = match edit {
            Edit::Set(key, _) | Edit::SetList(key, _) => format!("{key}: x\n"),
            _ => "links:\n".to_string(),
        };
        let parsed = parse_yaml(&seed).ok()?;
        return Some(format!("{yaml}{}", apply_to_yaml(&seed, edit, &parsed)?));
    }
    let doc = Document::from_str(yaml).ok()?;
    let map = doc.as_mapping()?;
    let link = |i: usize| map.get_sequence("links")?.get(i)?.as_mapping().cloned();
    match edit {
        Edit::Set(key, value) => map.set(*key, value.as_str()),
        Edit::SetList(key, values) => {
            let old = before.get(*key).and_then(Value::as_array);
            match (old, map.get_sequence(*key)) {
                (Some(old), Some(list)) => set_items(&list, old, values),
                _ => {
                    let list = Sequence::new_pending_block();
                    set_items(&list, &[], values);
                    map.set(*key, list);
                }
            }
        }
        Edit::AddLink { to, label } => {
            let item = Document::from_str("to: x\n").ok()?;
            let item = item.as_mapping()?;
            item.set("to", to.as_str());
            if let Some(label) = label {
                item.set("label", label.as_str());
            }
            match map.get_sequence("links") {
                Some(links) => links.push(item),
                None => {
                    let list = Document::from_str(&format!(
                        "- {}",
                        item.to_string().trim_end().replace('\n', "\n  ")
                    ))
                    .ok()?;
                    map.set("links", list.as_sequence()?);
                }
            }
        }
        Edit::SetLinkTarget(i, to) => link(*i)?.set("to", to.as_str()),
        Edit::SetLinkLabel(i, Some(label)) => link(*i)?.set("label", label.as_str()),
        Edit::SetLinkLabel(i, None) => {
            link(*i)?.remove("label");
        }
        Edit::RemoveLink(i) => {
            map.get_sequence("links")?.remove(*i)?;
        }
    }
    Some(doc.to_string())
}

/// Replaces only the entries between the first and the last difference, so that the others keep their
/// quotes and comments.
fn set_items(list: &Sequence, old: &[Value], new: &[String]) {
    let start = old.iter().zip(new).take_while(|(a, b)| a == b).count();
    let (old, new) = (&old[start..], &new[start..]);
    let same_end = old.iter().rev().zip(new.iter().rev());
    let end = same_end.take_while(|(a, b)| a == b).count();
    for (i, value) in new[..new.len() - end].iter().enumerate() {
        list.insert(start + i, value.as_str());
    }
    // After the new ones are in: a list that is empty in between would lose its style.
    for _ in end..old.len() {
        list.remove(start + new.len() - end);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FULL: &str = "---\n# top\nid: auth\ntitle: Auth   # inline\nowner: team-a\nsummary: >\n  Folded\n  text.\nlinks:\n  - to: db\n    label: reads\n  # keep me\n  - { to: api, label: \"x\", weight: 3 }\nzeta: [1,  2]\n---\n\n# Body  \n* odd   spacing\n---\ntitle: not frontmatter";

    fn add(to: &str, label: Option<&str>) -> Edit {
        Edit::AddLink {
            to: to.into(),
            label: label.map(Into::into),
        }
    }

    #[test]
    fn splits_frontmatter_and_body() {
        let p = split("---\na: 1\n---\nbody\n").unwrap();
        assert_eq!(
            (p.open, p.yaml, p.close, p.body),
            ("---\n", "a: 1\n", "---\n", "body\n")
        );
        let p = split("\u{feff}--- \r\na: 1\r\n---").unwrap();
        assert_eq!((p.yaml, p.close, p.body), ("a: 1\r\n", "---", ""));
        assert_eq!(split("---\n---\n").unwrap().yaml, "");
        for text in [
            "",
            "# hi\n",
            "---",
            "---\na: 1\n",
            "\n---\na: 1\n---\n",
            "----\n---\n",
        ] {
            assert!(split(text).is_none(), "{text:?}");
        }
    }

    #[test]
    fn body_without_frontmatter_is_the_whole_text() {
        assert_eq!(body_of("# hi"), "# hi");
        assert_eq!(body_of("---\na: 1\n---\nb"), "b");
    }

    #[test]
    fn parse_reports_malformed_yaml_without_panicking() {
        for yaml in [
            "a: [",
            "a: 1\na: 2",
            "- x",
            "just text",
            "a: b: c",
            "&a",
            "*a",
            "{",
            "? ",
        ] {
            assert!(parse(&format!("---\n{yaml}\n---\n")).is_err(), "{yaml:?}");
        }
        assert!(parse("---\n# only a comment\n\n---\n").unwrap().is_empty());
    }

    #[test]
    fn yaml_errors_are_short_and_count_lines_from_the_top_of_the_file() {
        let error = parse("---\nid: a\ntitle: [oops\n---\n").unwrap_err();
        assert!(error.contains("line 3"), "{error}");
        assert!(!error.contains('\n'), "{error}");
    }

    #[test]
    fn no_edits_is_byte_identical() {
        assert_eq!(edit(FULL, &[]).unwrap(), FULL);
    }

    #[test]
    fn setting_a_field_changes_only_that_value() {
        let out = edit(FULL, &[Edit::Set("title", "New: \"t\" # x".into())]).unwrap();
        assert_eq!(
            out,
            FULL.replace("title: Auth  ", "title: 'New: \"t\" # x'  ")
        );
        let out = edit(FULL, &[Edit::Set("summary", "Short.".into())]).unwrap();
        assert_eq!(out, FULL.replace(">\n  Folded\n  text.", "Short."));
    }

    #[test]
    fn awkward_strings_survive() {
        for value in [
            "true",
            "123",
            "null",
            "~",
            "- x",
            "a: b",
            "'q'",
            "# h",
            "@x",
            "é 🎉",
            "2026-01-01",
            "---",
            "{a}",
            "a\\b\"c",
        ] {
            let out = edit(FULL, &[Edit::Set("title", value.into())]).unwrap();
            assert_eq!(parse(&out).unwrap()["title"], value);
        }
    }

    #[test]
    fn missing_fields_are_added() {
        let out = edit("---\nid: a\n---\nb", &[Edit::Set("title", "T".into())]).unwrap();
        assert_eq!(out, "---\nid: a\ntitle: T\n---\nb");
        let out = edit("---\n# c\n---\n", &[Edit::Set("title", "T".into())]).unwrap();
        assert_eq!(out, "---\n# c\ntitle: T\n---\n");
        assert!(edit("no frontmatter", &[Edit::Set("title", "T".into())]).is_err());
    }

    #[test]
    fn links_are_edited_in_place() {
        let out = edit(FULL, &[Edit::SetLinkLabel(0, Some("writes".into()))]).unwrap();
        assert_eq!(out, FULL.replace("label: reads", "label: writes"));
        let out = edit(FULL, &[Edit::SetLinkLabel(0, None)]).unwrap();
        assert_eq!(out, FULL.replace("    label: reads\n", ""));
        let out = edit(FULL, &[Edit::SetLinkTarget(1, "web".into())]).unwrap();
        assert_eq!(out, FULL.replace("to: api", "to: web"));
        let out = edit(FULL, &[Edit::RemoveLink(0)]).unwrap();
        assert_eq!(out, FULL.replace("  - to: db\n    label: reads\n", ""));
        let out = edit(FULL, &[add("web", Some("calls: it"))]).unwrap();
        assert_eq!(
            out,
            FULL.replace(
                "weight: 3 }\n",
                "weight: 3 }\n  - to: web\n    label: 'calls: it'\n"
            )
        );
    }

    #[test]
    fn links_can_be_added_to_any_starting_point() {
        for links in [
            "",
            "links:\n",
            "links: []\n",
            "links: ~\n",
            "links: [{to: x}]\n",
            "links:\n- to: x\n",
        ] {
            for eol in ["\n", "\r\n"] {
                let text = format!("---\nid: a\n{links}z: 1\n---\nbody\n").replace('\n', eol);
                let out = edit(&text, &[add("db", Some("l")), add("api", None)]).unwrap();
                let map = parse(&out).unwrap();
                let list = map["links"].as_array().unwrap();
                assert_eq!(
                    list[list.len() - 2..],
                    [json!({"to":"db","label":"l"}), json!({"to":"api"})]
                );
                assert_eq!(map["z"], 1);
                assert!(out.ends_with(&format!("---{eol}body{eol}")));
                if eol == "\r\n" {
                    assert_eq!(
                        out.matches('\n').count(),
                        out.matches("\r\n").count(),
                        "{out:?}"
                    );
                }
            }
        }
    }

    fn set_list(values: &[&str]) -> Edit {
        Edit::SetList("tech", values.iter().map(|v| v.to_string()).collect())
    }

    #[test]
    fn lists_can_be_set_from_any_starting_point() {
        let awkward = [
            "404",
            "true",
            "null",
            "*.md",
            "@scope/pkg",
            "a: b",
            "[x]",
            "# h",
            "- x",
            "C#",
            "a, b",
            "it's \"q\"",
        ];
        for tech in [
            "",
            "tech:\n",
            "tech: ~\n",
            "tech: []\n",
            "tech: [a, \"b\"]\n",
            "tech: text\n",
            "tech: [1, {a: b}]\n",
            "tech:\n- a\n- b\n",
            "tech:\n  - a # x\n\n  # y\n  - b\n",
        ] {
            for eol in ["\n", "\r\n"] {
                for values in [&awkward[..], &["b"], &["a", "new", "b"], &[]] {
                    let text =
                        format!("---\nid: a\n{tech}z: 1 # keep\n---\nbody\n").replace('\n', eol);
                    let out = edit(&text, &[set_list(values)]).unwrap();
                    let map = parse(&out).unwrap();
                    assert_eq!(map["tech"], json!(values));
                    assert!(out.contains(&format!("z: 1 # keep{eol}")), "{out:?}");
                    assert!(out.ends_with(&format!("---{eol}body{eol}")));
                    if eol == "\r\n" {
                        assert_eq!(
                            out.matches('\n').count(),
                            out.matches("\r\n").count(),
                            "{out:?}"
                        );
                    }
                }
            }
        }
        let out = edit("---\n# c\n---\n", &[set_list(&["a", "b"])]).unwrap();
        assert_eq!(out, "---\n# c\ntech:\n  - a\n  - b\n---\n");
    }

    #[test]
    fn list_entries_that_stay_are_not_rewritten() {
        let text =
            "---\ntech:\n  - 'A'   # first\n  # about b\n  - \"B\"\n  - \"C\" # last\nz: 1\n---\n";
        let out = edit(text, &[set_list(&["A", "B", "B2", "C"])]).unwrap();
        assert_eq!(out, text.replace("  - \"C\"", "  - B2\n  - \"C\""));
        let out = edit(text, &[set_list(&["A", "B"])]).unwrap();
        assert_eq!(out, text.replace("  - \"C\" # last\n", ""));
        let out = edit(text, &[set_list(&["A", "B", "C"])]).unwrap();
        assert_eq!(out, text);
    }

    #[test]
    fn removing_the_last_link_leaves_an_empty_list() {
        let out = edit(
            "---\nlinks:\n  - to: a\nz: 1\n---\n",
            &[Edit::RemoveLink(0)],
        )
        .unwrap();
        assert_eq!(out, "---\nlinks: []\nz: 1\n---\n");
    }

    #[test]
    fn impossible_link_edits_are_errors() {
        assert!(edit(FULL, &[Edit::RemoveLink(9)]).is_err());
        assert!(edit("---\nlinks: nope\n---\n", &[add("a", None)]).is_err());
        assert!(edit("---\nlinks: [db]\n---\n", &[Edit::SetLinkLabel(0, None)]).is_err());
        assert!(edit("---\na: [\n---\n", &[Edit::Set("title", "T".into())]).is_err());
    }
}
