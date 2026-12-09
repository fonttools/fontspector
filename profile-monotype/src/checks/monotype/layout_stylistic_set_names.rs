//
// layout_stylistic_set_names.rs
//
// Copyright © 2026 Monotype Imaging, Inc. All rights reserved
//
//! Stylistic-set friendly names (clearance IDs 206, 207).
//! List and logic aligned with `fonttoolkit/cli/FontSniffer.py` (`check_OTFeatures`)
//! and `fonttoolkit/data/stylistic_set_names.py` (`friendlyStylisticSetNamesMT`).

use std::collections::HashSet;

use fontspector_checkapi::{prelude::*, skip, testfont, FileTypeConvert, TestFont};
use skrifa::raw::{tables::layout::FeatureParams, TableProvider};
use skrifa::GlyphNames;

/// FontSniffer `friendlyStylisticSetNamesMT`.
const FRIENDLY_STYLISTIC_SET_NAMES_MT: &[&str] = &[
    "7 with Crossbar",
    "a without Tail",
    "A, AE, H, J and U with Spurs",
    "All Alternates",
    "All Historical Forms",
    "1 without Serif",
    "Alternate 2 and Sterling",
    "Alternate 3",
    "Alternate 6 and 9",
    "Alternate 7 with Crossbar",
    "Alternate a",
    "Alternate A and Lowercase L",
    "Alternate AE",
    "Alternate ae",
    "Alternate Ampersand",
    "Alternate Ampersand, b, g, h, k, l, v, w, y and z",
    "Alternate At Sign",
    "Alternate At Sign with Capital A",
    "Alternate At Sign with Double-Story a",
    "Alternate At Sign with One-Story a",
    "Alternate b",
    "Alternate Cedilla",
    "Alternate Comma Van Krimpen Style",
    "Alternate D",
    "Alternate e",
    "Alternate Encircled Plus",
    "Alternate Eszett",
    "Alternate Eszett and eszett",
    "Alternate Euro",
    "Alternate G",
    "Alternate g",
    "Alternate German Umlauts",
    "Alternate J",
    "Alternate J without Top Serif",
    "Alternate k",
    "Alternate Lowercase L",
    "Alternate Lowercase L with Stroke",
    "Alternate Lowercase L without Tail",
    "Alternate Lowercase Lslash",
    "Alternate M",
    "Alternate Oldstyle Figures",
    "Alternate p",
    "Alternate P and Thorn",
    "Alternate pi",
    "Alternate q",
    "Alternate Q with Short Tail",
    "Alternate R",
    "Alternate Registered Sign",
    "Alternate Rotated Floral Heart Bullet",
    "Alternate s",
    "Alternate Section Sign",
    "Alternate Sterling",
    "Alternate Straight Lowercase L",
    "Alternate Swash Capitals",
    "Alternate t",
    "Alternate t with short Tail",
    "Alternate Up and Down Triangular Arrows",
    "Alternate Uppercase i",
    "Alternate w",
    "Alternate z",
    "Arabic Almond Shape Final Heh",
    "Arabic Connected Alef-Lam Initials",
    "Arabic Connecting kaf",
    "Arabic Raised to Baseline Yeh Tail Isolated and Final",
    "Arabic Round Vertical Loop Medial Heh",
    "Arabic Sharp Vertical Loop Medial Heh",
    "Arabic Tall Middle Tooth",
    "Arabic Tall tail Beh Isolated and Final",
    "Arabic Two Kashidas Extension",
    "Armenian Alternate ja, cheh and keh",
    "Armenian Modern Ra",
    "Art Deco Alternates",
    "Art Deco Forms",
    "b, d, f, h, k, l, thorn and f-ligatures",
    "Black Encircled Numbers",
    "Black Squared Figures",
    "Blackheaded Arrows",
    "Blunt Apex",
    "Bowled k",
    "Bulgarian Form",
    "Cap-Height Registered Sign",
    "Capital Figures and Currencies",
    "Classical Forms",
    "Classical k",
    "Connected Forms",
    "Cursive e and f",
    "Cyrillic Alternate be",
    "Cyrillic Alternate el and lje",
    "Cyrillic Alternate Te and te",
    "Cyrillic Straight Stems",
    "Cyrillic to Latin Transliteration",
    "Cyrillic Traditional Alternates",
    "Dal-Yeh Match",
    "Diamond Dots and Punctuation",
    "Dotted Arrows",
    "Dotted Less and Equal Sign",
    "Double Hyphen",
    "Dutch Forms",
    "Encircled Numbers",
    "Encirled Arrows",
    "English Forms",
    "Filled XOR",
    "Floating Aring",
    "G with Tail",
    "Georgian Uppercase",
    "German Forms",
    "German Historical Forms",
    "Greek Alternate beta, gamma and theta",
    "Greek Alternate Xi",
    "Greek Alternates",
    "Greek Current Omega",
    "Greek Traditional Alternates",
    "Greek Traditional Tonos",
    "Greek ypogegrammeni to prosgegrammeni",
    "Heavy Rounded Comma Quotation Mark",
    "Hebrew Alternate samekh and ayin",
    "High Waist Forms",
    "Higher Crossbar A, B, E, F, G, H, P, R and AE",
    "Historical 2",
    "Historical Ampersand Sign",
    "Historical Dots",
    "Historical e",
    "Historical eszett",
    "Historical f",
    "Historical G",
    "Historical Q",
    "Historical U",
    "Historical W",
    "Historical Y",
    "Hooked Lowercase L",
    "Huge Arrows",
    "Isolated Uppercase i with Serifs",
    "Italic Math Symbols",
    "J with Descender",
    "Kaf zinadi",
    "Large Punctuation",
    "Latin to Cyrillic Transliteration",
    "Legibility Uppercase i, lowercase L and 1",
    "Long Final Swash Lowercase",
    "Low Bar on t",
    "Low Waist Forms",
    "Lower Crossbar A, B, E, F, G, H, P, R and AE",
    "Modern Ampersand",
    "More Humanistic Forms",
    "Black Encircled Arrows and Others",
    "Non-Stenciled Alternates",
    "North African Style of Armenian Feh and Qaf",
    "Oldstyle 4 with Descender",
    "Oldstyle Symbols",
    "One Kashida Extension",
    "One-Story a",
    "One-Story a and g",
    "One-Story g",
    "Outlined Triangle",
    "Overlap Swash",
    "Petite Caps",
    "Petite Caps from Capitals",
    "Q with Connected Swashed Tail",
    "Q with Long Tail",
    "Q with Swashed Tail",
    "q with Tail",
    "Q with Vertical Tail",
    "Roman Numerals",
    "Rounded 3",
    "Rounded C, G, Cyrillic Es, E and E Reversed",
    "Round Counters",
    "Round Dots and Accents",
    "Rounded e",
    "Round Punctuation and Accents",
    "Rounded G",
    "Scandinavian Forms",
    "Serbian Form",
    "Seriffed Uppercase i",
    "Short Final Swash Lowercases",
    "Simplified u",
    "Single-Story a",
    "Single-Story g",
    "Slashed Zero, Serifed 1, Curved 6, 9 and crossbar 7",
    "Small Triangles",
    "Square Dots and Accents",
    "Square Dots and Accents",
    "Square Letters",
    "Square Punctuation and Dots",
    "Squared Figures",
    "Stacked Fractions",
    "Stencil Alternates",
    "Stencil B, K, P, R, and k",
    "Straight Descenders",
    "Straight One-Story a",
    "Straight t",
    "Straight Tail Beh Isolated and Final",
    "Straight Top Jeem All Forms",
    "Straight Top Sad and Taa All Forms",
    "Straight-Descender y",
    "Straight-Legged R",
    "Sub-Baseline Medial Heh",
    "Swash",
    "Swash Capital",
    "Swash Capital with Short Final Swash",
    "Swash J, Q and W",
    "Swash Ampersand",
    "Tabular Arrows",
    "Tabular Punctuation",
    "Titling Accents",
    "Titling Capital Diacritics",
    "Titling German Umlauts",
    "Titling U Umlaut",
    "Traditional AA Ligatures",
    "Traditional AI Ligatures",
    "Traditional Uppercase i i Ligatures",
    "Traditional Uppercase i Ligatures",
    "Turkish Forms",
    "Two-Story a",
    "Two-Story g",
    "u with Bar",
    "Uppercase I with Serifs",
    "W as Double V",
    "z with Crossbar",
    "z with Short Beginning Swash",
    "z with Short Final Swash",
];

fn default_opentype_stylistic_set_label(tag: &str) -> Option<String> {
    let rest = tag.strip_prefix("ss")?;
    let index: u32 = rest.parse().ok()?;
    if (1..=20).contains(&index) {
        Some(format!("Stylistic Set {index}"))
    } else {
        None
    }
}

fn canonical_mt_name(name: &str) -> Option<&'static str> {
    FRIENDLY_STYLISTIC_SET_NAMES_MT
        .iter()
        .find(|entry| entry.eq_ignore_ascii_case(name))
        .copied()
}

fn stylistic_set_friendly_name(font: &TestFont<'_>, ui_name_id: skrifa::string::StringId) -> Option<String> {
    font.get_best_name(&[ui_name_id])
}

fn glyph_name_sets(font: &TestFont<'_>) -> Result<(HashSet<String>, HashSet<String>), FontspectorError> {
    let mut exact = HashSet::new();
    let mut lower = HashSet::new();
    for (_, name) in GlyphNames::new(&font.font()).iter() {
        if name.is_synthesized() {
            continue;
        }
        let s = name.as_str().to_string();
        lower.insert(s.to_lowercase());
        exact.insert(s);
    }
    Ok((exact, lower))
}

fn glyph_name_exists(exact: &HashSet<String>, lower: &HashSet<String>, candidate: &str) -> bool {
    exact.contains(candidate) || lower.contains(&candidate.to_lowercase())
}

fn references_alternate_or_rounded(name: &str) -> bool {
    name.contains("Alternate")
        || name.contains("Alternative")
        || name.contains("Rounded")
        || name.contains("Round")
}

fn alternate_glyph_name_list(glyph_names: &HashSet<String>) -> Vec<String> {
    let mut list = Vec::new();
    for g in glyph_names {
        list.push(format!("Alternate {g}"));
        list.push(format!("Rounded {g}"));
    }
    for n in 0..=20 {
        list.push(format!("Alternate {n}"));
        list.push(format!("Rounded {n}"));
    }
    list
}

fn missing_glyph_refs_in_alternate_name(
    feature_name: &str,
    exact: &HashSet<String>,
    lower: &HashSet<String>,
) -> Vec<String> {
    let upper = feature_name.to_uppercase();
    let compound = feature_name.contains(" and")
        || feature_name.contains(',')
        || feature_name.contains(';')
        || feature_name.contains('+')
        || upper.contains("WITH BAR");

    let mut missing = Vec::new();
    if compound {
        let mut normalized = feature_name.to_string();
        for from in [
            "Alternate",
            "Alternative",
            "Rounded",
            "Round",
        ] {
            normalized = normalized.replace(from, "");
        }
        for sep in [',', ';', '+'] {
            normalized = normalized.replace(sep, "##");
        }
        normalized = normalized.replace(" and", "##");
        for part in normalized.split("##") {
            let cleaned = part
                .replace("with Bar", "")
                .replace("with bar", "")
                .replace(' ', "");
            if cleaned.is_empty() {
                continue;
            }
            if !glyph_name_exists(exact, lower, &cleaned)
                && !glyph_name_exists(exact, lower, part.trim())
            {
                missing.push(part.trim().to_string());
            }
        }
    } else if feature_name.contains(' ') {
        for name_part in feature_name.split(' ') {
            if name_part.contains("Alternate")
                || name_part.contains("Alternative")
                || name_part.contains("Round")
            {
                continue;
            }
            if glyph_name_exists(exact, lower, name_part) {
                continue;
            }
            missing.push(name_part.to_string());
        }
    } else {
        missing.push(feature_name.to_string());
    }
    missing.retain(|s| !s.is_empty());
    missing
}

fn evaluate_stylistic_set(
    tag: &str,
    feature_name: &str,
    exact: &HashSet<String>,
    lower: &HashSet<String>,
) -> Vec<Status> {
    let mut out = Vec::new();
    if let Some(canonical) = canonical_mt_name(feature_name) {
        if feature_name != canonical {
            out.push(Status::warn(
                "nonstandard-stylistic-set-name",
                &format!(
                    "Stylistic set {tag} name '{feature_name}' is not in the Monotype standard list."
                ),
            ));
        }
        return out;
    }

    if !references_alternate_or_rounded(feature_name) {
        out.push(Status::warn(
            "nonstandard-stylistic-set-name",
            &format!(
                "Stylistic set {tag} name '{feature_name}' is not in the Monotype standard list."
            ),
        ));
        return out;
    }

    let alternates = alternate_glyph_name_list(exact);
    if alternates.iter().any(|entry| entry == feature_name) {
        return out;
    }

    let missing = missing_glyph_refs_in_alternate_name(feature_name, exact, lower);
    if missing.is_empty() {
        return out;
    }
    out.push(Status::warn(
        "stylistic-set-name-glyphs-missing",
        &format!(
            "Stylistic set {tag} name '{feature_name}' refers to glyphs that do not exist: {}",
            missing.join(", ")
        ),
    ));
    out
}

#[check(
    id = "monotype/layout_stylistic_set_names",
    rationale = "
        Monotype uses a curated list of stylistic-set friendly names so designers see
        consistent labels across the library. Names that cite Alternate or Rounded
        variants must refer to glyphs that exist in the font.
    ",
    proposal = "https://github.com/fonttools/fontspector/issues/94",
    title = "Do stylistic set names follow the Monotype standard list?"
)]
fn layout_stylistic_set_names(t: &Testable, _context: &Context) -> CheckFnResult {
    let font = testfont!(t);
    if font.font().gsub().is_err() {
        skip!("no-gsub", "No GSUB table");
    }
    let (exact, lower) = glyph_name_sets(&font)?;
    let mut problems = vec![];
    let mut seen = HashSet::new();

    for (feature_record, feature) in font.feature_records(true) {
        let tag = feature_record.feature_tag().to_string();
        if !tag.starts_with("ss") || seen.contains(&tag) {
            continue;
        }
        seen.insert(tag.clone());
        let Ok(feature) = feature else {
            continue;
        };
        let Some(params) = feature.feature_params() else {
            continue;
        };
        let Ok(FeatureParams::StylisticSet(ss_params)) = params else {
            continue;
        };
        let Some(feature_name) = stylistic_set_friendly_name(&font, ss_params.ui_name_id()) else {
            continue;
        };
        if let Some(generic) = default_opentype_stylistic_set_label(&tag) {
            if feature_name == generic {
                continue;
            }
        }
        problems.extend(evaluate_stylistic_set(
            &tag,
            &feature_name,
            &exact,
            &lower,
        ));
    }
    return_result(problems)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonical_match_is_case_insensitive() {
        assert_eq!(
            canonical_mt_name("alternate a"),
            Some("Alternate a")
        );
    }

    #[test]
    fn compound_alternate_name_flags_missing_glyph() {
        let exact = HashSet::from(["a".to_string()]);
        let lower: HashSet<String> = exact.iter().map(|s| s.to_lowercase()).collect();
        let missing =
            missing_glyph_refs_in_alternate_name("Alternate a and z", &exact, &lower);
        assert!(missing.iter().any(|m| m.contains('z')));
    }

    #[test]
    fn nonstandard_name_warns() {
        let exact = HashSet::new();
        let lower = HashSet::new();
        let statuses = evaluate_stylistic_set("ss01", "Not A Real Name", &exact, &lower);
        assert_eq!(statuses.len(), 1);
        assert_eq!(
            statuses[0].code.as_deref(),
            Some("nonstandard-stylistic-set-name")
        );
    }
}
