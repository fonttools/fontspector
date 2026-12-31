use std::collections::HashSet;

use fontspector_checkapi::{
    prelude::*, skip, testfont, FileTypeConvert, GetSubstitutionMap, Metadata,
};
use serde_json::json;
use skrifa::{
    raw::{tables::gsub::SubstitutionLookupList, ReadError, TableProvider},
    GlyphId, MetadataProvider,
};
use unicode_properties::{GeneralCategory, UnicodeGeneralCategory};

/// A lowercase letter for Unicode, but a symbol which has no small cap form.
/// The Greek letter mu is U+03BC.
const MICRO_SIGN: char = '\u{00B5}';

/// The Letterlike Symbols block, except for the letter turned F.
fn is_letterlike_symbol(c: char) -> bool {
    matches!(c, '\u{2100}'..='\u{214F}') && !matches!(c, '\u{2132}' | '\u{214E}')
}

#[check(
    id = "missing_small_caps_glyphs",
    rationale = "
        Ensure small caps glyphs are available if a font declares smcp or c2sc OT features.",
    proposal = "https://github.com/fonttools/fontbakery/issues/3154",
    title = "Ensure small caps glyphs are available"
)]
fn missing_small_caps_glyphs(t: &Testable, context: &Context) -> CheckFnResult {
    let f = testfont!(t);
    // Skip if no smcp or c2sc
    let smcp_lookups = f
        .feature_records(true)
        .filter(|(r, _l)| r.feature_tag() == "smcp")
        .flat_map(|(_r, l)| l)
        .flat_map(|l| l.lookup_list_indices())
        .collect::<Vec<_>>();

    let c2sc_lookups = f
        .feature_records(true)
        .filter(|(r, _l)| r.feature_tag() == "c2sc")
        .flat_map(|(_r, l)| l)
        .flat_map(|l| l.lookup_list_indices())
        .collect::<Vec<_>>();
    skip!(
        smcp_lookups.is_empty() && c2sc_lookups.is_empty(),
        "no-smcp-c2sc",
        "No smcp or c2sc features"
    );
    let mut problems = vec![];

    for (lookups, category, feature, error_code) in &[
        (
            smcp_lookups,
            GeneralCategory::LowercaseLetter,
            "smcp",
            "missing-smcp-lowercase",
        ),
        (
            c2sc_lookups,
            GeneralCategory::UppercaseLetter,
            "c2sc",
            "missing-c2sc-uppercase",
        ),
    ] {
        let mut glyphset: HashSet<GlyphId> = f
            .font()
            .charmap()
            .mappings()
            .filter_map(|(c, g)| {
                char::from_u32(c).and_then(|c| {
                    if c.general_category() == *category
                        && c != MICRO_SIGN
                        && !is_letterlike_symbol(c)
                    {
                        Some(g)
                    } else {
                        None
                    }
                })
            })
            .collect();

        remove_lhs_glyphs(
            &mut glyphset,
            &f.font().gsub()?.lookup_list()?,
            lookups.iter().map(|i| i.get()),
        )?;

        if !glyphset.is_empty() {
            let mut status = Status::fail(
                error_code,
                &format!(
                    "The following letters did not take part in {} substitutions:\n\n{}",
                    feature,
                    bullet_list(
                        context,
                        glyphset.iter().map(|g| f.glyph_name_for_id_synthesise(*g))
                    )
                ),
            );
            for gid in glyphset.iter() {
                status.add_metadata(Metadata::GlyphProblem {
                    glyph_name: f.glyph_name_for_id_synthesise(*gid),
                    glyph_id: gid.to_u32(),
                    userspace_location: None,
                    position: None,
                    actual: None,
                    expected: Some(json!({ "feature": feature })),
                    message: format!("Missing {} substitution", feature),
                });
            }
            problems.push(status);
        }
    }

    return_result(problems)
}

fn remove_lhs_glyphs(
    glyphset: &mut HashSet<GlyphId>,
    lookups: &SubstitutionLookupList,
    lookups_indices: impl Iterator<Item = u16>,
) -> Result<(), ReadError> {
    for i in lookups_indices {
        let lookup = lookups.lookups().get(i as usize)?;
        for (lhs, _rhs) in lookup.subtables()?.substitutions()?.iter() {
            for gid in lhs {
                glyphset.remove(gid);
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::missing_small_caps_glyphs;
    use fontspector_checkapi::codetesting::{
        assert_messages_contain, assert_messages_dont_contain, deencode_glyph, remap_glyph,
        run_check, test_able,
    };

    #[test]
    fn test_micro_sign_needs_no_small_cap() {
        // uni03BC takes no part in the smcp feature of this font.
        let mut testable = test_able("playfair/Playfair-Italic[opsz,wdth,wght].ttf");
        remap_glyph(&mut testable, 0x00B5, "uni03BC").unwrap();
        let result = run_check(missing_small_caps_glyphs, testable.clone());
        assert_messages_contain(&result, "* uni03BC");

        // Without the Greek letter, the glyph is only used for the micro sign.
        deencode_glyph(&mut testable, 0x03BC).unwrap();
        let result = run_check(missing_small_caps_glyphs, testable);
        assert_messages_dont_contain(&result, "* uni03BC");
        assert_messages_contain(&result, "* pi");
    }

    #[test]
    fn test_letterlike_symbols_need_no_small_cap() {
        // uni03A9 takes no part in the c2sc feature of this font.
        let mut testable = test_able("playfair/Playfair-Italic[opsz,wdth,wght].ttf");
        remap_glyph(&mut testable, 0x2126, "uni03A9").unwrap();
        let result = run_check(missing_small_caps_glyphs, testable.clone());
        assert_messages_contain(&result, "* uni03A9");

        // Without the Greek letter, the glyph is only used for the ohm sign.
        deencode_glyph(&mut testable, 0x03A9).unwrap();
        let result = run_check(missing_small_caps_glyphs, testable.clone());
        assert_messages_dont_contain(&result, "* uni03A9");

        // Turned F is a letter.
        remap_glyph(&mut testable, 0x2132, "uni03A9").unwrap();
        let result = run_check(missing_small_caps_glyphs, testable);
        assert_messages_contain(&result, "* uni03A9");
    }

    #[test]
    fn test_summation_needs_no_small_cap() {
        let mut testable = test_able("playfair/Playfair-Italic[opsz,wdth,wght].ttf");
        let result = run_check(missing_small_caps_glyphs, testable.clone());
        assert_messages_dont_contain(&result, "* summation");

        // It is reported if the font uses it for the Greek letter too.
        remap_glyph(&mut testable, 0x03A3, "summation").unwrap();
        let result = run_check(missing_small_caps_glyphs, testable);
        assert_messages_contain(&result, "* summation");
    }
}
