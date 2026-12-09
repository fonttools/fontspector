//
// legacy_kern_table.rs
//
// Copyright © 2026 Monotype Imaging, Inc. All rights reserved
//
//! Legacy `kern` table for static TrueType fonts with GPOS kerning (clearance ID 202).
//! Aligns with `fonttoolkit/cli/FontSniffer.py` (`check_kerning`).

use fontspector_checkapi::{constants::OutlineType, prelude::*, skip, testfont, FileTypeConvert};
use skrifa::raw::{tables::gpos::PositionSubtables, TableProvider};

fn gpos_provides_kerning(font: &fontspector_checkapi::TestFont<'_>) -> bool {
    let Ok(gpos) = font.font().gpos() else {
        return false;
    };
    if let Ok(feature_list) = gpos.feature_list() {
        if feature_list
            .feature_records()
            .iter()
            .any(|record| record.feature_tag().to_string().starts_with("kern"))
        {
            return true;
        }
    }
    if let Ok(lookup_list) = gpos.lookup_list() {
        for lookup in lookup_list.lookups().iter().flatten() {
            if let Ok(subtables) = lookup.subtables() {
                if matches!(subtables, PositionSubtables::Pair(_)) {
                    return true;
                }
            }
        }
    }
    false
}

#[check(
    id = "monotype/legacy_kern_table",
    rationale = "
        Monotype static TrueType fonts that kern via GPOS should also ship a legacy
        `kern` table so applications (notably PowerPoint) that ignore GPOS kerning
        still get spacing adjustments.
    ",
    proposal = "https://github.com/Monotype/fontspector/issues/95",
    title = "Does a static TrueType font with GPOS kerning also have a legacy kern table?"
)]
fn legacy_kern_table(t: &Testable, _context: &Context) -> CheckFnResult {
    let font = testfont!(t);

    if font.outline_type() != OutlineType::TrueType {
        skip!(
            "not-truetype-outline",
            "Legacy kern table check applies to TrueType outlines only"
        );
    }

    if font.is_variable_font() {
        skip!(
            "variable-font",
            "Variable fonts must not carry a legacy kern table"
        );
    }

    if font.font().post()?.is_fixed_pitch() != 0 {
        skip!("monospaced", "Font is monospaced");
    }

    if !gpos_provides_kerning(&font) {
        return Ok(Status::just_one_pass());
    }

    if font.has_table(b"kern") {
        return Ok(Status::just_one_pass());
    }

    return_result(vec![Status::fail(
        "missing-legacy-kern",
        "Static TrueType font has GPOS kerning but no legacy 'kern' table.",
    )])
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::legacy_kern_table;
    use fontspector_checkapi::{
        codetesting::{
            add_table, assert_pass, assert_results_contain, remove_table, run_check, test_able,
        },
        StatusCode,
    };

    #[test]
    fn pass_when_static_tt_has_gpos_kerning_and_kern_table() {
        let mut testable = test_able("mada/Mada-Regular.ttf");
        // Mada test font ships without a legacy kern table; tag presence is enough here.
        add_table(&mut testable, b"kern");
        assert_pass(&run_check(legacy_kern_table, testable));
    }

    #[test]
    fn fail_when_gpos_kerning_without_kern_table() {
        let mut testable = test_able("mada/Mada-Regular.ttf");
        remove_table(&mut testable, b"kern");
        assert_results_contain(
            &run_check(legacy_kern_table, testable),
            StatusCode::Fail,
            Some("missing-legacy-kern".to_string()),
        );
    }

    #[test]
    fn skip_for_cff_outline() {
        assert_results_contain(
            &run_check(
                legacy_kern_table,
                test_able("source-sans-pro/OTF/SourceSansPro-Black.otf"),
            ),
            StatusCode::Skip,
            Some("not-truetype-outline".to_string()),
        );
    }

    #[test]
    fn skip_for_variable_font() {
        assert_results_contain(
            &run_check(
                legacy_kern_table,
                test_able("varfont/inter/Inter[slnt,wght].ttf"),
            ),
            StatusCode::Skip,
            Some("variable-font".to_string()),
        );
    }
}
