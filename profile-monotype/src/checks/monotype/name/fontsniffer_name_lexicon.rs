//
// fontsniffer_name_lexicon.rs
//
// Copyright © 2026 Monotype Imaging, Inc. All rights reserved
//
//! Monotype naming keywords aligned with `fonttoolkit/cli/FontSniffer.py`.
//!
//! Regenerate: `python profile-monotype/scripts/extract_fontsniffer_name_lexicon.py`

use std::sync::LazyLock;

use serde_json::Value;

const LEXICON_JSON: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/data/fontsniffer_name_lexicon.json"
));

#[derive(Debug, Clone)]
#[allow(dead_code)] // consumed by upcoming style_name_conventions (clearance 68–71)
pub struct FontSnifferNameLexicon {
    pub width_names_all: Vec<String>,
    /// `weightNames` keys only (width-before-weight check in FontSniffer).
    pub weight_names_canonical: Vec<String>,
    pub weight_names_all: Vec<String>,
    pub weight_width_names_all: Vec<String>,
    pub style_additions_all: Vec<String>,
}

impl FontSnifferNameLexicon {
    pub fn load() -> Self {
        static LEXICON: LazyLock<FontSnifferNameLexicon> =
            LazyLock::new(|| parse_lexicon(LEXICON_JSON).expect("fontsniffer_name_lexicon.json"));
        LEXICON.clone()
    }

    /// Width tokens to reject when `usWidthClass == 5`, matching FontSniffer space-split check.
    pub fn width_token_is_width_name(&self, token: &str) -> bool {
        self.width_names_all
            .iter()
            .any(|w| w.eq_ignore_ascii_case(token))
    }
}

fn parse_lexicon(json: &str) -> Result<FontSnifferNameLexicon, String> {
    let root: Value = serde_json::from_str(json).map_err(|e| e.to_string())?;
    Ok(FontSnifferNameLexicon {
        width_names_all: string_array(&root, "width_names_all")?,
        weight_names_canonical: string_array(&root, "weight_names_canonical")?,
        weight_names_all: string_array(&root, "weight_names_all")?,
        weight_width_names_all: string_array(&root, "weight_width_names_all")?,
        style_additions_all: string_array(&root, "style_additions_all")?,
    })
}

fn string_array(root: &Value, key: &str) -> Result<Vec<String>, String> {
    root.get(key)
        .and_then(|v| v.as_array())
        .ok_or_else(|| format!("missing or invalid array '{key}'"))?
        .iter()
        .map(|v| {
            v.as_str()
                .map(|s| s.to_string())
                .ok_or_else(|| format!("non-string in '{key}'"))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::FontSnifferNameLexicon;

    #[test]
    fn lexicon_matches_fontsniffer_width_vocabulary() {
        let lex = FontSnifferNameLexicon::load();
        assert!(lex.width_names_all.len() >= 35);
        assert!(lex.width_token_is_width_name("Condensed"));
        assert!(lex.width_token_is_width_name("cn"));
        assert!(!lex.width_token_is_width_name("Helvetica"));
        assert!(lex.weight_names_canonical.contains(&"Bold".to_string()));
    }

    #[test]
    fn documents_extra_compressed_fontsniffer_quirk() {
        let lex = FontSnifferNameLexicon::load();
        assert!(
            lex.width_names_all.iter().any(|w| w == "ExtraCompXCompXCm"),
            "FontSniffer concatenates ExtraCompressed abbrevs (missing commas in widthNames)"
        );
    }
}
