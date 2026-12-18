//! `.layout.json`: where the app keeps node positions.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

const VERSION: u32 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Position {
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Layout {
    version: u32,
    pub positions: BTreeMap<String, Position>,
}

impl Default for Layout {
    fn default() -> Self {
        Layout {
            version: VERSION,
            positions: BTreeMap::new(),
        }
    }
}

impl Layout {
    pub fn parse(text: &str) -> Result<Self, String> {
        let layout: Layout = serde_json::from_str(text).map_err(|e| e.to_string())?;
        if layout.version != VERSION {
            return Err(format!("version {} is not supported", layout.version));
        }
        Ok(layout)
    }

    pub fn render(&self) -> String {
        let mut text = serde_json::to_string_pretty(self).expect("a layout is always valid JSON");
        text.push('\n');
        text
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips() {
        let mut layout = Layout::default();
        layout
            .positions
            .insert("auth".into(), Position { x: 1.5, y: -2.0 });
        let parsed = Layout::parse(&layout.render()).unwrap();
        assert_eq!(parsed.positions, layout.positions);
    }

    #[test]
    fn rejects_other_shapes() {
        for text in [
            "",
            "{",
            "[]",
            r#"{"version":2,"positions":{}}"#,
            r#"{"version":1}"#,
        ] {
            assert!(Layout::parse(text).is_err(), "{text}");
        }
    }
}
