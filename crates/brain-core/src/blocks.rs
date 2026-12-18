//! The generated lists in BRAIN.md and SECTION.md.

use std::ops::Range;

pub struct BlockKind {
    pub start: &'static str,
    pub end: &'static str,
    pub empty: &'static str,
}

pub const INDEX: BlockKind = BlockKind {
    start: "<!-- brain:index:start -->",
    end: "<!-- brain:index:end -->",
    empty: "_No sections yet._",
};

pub const DOCS: BlockKind = BlockKind {
    start: "<!-- brain:docs:start -->",
    end: "<!-- brain:docs:end -->",
    empty: "_No detail docs yet._",
};

/// One line of a generated list.
pub struct Entry<'a> {
    /// Shown in front of the link. Only the section index uses it.
    pub id: Option<&'a str>,
    pub title: &'a str,
    pub path: String,
    pub summary: Option<&'a str>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Markers {
    /// The byte range between the marker lines.
    Valid(Range<usize>),
    Missing,
    Broken,
}

pub fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

impl BlockKind {
    pub fn lines(&self, entries: &[Entry]) -> Vec<String> {
        if entries.is_empty() {
            return vec![self.empty.to_string()];
        }
        entries.iter().map(Entry::render).collect()
    }

    fn marker_lines<'t>(&self, text: &'t str) -> Vec<(bool, Range<usize>, &'t str)> {
        let mut found = Vec::new();
        let mut pos = 0;
        for line in text.split_inclusive('\n') {
            let range = pos..pos + line.len();
            pos = range.end;
            match line.trim() {
                l if l == self.start => found.push((true, range, line)),
                l if l == self.end => found.push((false, range, line)),
                _ => {}
            }
        }
        found
    }

    pub fn find(&self, text: &str) -> Markers {
        match self.marker_lines(text).as_slice() {
            [] => Markers::Missing,
            [(true, start, _), (false, end, _)] => Markers::Valid(start.end..end.start),
            _ => Markers::Broken,
        }
    }

    /// Whether the text between valid markers already lists `lines`.
    pub fn is_current(&self, inner: &str, lines: &[String]) -> bool {
        inner
            .lines()
            .map(str::trim_end)
            .filter(|l| !l.is_empty())
            .eq(lines.iter().map(|l| l.trim_end()))
    }

    /// Replaces the lines between valid markers. Returns `None` if the markers are not valid.
    pub fn regenerate(&self, text: &str, lines: &[String]) -> Option<String> {
        let Markers::Valid(inner) = self.find(text) else {
            return None;
        };
        let eol = line_ending(text);
        let mut out = text[..inner.start].to_string();
        for line in lines {
            out.push_str(line);
            out.push_str(eol);
        }
        out.push_str(&text[inner.end..]);
        Some(out)
    }

    /// Regenerates the block, first replacing missing or broken markers with a new pair at the end.
    pub fn repair(&self, text: &str, lines: &[String]) -> String {
        if let Some(out) = self.regenerate(text, lines) {
            return out;
        }
        let eol = line_ending(text);
        let mut out = String::new();
        let mut pos = 0;
        for (_, range, _) in self.marker_lines(text) {
            out.push_str(&text[pos..range.start]);
            pos = range.end;
        }
        out.push_str(&text[pos..]);
        if !out.is_empty() {
            if !out.ends_with('\n') {
                out.push_str(eol);
            }
            out.push_str(eol);
        }
        out.push_str(&self.render(lines, eol));
        out
    }

    /// The whole block, markers included.
    pub fn render(&self, lines: &[String], eol: &str) -> String {
        let mut out = String::new();
        for line in std::iter::once(self.start)
            .chain(lines.iter().map(String::as_str))
            .chain(std::iter::once(self.end))
        {
            out.push_str(line);
            out.push_str(eol);
        }
        out
    }
}

impl Entry<'_> {
    fn render(&self) -> String {
        let mut title = String::new();
        for c in one_line(self.title).chars() {
            if matches!(c, '\\' | '[' | ']') {
                title.push('\\');
            }
            title.push(c);
        }
        let mut line = String::from("- ");
        if let Some(id) = self.id {
            line.push_str(&format!("`{id}` "));
        }
        line.push_str(&format!("[{title}]({})", self.path));
        if let Some(summary) = self.summary {
            line.push_str(&format!(": {}", one_line(summary)));
        }
        line
    }
}

fn line_ending(text: &str) -> &'static str {
    match text.find('\n') {
        Some(i) if text[..i].ends_with('\r') => "\r\n",
        _ => "\n",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn renders_entries() {
        let entries = [
            Entry {
                id: Some("auth"),
                title: "Auth [v2] \\ x",
                path: "sections/auth/SECTION.md".into(),
                summary: Some("Signs\n  users in."),
            },
            Entry {
                id: None,
                title: "Doc",
                path: "doc.md".into(),
                summary: None,
            },
        ];
        assert_eq!(
            INDEX.lines(&entries),
            [
                "- `auth` [Auth \\[v2\\] \\\\ x](sections/auth/SECTION.md): Signs users in.",
                "- [Doc](doc.md)"
            ]
        );
        assert_eq!(DOCS.lines(&[]), ["_No detail docs yet._"]);
    }

    #[test]
    fn regenerate_touches_only_the_block() {
        let text = "# Hi  \n\ntext\n  <!-- brain:index:start -->  \nold\nold\n<!-- brain:index:end -->\ntail, no newline";
        assert_eq!(
            INDEX.regenerate(text, &lines(&["new"])).unwrap(),
            "# Hi  \n\ntext\n  <!-- brain:index:start -->  \nnew\n<!-- brain:index:end -->\ntail, no newline"
        );
    }

    #[test]
    fn regenerate_keeps_crlf_and_fills_an_empty_block() {
        let text = "a\r\n<!-- brain:index:start -->\r\n<!-- brain:index:end -->";
        assert_eq!(
            INDEX.regenerate(text, &lines(&["x", "y"])).unwrap(),
            "a\r\n<!-- brain:index:start -->\r\nx\r\ny\r\n<!-- brain:index:end -->"
        );
    }

    #[test]
    fn detects_missing_and_broken_markers() {
        let (s, e) = (INDEX.start, INDEX.end);
        assert_eq!(INDEX.find("nothing"), Markers::Missing);
        assert_eq!(
            INDEX.find(&format!("inline {s} and {e}\n")),
            Markers::Missing
        );
        assert_eq!(INDEX.find(DOCS.start), Markers::Missing);
        for text in [
            s.to_string(),
            e.to_string(),
            format!("{e}\n{s}"),
            format!("{s}\n{s}\n{e}"),
            format!("{s}\n{e}\n{s}\n{e}"),
        ] {
            assert_eq!(INDEX.find(&text), Markers::Broken, "{text}");
            assert!(INDEX.regenerate(&text, &lines(&["x"])).is_none());
        }
    }

    #[test]
    fn repair_appends_when_missing() {
        let block = "<!-- brain:docs:start -->\nx\n<!-- brain:docs:end -->\n";
        assert_eq!(
            DOCS.repair("body", &lines(&["x"])),
            format!("body\n\n{block}")
        );
        assert_eq!(DOCS.repair("", &lines(&["x"])), block);
    }

    #[test]
    fn repair_of_broken_markers_removes_only_marker_lines() {
        let text = format!("a\n{e}\nb\n{s}\nc\n", e = INDEX.end, s = INDEX.start);
        let repaired = INDEX.repair(&text, &lines(&["x"]));
        assert_eq!(
            repaired,
            format!("a\nb\nc\n\n{}\nx\n{}\n", INDEX.start, INDEX.end)
        );
        assert!(matches!(INDEX.find(&repaired), Markers::Valid(_)));
    }

    #[test]
    fn current_ignores_blank_lines_and_trailing_space() {
        assert!(INDEX.is_current("\r\n- a  \r\n\r\n- b\r\n", &lines(&["- a", "- b"])));
        assert!(!INDEX.is_current("- b\n- a\n", &lines(&["- a", "- b"])));
    }
}
