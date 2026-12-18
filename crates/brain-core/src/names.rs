use crate::{Error, Result};

const MAX_LEN: usize = 64;
const RULES: &str = "use 1 to 64 lowercase letters and digits, separated by single hyphens";

/// Checks the naming rules shared by section ids and doc names.
pub fn is_valid(name: &str) -> bool {
    let kebab = name.split('-').all(|group| {
        !group.is_empty()
            && group
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
    });
    kebab && name.len() <= MAX_LEN && !is_windows_device(name)
}

pub fn is_valid_doc(name: &str) -> bool {
    is_valid(name) && name != "section"
}

fn is_windows_device(name: &str) -> bool {
    matches!(name, "con" | "prn" | "aux" | "nul")
        || ["com", "lpt"].iter().any(|prefix| {
            name.strip_prefix(prefix)
                .is_some_and(|n| matches!(n.as_bytes(), [b'1'..=b'9']))
        })
}

pub fn check_section(id: &str) -> Result<()> {
    if is_valid(id) {
        return Ok(());
    }
    Err(Error::InvalidName(format!(
        "\"{id}\" is not a valid section id: {RULES}"
    )))
}

pub fn check_doc(name: &str) -> Result<()> {
    if is_valid_doc(name) {
        return Ok(());
    }
    Err(Error::InvalidName(format!(
        "\"{name}\" is not a valid doc name: {RULES}"
    )))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_kebab_case() {
        for name in [
            "a", "auth", "http-api", "v2", "a-1-b", "com", "com10", "console",
        ] {
            assert!(is_valid(name), "{name}");
        }
        assert!(is_valid(&"a".repeat(64)));
    }

    #[test]
    fn rejects_everything_else() {
        for name in [
            "", "-", "-a", "a-", "a--b", "Auth", "a_b", "a b", "é", ".", "..", "../a", "a/b",
            "a\\b", "/etc", "C:", "a.md", "a\0", "con", "nul", "com1", "lpt9",
        ] {
            assert!(!is_valid(name), "{name:?}");
        }
        assert!(!is_valid(&"a".repeat(65)));
    }

    #[test]
    fn section_is_reserved_for_docs_only() {
        assert!(is_valid("section"));
        assert!(!is_valid_doc("section"));
    }
}
