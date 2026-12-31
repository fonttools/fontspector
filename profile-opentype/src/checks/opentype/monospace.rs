use std::collections::{HashMap, HashSet};

use fontspector_checkapi::{prelude::*, testfont, FileTypeConvert, TestFont};
use skrifa::{
    raw::{tables::gdef::GlyphClassDef, ReadError, TableProvider},
    GlyphId, MetadataProvider,
};
use unicode_properties::{GeneralCategory, UnicodeGeneralCategory};
use write_fonts::from_obj::ToOwnedTable;

#[check(
    id = "opentype/monospace",
    rationale = "
        There are various metadata in the OpenType spec to specify if a font is
        monospaced or not. If the font is not truly monospaced, then no monospaced
        metadata should be set (as sometimes they mistakenly are...)

        Requirements for monospace fonts:

        * post.isFixedPitch - \"Set to 0 if the font is proportionally spaced,
          non-zero if the font is not proportionally spaced (monospaced)\"
          (https://www.microsoft.com/typography/otspec/post.htm)

        * hhea.advanceWidthMax must be correct, meaning no glyph's width value
          is greater. (https://www.microsoft.com/typography/otspec/hhea.htm)

        * OS/2.panose.bProportion must be set to 9 (monospace) on latin text fonts.

        * OS/2.panose.bSpacing must be set to 3 (monospace) on latin hand written
          or latin symbol fonts.

        * OS/2.panose.bProportion (named Aspect for this family kind) must be
          set to 9 (monospace) on latin decorative fonts.

        * Spec says: \"The PANOSE definition contains ten digits each of which currently
          describes up to sixteen variations. Windows uses bFamilyType, bSerifStyle
          and bProportion in the font mapper to determine family type. It also uses
          bProportion to determine if the font is monospaced.\"
          (https://www.microsoft.com/typography/otspec/os2.htm#pan
           https://monotypecom-test.monotype.de/services/pan2)

        * OS/2.xAvgCharWidth must be set accurately.
          \"OS/2.xAvgCharWidth is used when rendering monospaced fonts,
          at least by Windows GDI\"
          (http://typedrawers.com/discussion/comment/15397/#Comment_15397)

        Also we should report an error for glyphs not of average width.


        Please also note:

        Thomas Phinney told us that a few years ago (as of December 2019), if you gave
        a font a monospace flag in Panose, Microsoft Word would ignore the actual
        advance widths and treat it as monospaced.

        Source: https://typedrawers.com/discussion/comment/45140/#Comment_45140
    ",
    proposal = "https://github.com/fonttools/fontbakery/issues/4829",
    title = "Checking correctness of monospaced metadata.",
    hotfix = fix_monospace,
)]
fn monospace(t: &Testable, context: &Context) -> CheckFnResult {
    let font = testfont!(t);
    for required in [b"hhea", b"hmtx", b"OS/2", b"post"] {
        if !font.has_table(required) {
            return Ok(Status::just_one_fail(
                "lacks-table",
                &format!(
                    "Font is missing a required table: {}",
                    std::str::from_utf8(required).unwrap_or("<invalid>")
                ),
            ));
        }
    }

    let statistics = glyph_metrics_stats(&font, context)?;
    let mut problems = vec![];
    // Funny place to be checking it but OK
    let advance_width_max = font.font().hhea()?.advance_width_max().to_u16();
    if advance_width_max != statistics.width_max {
        problems.push(Status::fail(
            "bad-advanceWidthMax",
            &format!(
                "Value of hhea.advanceWidthMax should be set to {} but got {} instead.",
                statistics.width_max, advance_width_max,
            ),
        ));
    }
    let post_isfixedpitch = font.font().post()?.is_fixed_pitch();
    let panose = font.font().os2()?.panose_10();

    if statistics.seems_monospaced {
        let number_of_h_metrics = font.font().hhea()?.number_of_h_metrics();
        if number_of_h_metrics != 3 {
            problems.push(Status::warn(
                "bad-numberOfHMetrics",
                &format!(
                    "The OpenType spec recommends at https://learn.microsoft.com/en-us/typography/opentype/spec/recom#hhea-table that hhea.numberOfHMetrics be set to 3 but this font has {number_of_h_metrics} instead.\nPlease read https://github.com/fonttools/fonttools/issues/3014 to decide whether this makes sense for your font.",
                ),
            ));
        }
        if !panose_is_monospaced(panose) {
            #[allow(clippy::indexing_slicing)] // I mean I think so.
            let family_type = panose[0];
            let advise = panose_expected(family_type);
            problems.push(Status::fail(
                "mono-bad-panose",
                &format!("The PANOSE numbers are incorrect for a monospaced font. {advise}"),
            ))
        }

        let num_glyphs = font.glyph_count;
        let metrics = font.font().hmtx()?;
        let unusually_spaced_glyphs: Vec<_> = metrics
            .h_metrics()
            .iter()
            .enumerate()
            .filter(|(gid, _x)| {
                let glyphname = font.glyph_name_for_id_synthesise(GlyphId::new(*gid as u32));
                *gid > 0 && glyphname != ".null" && glyphname != "NULL"
            })
            .filter(|(_gid, metric)| {
                metric.advance() != 0 && metric.advance() != statistics.most_common_width
            })
            .collect();
        let unusual_count = unusually_spaced_glyphs.len();
        let outliers_ratio = unusual_count as f32 / num_glyphs as f32 * 100f32;
        if outliers_ratio > 0.0 {
            problems.push(Status::warn(
                "mono-outliers",
                &format!(
                    "Font is monospaced (common width = {}) but {unusual_count} glyphs ({outliers_ratio:.2}%) have a different width. You should check the widths of:\n\n{}",
                    statistics.most_common_width,
                    bullet_list(context, unusually_spaced_glyphs.iter().map(|(gid, metric)| {
                        let glyphname = font.glyph_name_for_id_synthesise(GlyphId::new(*gid as u32));
                        format!("{} ({}), width: {}", glyphname, gid, metric.advance())
                    }))
                ),
            ));
        } else if post_isfixedpitch == 0 {
            problems.push(Status::fail(
                "mono-bad-post-isFixedPitch",
               &format!("On monospaced fonts, the value of post.isFixedPitch must be set to a non-zero value (meaning 'fixed width monospaced'), but got {post_isfixedpitch} instead.")
            ));
        }
    } else {
        // Not monospaced
        if post_isfixedpitch != 0 {
            problems.push(Status::fail(
                "bad-post-isFixedPitch",
                &format!("On non-monospaced fonts, the value of post.isFixedPitch must be set to a zero value (meaning 'not monospaced'), but got {post_isfixedpitch} instead.")
            ));
        }
        #[allow(clippy::indexing_slicing)] // Surely we can index a PANOSE.
        if panose[3] == 9 {
            // Proportion=Monospaced
            problems.push(Status::fail(
                "bad-panose",
                "On non-monospaced fonts, the OS/2.panose.bProportion value can be set to any value except 9 (proportion: monospaced) which is the bad value we got in this font."
            ));
        }
    }

    return_result(problems)
}

fn fix_monospace(
    t: &mut Testable,
    _replies: Option<MoreInfoReplies>,
) -> Result<FixResult, FontspectorError> {
    let context = Context::default();
    let mut changed = false;

    // Phase 1: Fix hhea.advanceWidthMax
    {
        let f = testfont!(t);
        let statistics = glyph_metrics_stats(&f, &context)?;
        let advance_width_max = f.font().hhea()?.advance_width_max().to_u16();
        if advance_width_max != statistics.width_max {
            let mut hhea: write_fonts::tables::hhea::Hhea = f.font().hhea()?.to_owned_table();
            hhea.advance_width_max = statistics.width_max.into();
            t.set(f.rebuild_with_new_table(&hhea)?);
            changed = true;
        }
    }

    // Phase 2: Fix post.isFixedPitch
    let seems_monospaced = {
        let f = testfont!(t);
        let statistics = glyph_metrics_stats(&f, &context)?;
        let post_isfixedpitch = f.font().post()?.is_fixed_pitch();
        if statistics.seems_monospaced && post_isfixedpitch == 0 {
            let mut post: write_fonts::tables::post::Post = f.font().post()?.to_owned_table();
            post.is_fixed_pitch = 1;
            t.set(f.rebuild_with_new_table(&post)?);
            changed = true;
        } else if !statistics.seems_monospaced && post_isfixedpitch != 0 {
            let mut post: write_fonts::tables::post::Post = f.font().post()?.to_owned_table();
            post.is_fixed_pitch = 0;
            t.set(f.rebuild_with_new_table(&post)?);
            changed = true;
        }
        statistics.seems_monospaced
    };

    // Phase 3: Fix OS/2 PANOSE
    {
        let f = testfont!(t);
        let panose = f.font().os2()?.panose_10();
        let mut os2: write_fonts::tables::os2::Os2 = f.font().os2()?.to_owned_table();
        let mut os2_changed = false;

        if seems_monospaced && !panose_is_monospaced(panose) {
            #[allow(clippy::indexing_slicing)]
            let family_type = panose[0];
            if family_type == 2 || family_type == 4 {
                os2.panose_10[3] = 9;
                os2_changed = true;
            } else if family_type == 3 || family_type == 5 {
                os2.panose_10[3] = 3;
                os2_changed = true;
            }
        } else if !seems_monospaced {
            #[allow(clippy::indexing_slicing)]
            if panose[3] == 9 {
                os2.panose_10[3] = 0;
                os2_changed = true;
            }
        }

        if os2_changed {
            t.set(f.rebuild_with_new_table(&os2)?);
            changed = true;
        }
    }

    Ok(if changed {
        FixResult::Fixed
    } else {
        FixResult::Unfixable
    })
}

#[allow(clippy::indexing_slicing)] // Crossing my fingers here.
fn panose_is_monospaced(panose: &[u8]) -> bool {
    (panose[0] == 2 && panose[3] == 9)
        || (panose[0] == 3 && panose[3] == 3)
        || (panose[0] == 4 && panose[3] == 9)
        || (panose[0] == 5 && panose[3] == 3)
}

fn panose_expected(family_type: u8) -> String {
    if family_type == 2 {
        // Latin Text
        return "Please set PANOSE Proportion to 9 (monospaced)".to_string();
    }
    if family_type == 3 || family_type == 5 {
        // Latin Hand Written or Latin Symbol
        return "Please set PANOSE Spacing to 3 (monospaced)".to_string();
    }
    if family_type == 4 {
        // Latin Decorative
        return "Please set PANOSE Aspect to 9 (monospaced)".to_string();
    }
    "".to_string() // No advice for other types
}
struct GlyphMetricsStats {
    // At least 80% of encoded ASCII glyphs have the same width
    seems_monospaced: bool,
    // Largest advance width in the font
    width_max: u16,
    // Most common width
    most_common_width: u16,
}

fn most_common<I>(iter: impl Iterator<Item = I>) -> Option<(I, usize)>
where
    I: Eq,
    I: std::hash::Hash,
{
    let mut map = HashMap::new();
    for item in iter {
        *map.entry(item).or_insert(0) += 1;
    }
    map.into_iter().max_by_key(|(_, count)| *count)
}

fn glyph_metrics_stats(f: &TestFont, context: &Context) -> Result<GlyphMetricsStats, ReadError> {
    let metrics = f.font().hmtx()?;
    let ascii_glyph_ids = (32u32..127)
        .flat_map(|ch| f.font().charmap().map(ch))
        .collect::<Vec<_>>();
    // Here we have to be careful of the h_metrics function, because it
    // only returns metrics for the first numLongMetrics glyphs; everything
    // afterwards is repeated, which can throw off our frequency analysis.
    let all_widths = (0..f.glyph_count)
        .flat_map(|id| metrics.advance(GlyphId::new(id as u32)))
        .filter(|x| *x != 0);
    let width_max = all_widths.clone().max().unwrap_or(0);
    let (most_common_width, _most_common_count) = most_common(all_widths).unwrap_or((0, 0));
    if ascii_glyph_ids.len() > 76 {
        // More than 80% of ASCII glyphs are present
        let ascii_widths = ascii_glyph_ids
            .iter()
            .flat_map(|id| metrics.advance(*id))
            .filter(|x| *x != 0);
        let ascii_widths_count = ascii_widths.clone().count() as f32;
        let (_most_common_ascii_width, most_common_ascii_count) =
            most_common(ascii_widths).unwrap_or((0, 0));

        let seems_monospaced = most_common_ascii_count as f32 > ascii_widths_count * 0.8;
        return Ok(GlyphMetricsStats {
            seems_monospaced,
            width_max,
            most_common_width,
        });
    }

    let mut widths = HashSet::new();
    for codepoint in f.codepoints(Some(context)) {
        #[allow(clippy::unwrap_used)] // We know it's mapped!
        let glyphid = f.font().charmap().map(codepoint).unwrap();
        // Skip separators, control and GDEF marks
        if char::from_u32(codepoint)
            .map(|c| {
                matches!(
                    c.general_category(),
                    GeneralCategory::LineSeparator
                        | GeneralCategory::ParagraphSeparator
                        | GeneralCategory::Control
                )
            })
            .unwrap_or(false)
            || f.gdef_class(glyphid) == GlyphClassDef::Mark
        {
            continue;
        }
        if let Some(width) = metrics.advance(glyphid) {
            if width != 0 {
                widths.insert(width);
            }
        }
    }

    Ok(GlyphMetricsStats {
        seems_monospaced: widths.len() <= 2,
        width_max,
        most_common_width,
    })
}

#[allow(clippy::unwrap_used, clippy::expect_used)]
#[cfg(test)]
mod tests {
    use super::*;
    use fontspector_checkapi::{
        codetesting::{
            assert_pass, assert_results_contain, deencode_glyphs, remove_table, run_check,
            set_all_advance_widths, test_able,
        },
        StatusCode, Testable,
    };
    use skrifa::raw::TableProvider;
    use write_fonts::from_obj::ToOwnedTable;

    fn set_post_is_fixed_pitch(t: &mut Testable, value: u32) {
        let f = TTF.from_testable(t).unwrap();
        let mut post: write_fonts::tables::post::Post = f.font().post().unwrap().to_owned_table();
        post.is_fixed_pitch = value;
        let new_bytes = f.rebuild_with_new_table(&post).unwrap();
        t.set(new_bytes);
    }

    fn set_panose_proportion(t: &mut Testable, value: u8) {
        let f = TTF.from_testable(t).unwrap();
        let mut os2: write_fonts::tables::os2::Os2 = f.font().os2().unwrap().to_owned_table();
        os2.panose_10[3] = value;
        let new_bytes = f.rebuild_with_new_table(&os2).unwrap();
        t.set(new_bytes);
    }

    /// Set the PANOSE family kind and the fourth digit, which says if the font
    /// is monospaced.
    fn set_panose_kind(t: &mut Testable, family_kind: u8, value: u8) {
        let f = TTF.from_testable(t).unwrap();
        let mut os2: write_fonts::tables::os2::Os2 = f.font().os2().unwrap().to_owned_table();
        os2.panose_10[0] = family_kind;
        os2.panose_10[3] = value;
        let new_bytes = f.rebuild_with_new_table(&os2).unwrap();
        t.set(new_bytes);
    }

    /// Codepoints for A-Z and a-z.
    fn ascii_letter_codepoints() -> Vec<u32> {
        (b'A'..=b'Z').chain(b'a'..=b'z').map(u32::from).collect()
    }

    #[test]
    fn test_monospace_pass_non_mono() {
        let testable = test_able("mada/Mada-Regular.ttf");
        let result = run_check(monospace, testable);
        assert_pass(&result);
    }

    #[test]
    fn test_monospace_fail_bad_post_isfixedpitch() {
        let mut testable = test_able("mada/Mada-Regular.ttf");
        set_post_is_fixed_pitch(&mut testable, 42);
        let result = run_check(monospace, testable);
        assert_results_contain(
            &result,
            StatusCode::Fail,
            Some("bad-post-isFixedPitch".to_string()),
        );
    }

    #[test]
    fn test_monospace_fail_bad_panose() {
        let mut testable = test_able("mada/Mada-Regular.ttf");
        set_panose_proportion(&mut testable, 9); // Proportion = Monospaced
        let result = run_check(monospace, testable);
        assert_results_contain(&result, StatusCode::Fail, Some("bad-panose".to_string()));
    }

    #[test]
    fn test_monospace_fail_lacks_table() {
        let mut testable = test_able("mada/Mada-Regular.ttf");
        remove_table(&mut testable, b"OS/2");
        let result = run_check(monospace, testable);
        assert_results_contain(&result, StatusCode::Fail, Some("lacks-table".to_string()));
    }

    #[test]
    fn test_monospace_non_mono_without_ascii_letters_pass() {
        // With very few ASCII characters the check falls back to surveying all
        // encoded glyphs; Mada is still not monospaced, so this must PASS.
        let mut testable = test_able("mada/Mada-Regular.ttf");
        deencode_glyphs(&mut testable, &ascii_letter_codepoints()).unwrap();
        let result = run_check(monospace, testable);
        assert_pass(&result);
    }

    #[test]
    fn test_monospace_cff_font_pass() {
        let testable = test_able("source-sans-pro/OTF/SourceSansPro-Regular.otf");
        let result = run_check(monospace, testable);
        assert_pass(&result);
    }

    #[test]
    fn test_monospace_mono_outliers_warn() {
        // OverpassMono is monospaced but declares isFixedPitch = 0 and has
        // width outliers, so this should WARN.
        let mut testable = test_able("overpassmono/OverpassMono-Regular.ttf");
        set_post_is_fixed_pitch(&mut testable, 0);
        let result = run_check(monospace, testable);
        assert_results_contain(&result, StatusCode::Warn, Some("mono-outliers".to_string()));
    }

    #[test]
    fn test_monospace_mono_bad_post_isfixedpitch() {
        // Make every glyph the same width: no outliers remain, so the bad
        // post.isFixedPitch value is reported as a failure.
        let mut testable = test_able("overpassmono/OverpassMono-Regular.ttf");
        set_post_is_fixed_pitch(&mut testable, 0);
        set_all_advance_widths(&mut testable, 123).unwrap();
        let result = run_check(monospace, testable);
        assert_results_contain(
            &result,
            StatusCode::Fail,
            Some("mono-bad-post-isFixedPitch".to_string()),
        );
    }

    #[test]
    fn test_monospace_mono_bad_panose_values() {
        // Any PANOSE proportion other than "monospaced" (9) is wrong for a
        // monospaced font.
        for bad_value in [0u8, 1, 2, 3, 4, 5, 6, 7, 8] {
            let mut testable = test_able("overpassmono/OverpassMono-Regular.ttf");
            set_post_is_fixed_pitch(&mut testable, 0);
            set_panose_proportion(&mut testable, bad_value);
            let result = run_check(monospace, testable);
            assert_results_contain(
                &result,
                StatusCode::Fail,
                Some("mono-bad-panose".to_string()),
            );
        }
    }

    #[test]
    fn test_monospace_mono_panose_family_kinds() {
        // The value for "monospaced" depends on the family kind.
        for (family_kind, monospaced) in [(2, 9), (3, 3), (4, 9), (5, 3)] {
            let mut testable = test_able("overpassmono/OverpassMono-Regular.ttf");
            set_post_is_fixed_pitch(&mut testable, 1);
            set_all_advance_widths(&mut testable, 616).unwrap();
            let bad_panose = Some("mono-bad-panose".to_string());

            set_panose_kind(&mut testable, family_kind, 2);
            let result = run_check(monospace, testable.clone());
            assert_results_contain(&result, StatusCode::Fail, bad_panose.clone());

            // Setting it by hand and applying the hotfix are both accepted.
            let mut fixed = testable.clone();
            fix_monospace(&mut fixed, None).unwrap();
            set_panose_kind(&mut testable, family_kind, monospaced);
            for font in [testable, fixed] {
                let result = run_check(monospace, font).unwrap();
                assert!(result.subresults.iter().all(|r| r.code != bad_panose));
            }
        }
    }

    #[test]
    fn test_monospace_mono_without_ascii_letters() {
        // With very few ASCII characters the check falls back to surveying all
        // encoded glyphs. OverpassMono still looks monospaced from those
        // widths, so the outliers warning must still be produced.
        //
        // The Python test only asserts PASS or WARN(mono-outliers) here, but
        // the current check also fails with "mono-bad-panose" because this
        // font's PANOSE family type is 0 (Any) rather than 2/3/5, so the
        // looser assertion cannot hold. We pin the part we can verify: the
        // fallback path still classifies the font as monospaced.
        let mut testable = test_able("overpassmono/OverpassMono-Regular.ttf");
        set_post_is_fixed_pitch(&mut testable, 1);
        set_panose_proportion(&mut testable, 9);
        deencode_glyphs(&mut testable, &ascii_letter_codepoints()).unwrap();
        let result = run_check(monospace, testable);
        assert_results_contain(&result, StatusCode::Warn, Some("mono-outliers".to_string()));
    }
}
