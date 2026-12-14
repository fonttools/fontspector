//
// style_name_conventions.rs
//
// Copyright © 2026 Monotype Imaging, Inc. All rights reserved
//
//! Monotype house style for family/style naming (clearance IDs 53, 68–71).
//! Width/weight keyword lists match `fonttoolkit/cli/FontSniffer.py` (`weightWidthNamesAll`,
//! `widthNamesAll`, `weightNames` keys, `styleAdditionsAll`).

use fontspector_checkapi::{
    get_name_entry_string, get_name_platform_tuples, prelude::*, skip,
    supported_name_entry_encoding, testfont, FileTypeConvert, PlatformSelector,
};
use skrifa::raw::{types::NameId, TableProvider};

const NUMERAL_NAME_IDS: [u16; 7] = [1, 2, 4, 16, 17, 21, 22];
const WIDTH_STYLE_NAME_IDS: [u16; 6] = [1, 4, 16, 17, 21, 22];

/// FontSniffer `weightWidthNamesAll`.
const WEIGHT_WIDTH_NAMES_ALL: &[&str] = &[
    "Black",
    "Bold",
    "Book",
    "Compressed",
    "Condensed",
    "Extended",
    "ExtraBlack",
    "ExtraBold",
    "ExtraCompressed",
    "ExtraExpanded",
    "ExtraExtended",
    "ExtraHeavy",
    "ExtraLight",
    "ExtraWide",
    "Hairline",
    "Heavy",
    "Light",
    "Medium",
    "Narrow",
    "Normal",
    "Regular",
    "SemiBold",
    "SemiCondensed",
    "SemiExtended",
    "SemiLight",
    "Thin",
    "UltraBlack",
    "UltraExpanded",
    "UltraLight",
    "Wide",
];

/// FontSniffer `weightNames` keys only (width-before-weight).
const WEIGHT_NAMES_CANONICAL: &[&str] = &[
    "Black",
    "Bold",
    "ExtraBlack",
    "ExtraBold",
    "ExtraLight",
    "Hairline",
    "Light",
    "Medium",
    "Regular",
    "SemiBold",
    "SemiLight",
    "Thin",
];

/// FontSniffer `widthNamesAll` (includes concatenated ExtraCompressed abbrevs quirk).
const WIDTH_NAMES_ALL: &[&str] = &[
    "Cm",
    "Cn",
    "Comp",
    "Compressed",
    "Cond",
    "Condensed",
    "Ext",
    "Extended",
    "Extra-expanded",
    "ExtraCompressed",
    "ExtraCompXCompXCm",
    "ExtraExp",
    "ExtraExpanded",
    "ExtraExt",
    "ExtraExtended",
    "ExtraWide",
    "Nar",
    "Narrow",
    "Normal",
    "SemiCond",
    "SemiCondensed",
    "SemiExt",
    "SemiExtended",
    "SmCn",
    "SmCond",
    "SmExt",
    "UExp",
    "UExpanded",
    "Ultra-expanded",
    "UltraExp",
    "UltraExpanded",
    "Wd",
    "Wide",
    "XExp",
    "XExpanded",
    "XExt",
    "XExtended",
    "XtraWd",
    "XWd",
    "XWide",
];

/// FontSniffer `styleAdditionsAll`.
const STYLE_ADDITIONS_ALL: &[&str] = &[
    "Demi", "Dm", "Ex", "Extra", "Semi", "Sm", "Ultra", "X", "Xtra",
];

#[check(
    id = "monotype/name/style_name_conventions",
    rationale = "
        Monotype clearance IDs 53, 68, 69, 70, 71: numerals, CamelCase weight/width
        keywords, width tokens vs OS/2 usWidthClass, width-before-weight ordering, and
        standard style-extension abbreviations (FontSniffer parity for 69–70).
    ",
    proposal = "https://github.com/Monotype/fontspector/issues/55",
    title = "Do family and style names follow Monotype naming conventions?"
)]
fn style_name_conventions(t: &Testable, _context: &Context) -> CheckFnResult {
    let font = testfont!(t);
    skip!(!font.has_table(b"name"), "no-name", "No name table.");
    skip!(
        !font.has_table(b"OS/2"),
        "no-os2",
        "OS/2 table required for width class rules."
    );

    let width_class = font.font().os2()?.us_width_class();
    let mut problems = vec![];

    for platform_tuple in get_name_platform_tuples(font.font()) {
        if !supported_name_entry_encoding(platform_tuple.0, platform_tuple.1) {
            continue;
        }
        let selector = PlatformSelector {
            platform_id: platform_tuple.0,
            encoding_id: platform_tuple.1,
            language_id: platform_tuple.2,
        };

        for &nid in &NUMERAL_NAME_IDS {
            let Some(text) = name_text(&font, &selector, NameId::new(nid)) else {
                continue;
            };
            if text.chars().any(|c| c.is_ascii_digit()) {
                problems.push(Status::warn(
                    "numerals-in-family-or-style-name",
                    &format!("Name ID {nid} '{text}' contains numerals."),
                ));
            }
        }

        for &nid in &WIDTH_STYLE_NAME_IDS {
            let Some(text) = name_text(&font, &selector, NameId::new(nid)) else {
                continue;
            };
            check_camelcase(nid, &text, &mut problems);
            check_width_vs_class(width_class, nid, &text, &mut problems);
            check_abbreviations(nid, &text, &mut problems);
        }
    }

    if problems.is_empty() {
        Ok(Status::just_one_pass())
    } else {
        return_result(problems)
    }
}

fn name_text(
    font: &fontspector_checkapi::TestFont,
    selector: &PlatformSelector,
    name_id: NameId,
) -> Option<String> {
    get_name_entry_string(&font.font(), selector.clone(), name_id).map(|s| s.to_string())
}

fn width_token_is_width_name(token: &str) -> bool {
    WIDTH_NAMES_ALL
        .iter()
        .any(|w| w.eq_ignore_ascii_case(token))
}

fn list_contains_ignore_ascii_case(haystack: &str, list: &[&str]) -> bool {
    let upper = haystack.to_ascii_uppercase();
    list.iter()
        .any(|item| upper.contains(&item.to_ascii_uppercase()))
}

fn keyword_substring_in_style_name<'a>(style_name: &'a str, keyword: &str) -> Option<&'a str> {
    let upper = style_name.to_ascii_uppercase();
    let keyword_upper = keyword.to_ascii_uppercase();
    let start = upper.find(&keyword_upper)?;
    style_name.get(start..start + keyword.len())
}

fn check_camelcase(nid: u16, text: &str, problems: &mut Vec<Status>) {
    for keyword in WEIGHT_WIDTH_NAMES_ALL {
        if !list_contains_ignore_ascii_case(text, std::slice::from_ref(keyword)) {
            continue;
        }
        let segments: Vec<&str> = if text.contains('-') {
            text.split('-').collect()
        } else if text.contains(' ') {
            text.split(' ').collect()
        } else {
            vec![text]
        };
        for style_name in segments {
            if !list_contains_ignore_ascii_case(style_name, std::slice::from_ref(keyword)) {
                continue;
            }
            if style_name.eq_ignore_ascii_case(keyword) {
                continue;
            }
            let Some(real_keyword) = keyword_substring_in_style_name(style_name, keyword) else {
                continue;
            };
            let bad_case = style_name.chars().next().is_some_and(|c| !c.is_uppercase())
                || real_keyword
                    .chars()
                    .next()
                    .is_some_and(|c| !c.is_uppercase());
            if bad_case {
                let expected = camelcase_expected(style_name, real_keyword, keyword);
                problems.push(Status::warn(
                    "style-keyword-not-camelcase",
                    &format!(
                        "Style keyword '{real_keyword}' in name ID {nid} is not written in CamelCase (expected '{expected}')."
                    ),
                ));
            }
        }
    }
}

fn camelcase_expected(style_name: &str, found: &str, canonical: &str) -> String {
    style_name.replacen(found, canonical, 1)
}

fn check_width_vs_class(width_class: u16, nid: u16, text: &str, problems: &mut Vec<Status>) {
    let words: Vec<&str> = text.split(' ').collect();
    if width_class == 5 {
        for word in &words {
            if width_token_is_width_name(word) && !word.eq_ignore_ascii_case("Normal") {
                problems.push(Status::fail(
                    "normal-width-in-name",
                    &format!(
                        "OS/2 usWidthClass is normal (5) but name ID {nid} contains width word '{word}'."
                    ),
                ));
            }
        }
        return;
    }

    if !text.contains(' ') {
        return;
    }
    let upper_words: Vec<String> = words.iter().map(|w| w.to_ascii_uppercase()).collect();
    for width_name in WIDTH_NAMES_ALL {
        let Some(width_idx) = upper_words
            .iter()
            .position(|w| w == &width_name.to_ascii_uppercase())
        else {
            continue;
        };
        if width_idx == 0 {
            continue;
        }
        let Some(word_before) = words.get(width_idx - 1) else {
            continue;
        };
        for weight in WEIGHT_NAMES_CANONICAL {
            if word_before
                .to_ascii_uppercase()
                .contains(&weight.to_ascii_uppercase())
            {
                problems.push(Status::fail(
                    "width-after-weight",
                    &format!(
                        "Width name '{width_name}' should appear before weight in name ID {nid} (found '{text}')."
                    ),
                ));
                break;
            }
        }
    }
}

fn check_abbreviations(nid: u16, text: &str, problems: &mut Vec<Status>) {
    if !text.contains(' ') {
        return;
    }
    let word_slice = if nid == 1 || nid == 4 {
        words_after_family(text)
    } else {
        text.split(' ').collect()
    };
    for keyword in WEIGHT_WIDTH_NAMES_ALL {
        if !list_contains_ignore_ascii_case(text, std::slice::from_ref(keyword)) {
            continue;
        }
        for style_name in &word_slice {
            if !list_contains_ignore_ascii_case(style_name, std::slice::from_ref(keyword)) {
                continue;
            }
            if style_name.eq_ignore_ascii_case(keyword) {
                continue;
            }
            let Some(real_keyword) = keyword_substring_in_style_name(style_name, keyword) else {
                continue;
            };
            let extension = style_name.replace(real_keyword, "");
            if extension.is_empty() {
                continue;
            }
            if STYLE_ADDITIONS_ALL
                .iter()
                .any(|s| s.eq_ignore_ascii_case(&extension))
            {
                continue;
            }
            problems.push(Status::fail(
                "nonstandard-style-abbreviation",
                &format!(
                    "Style extension '{extension}' in name ID {nid} is not on the Monotype abbreviation list."
                ),
            ));
        }
    }
}

fn words_after_family(text: &str) -> Vec<&str> {
    let parts: Vec<&str> = text.split(' ').collect();
    parts.get(1..).map(<[_]>::to_vec).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::{check_width_vs_class, style_name_conventions, NUMERAL_NAME_IDS, WIDTH_NAMES_ALL};
    use fontspector_checkapi::codetesting::{run_check, test_able};

    #[test]
    fn numerals_name_id_list_covers_family_and_style() {
        assert!(NUMERAL_NAME_IDS.contains(&1));
        assert!(NUMERAL_NAME_IDS.contains(&2));
    }

    #[test]
    fn width_vocabulary_includes_fontsniffer_extra_compressed_quirk() {
        assert!(
            WIDTH_NAMES_ALL.contains(&"ExtraCompXCompXCm"),
            "FontSniffer concatenates ExtraCompressed abbrevs (missing commas in widthNames)"
        );
    }

    #[test]
    fn normal_width_flags_condensed_token() {
        let mut problems = vec![];
        check_width_vs_class(5, 17, "MyFamily Condensed", &mut problems);
        assert_eq!(problems.len(), 1);
        assert_eq!(problems[0].code.as_deref(), Some("normal-width-in-name"));
    }

    #[test]
    fn width_after_weight_flags_bold_condensed_order() {
        let mut problems = vec![];
        check_width_vs_class(3, 17, "Bold Condensed", &mut problems);
        assert_eq!(problems.len(), 1);
        assert_eq!(problems[0].code.as_deref(), Some("width-after-weight"));
    }

    #[test]
    fn integration_runs_on_mada() {
        let testable = test_able("mada/Mada-Regular.ttf");
        let _results = run_check(style_name_conventions, testable);
    }
}
