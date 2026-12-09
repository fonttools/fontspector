//
// character_set.rs
//
// Copyright © 2026 Monotype Imaging, Inc. All rights reserved
//
//! Cmap character-set rules (clearance IDs 88–92).
//! Logic aligned with FontSniffer (`check_privateUseArea`, `check_supplementaryNFC`,
//! `check_supplementaryGlyphs`).

use std::collections::HashSet;

use fontspector_checkapi::{prelude::*, testfont, FileTypeConvert};

use super::supplementary_nfc_data::SUPPLEMENTARY_NFC;

const FORBIDDEN_CODEPOINT: u32 = 0xE00C;
const QUOTATION_MARK: u32 = 0x0022;
const DOUBLE_PRIME: u32 = 0x2033;
const APOSTROPHE: u32 = 0x0027;
const PRIME: u32 = 0x2032;

fn format_codepoint(cp: u32) -> String {
    if let Some(ch) = char::from_u32(cp) {
        if let Some(name) = unicode_names2::name(ch) {
            return format!("U+{cp:04X} {name}");
        }
    }
    format!("U+{cp:04X}")
}

fn is_private_use(cp: u32) -> bool {
    (0xE000..=0xF8FF).contains(&cp)
        || (0xF0000..=0xFFFFD).contains(&cp)
        || (0x100000..=0x10FFFD).contains(&cp)
}

fn evaluate_character_set(codepoints: &HashSet<u32>) -> Vec<Status> {
    let mut problems = Vec::new();

    if codepoints.contains(&FORBIDDEN_CODEPOINT) {
        problems.push(Status::fail(
            "forbidden-codepoint",
            "U+E00C must not be mapped in cmap.",
        ));
    }

    let mut pua: Vec<u32> = codepoints
        .iter()
        .copied()
        .filter(|cp| is_private_use(*cp) && *cp != FORBIDDEN_CODEPOINT)
        .collect();
    if !pua.is_empty() {
        pua.sort_unstable();
        let listed = pua
            .iter()
            .map(|cp| format!("U+{cp:04X}"))
            .collect::<Vec<_>>()
            .join(", ");
        problems.push(Status::warn(
            "pua-codepoints-present",
            &format!("The font maps Private Use Area codepoints: {listed}"),
        ));
    }

    for &(composed, required) in SUPPLEMENTARY_NFC {
        if !codepoints.contains(&composed) {
            continue;
        }
        let missing: Vec<u32> = required
            .iter()
            .copied()
            .filter(|cp| !codepoints.contains(cp))
            .collect();
        if missing.is_empty() {
            continue;
        }
        let missing_fmt = missing
            .iter()
            .map(|cp| format!("U+{cp:04X}"))
            .collect::<Vec<_>>()
            .join(", ");
        problems.push(Status::warn(
            "missing-nfc-decomposition-components",
            &format!(
                "{} is present but its decomposition components are missing: {}",
                format_codepoint(composed),
                missing_fmt,
            ),
        ));
    }

    if codepoints.contains(&QUOTATION_MARK) && !codepoints.contains(&DOUBLE_PRIME) {
        problems.push(Status::warn(
            "missing-double-prime",
            "U+0022 QUOTATION MARK is present but U+2033 DOUBLE PRIME is missing.",
        ));
    }

    if codepoints.contains(&APOSTROPHE) && !codepoints.contains(&PRIME) {
        problems.push(Status::warn(
            "missing-prime",
            "U+0027 APOSTROPHE is present but U+2032 PRIME is missing.",
        ));
    }

    problems
}

#[check(
    id = "monotype/cmap/character_set",
    rationale = "
        Monotype cmap rules cover InDesign-sensitive codepoints (U+E00C), private-use
        mappings, supplementary NFC component pairs from house Unicode data, and typographic
        primes paired with ASCII quote characters.
    ",
    proposal = "https://github.com/Monotype/fontspector/issues/64",
    title = "Does the character set meet Monotype requirements?"
)]
fn character_set(t: &Testable, context: &Context) -> CheckFnResult {
    let font = testfont!(t);
    let codepoints = font.codepoints(Some(context));
    return_result(evaluate_character_set(&codepoints))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::{character_set, evaluate_character_set, FORBIDDEN_CODEPOINT};
    use std::collections::HashSet;

    use fontspector_checkapi::{
        codetesting::{assert_results_contain, remap_glyph, run_check, test_able},
        StatusCode,
    };

    use super::{APOSTROPHE, QUOTATION_MARK};

    #[test]
    fn no_fail_on_mada_regular() {
        let results = run_check(character_set, test_able("mada/Mada-Regular.ttf"));
        let subresults = &results.as_ref().expect("check results").subresults;
        assert!(
            !subresults.iter().any(|s| s.severity == StatusCode::Fail),
            "Mada may WARN (e.g. primes) but must not FAIL for U+E00C"
        );
    }

    #[test]
    fn fail_on_forbidden_e00c() {
        let mut testable = test_able("mada/Mada-Regular.ttf");
        remap_glyph(&mut testable, FORBIDDEN_CODEPOINT, "A").unwrap();
        assert_results_contain(
            &run_check(character_set, testable),
            StatusCode::Fail,
            Some("forbidden-codepoint".to_string()),
        );
    }

    #[test]
    fn warn_on_other_pua_without_e00c() {
        let mut testable = test_able("mada/Mada-Regular.ttf");
        remap_glyph(&mut testable, 0xF8FF, "A").unwrap();
        assert_results_contain(
            &run_check(character_set, testable),
            StatusCode::Warn,
            Some("pua-codepoints-present".to_string()),
        );
    }

    #[test]
    fn warn_when_quotation_mark_without_double_prime() {
        let cps = HashSet::from([0x41, QUOTATION_MARK]);
        let statuses = evaluate_character_set(&cps);
        assert!(statuses
            .iter()
            .any(|s| s.code.as_deref() == Some("missing-double-prime")));
    }

    #[test]
    fn warn_when_apostrophe_without_prime() {
        let cps = HashSet::from([0x41, APOSTROPHE]);
        let statuses = evaluate_character_set(&cps);
        assert!(statuses
            .iter()
            .any(|s| s.code.as_deref() == Some("missing-prime")));
    }

    #[test]
    fn warn_supplementary_nfc_missing_component() {
        // 0x1D15E requires 0x1D157 and 0x1D165 per supplementaryNFCDict
        let cps = HashSet::from([0x1D15E, 0x1D157]);
        let statuses = evaluate_character_set(&cps);
        assert!(statuses
            .iter()
            .any(|s| { s.code.as_deref() == Some("missing-nfc-decomposition-components") }));
    }
}
