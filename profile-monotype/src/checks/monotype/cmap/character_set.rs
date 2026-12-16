//! Cmap character-set rules (clearance IDs 88–92).
//! Logic aligned with FontSniffer (`check_privateUseArea`, `check_supplementaryNFC`,
//! `check_supplementaryGlyphs`).

use std::collections::HashSet;

use fontspector_checkapi::{prelude::*, testfont, FileTypeConvert, Metadata};
use serde_json::{json, Value};
use skrifa::{GlyphId, MetadataProvider};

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

fn codepoint_json(cps: &[u32]) -> Value {
    json!(cps
        .iter()
        .map(|cp| format!("U+{cp:04X}"))
        .collect::<Vec<_>>())
}

/// Glyph ID and name of the glyph a codepoint is mapped to.
type GlyphLookup<'a> = &'a dyn Fn(u32) -> (u32, String);

fn mapped_glyph_problem(glyph_for: GlyphLookup, cp: u32, message: &str) -> Metadata {
    let (glyph_id, glyph_name) = glyph_for(cp);
    Metadata::GlyphProblem {
        glyph_name,
        glyph_id,
        userspace_location: None,
        position: None,
        actual: Some(json!(format!("U+{cp:04X}"))),
        expected: None,
        message: message.to_string(),
    }
}

fn missing_codepoints_problem(mut status: Status, message: &str, context: Value) -> Status {
    status.add_metadata(Metadata::FontProblem {
        message: message.to_string(),
        context: Some(context),
    });
    status
}

fn evaluate_character_set(
    codepoints: &HashSet<u32>,
    glyph_for: GlyphLookup,
    context: &Context,
) -> Vec<Status> {
    let mut problems = Vec::new();

    if codepoints.contains(&FORBIDDEN_CODEPOINT) {
        let message = "U+E00C must not be mapped in cmap.";
        let mut status = Status::fail("forbidden-codepoint", message);
        status.add_metadata(mapped_glyph_problem(
            glyph_for,
            FORBIDDEN_CODEPOINT,
            "Remove the U+E00C mapping; InDesign reserves this codepoint.",
        ));
        problems.push(status);
    }

    let mut pua: Vec<u32> = codepoints
        .iter()
        .copied()
        .filter(|cp| is_private_use(*cp) && *cp != FORBIDDEN_CODEPOINT)
        .collect();
    if !pua.is_empty() {
        pua.sort_unstable();
        let message = format!(
            "The font maps {} Private Use Area codepoint(s):\n\n{}",
            pua.len(),
            bullet_list(context, pua.iter().map(|cp| format!("U+{cp:04X}")))
        );
        let mut status = Status::warn("pua-codepoints-present", &message);
        for &cp in &pua {
            status.add_metadata(mapped_glyph_problem(
                glyph_for,
                cp,
                "Private Use Area codepoint is mapped.",
            ));
        }
        problems.push(status);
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
        let message = format!(
            "{} is present but its decomposition components are missing: {}",
            format_codepoint(composed),
            missing_fmt,
        );
        problems.push(missing_codepoints_problem(
            Status::warn("missing-nfc-decomposition-components", &message),
            &message,
            json!({
                "present": format!("U+{composed:04X}"),
                "missing_unicodes": codepoint_json(&missing),
                "required_unicodes": codepoint_json(required),
            }),
        ));
    }

    if codepoints.contains(&QUOTATION_MARK) && !codepoints.contains(&DOUBLE_PRIME) {
        let message = "U+0022 QUOTATION MARK is present but U+2033 DOUBLE PRIME is missing.";
        problems.push(missing_codepoints_problem(
            Status::warn("missing-double-prime", message),
            message,
            json!({
                "present": format!("U+{QUOTATION_MARK:04X}"),
                "missing_unicodes": codepoint_json(&[DOUBLE_PRIME]),
            }),
        ));
    }

    if codepoints.contains(&APOSTROPHE) && !codepoints.contains(&PRIME) {
        let message = "U+0027 APOSTROPHE is present but U+2032 PRIME is missing.";
        problems.push(missing_codepoints_problem(
            Status::warn("missing-prime", message),
            message,
            json!({
                "present": format!("U+{APOSTROPHE:04X}"),
                "missing_unicodes": codepoint_json(&[PRIME]),
            }),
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
    let charmap = font.font().charmap();
    let glyph_for = |cp: u32| {
        let gid = charmap.map(cp).unwrap_or(GlyphId::new(0));
        (gid.to_u32(), font.glyph_name_for_id_synthesise(gid))
    };
    return_result(evaluate_character_set(&codepoints, &glyph_for, context))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::{character_set, evaluate_character_set, FORBIDDEN_CODEPOINT};
    use std::collections::HashSet;

    use fontspector_checkapi::{
        codetesting::{assert_results_contain, remap_glyph, run_check, test_able},
        Context, Metadata, Status, StatusCode,
    };

    fn evaluate(cps: &HashSet<u32>) -> Vec<Status> {
        evaluate_character_set(cps, &|cp| (cp, format!("uni{cp:04X}")), &Context::default())
    }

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
        let statuses = evaluate(&cps);
        assert!(statuses
            .iter()
            .any(|s| s.code.as_deref() == Some("missing-double-prime")));
    }

    #[test]
    fn warn_when_apostrophe_without_prime() {
        let cps = HashSet::from([0x41, APOSTROPHE]);
        let statuses = evaluate(&cps);
        assert!(statuses
            .iter()
            .any(|s| s.code.as_deref() == Some("missing-prime")));
    }

    #[test]
    fn warn_supplementary_nfc_missing_component() {
        // 0x1D15E requires 0x1D157 and 0x1D165 per supplementaryNFCDict
        let cps = HashSet::from([0x1D15E, 0x1D157]);
        let statuses = evaluate(&cps);
        assert!(statuses
            .iter()
            .any(|s| { s.code.as_deref() == Some("missing-nfc-decomposition-components") }));
    }

    fn status<'a>(statuses: &'a [Status], code: &str) -> &'a Status {
        statuses
            .iter()
            .find(|s| s.code.as_deref() == Some(code))
            .unwrap()
    }

    #[test]
    fn mapped_codepoints_report_glyph_problems() {
        let cps = HashSet::from([FORBIDDEN_CODEPOINT, 0xE001]);
        let statuses = evaluate(&cps);
        for code in ["forbidden-codepoint", "pua-codepoints-present"] {
            assert!(
                status(&statuses, code)
                    .metadata
                    .iter()
                    .all(|m| matches!(m, Metadata::GlyphProblem { .. })),
                "{code} should carry GlyphProblem metadata"
            );
        }
        let Some(Metadata::GlyphProblem {
            glyph_name, actual, ..
        }) = status(&statuses, "forbidden-codepoint").metadata.first()
        else {
            panic!("expected GlyphProblem metadata");
        };
        assert_eq!(glyph_name, "uniE00C");
        assert_eq!(actual.as_ref().unwrap(), "U+E00C");
    }

    #[test]
    fn missing_codepoints_report_font_problems() {
        let cps = HashSet::from([QUOTATION_MARK, APOSTROPHE, 0x1D15E]);
        let statuses = evaluate(&cps);
        assert_eq!(statuses.len(), 3);
        for s in &statuses {
            assert!(
                matches!(
                    s.metadata.as_slice(),
                    [Metadata::FontProblem {
                        context: Some(_),
                        ..
                    }]
                ),
                "{:?} should carry one FontProblem",
                s.code
            );
        }
    }

    #[test]
    fn pua_message_is_truncated_but_metadata_is_complete() {
        let cps: HashSet<u32> = (0xE100..0xE100 + 50).collect();
        let statuses = evaluate(&cps);
        let pua = status(&statuses, "pua-codepoints-present");
        assert!(pua
            .message
            .as_deref()
            .unwrap()
            .contains("... and 41 others"));
        assert_eq!(pua.metadata.len(), 50);
    }
}
