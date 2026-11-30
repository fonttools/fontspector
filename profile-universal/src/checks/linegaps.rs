use fontspector_checkapi::{prelude::*, testfont, FileTypeConvert, Metadata};
use serde_json::json;
use skrifa::raw::TableProvider;
use write_fonts::from_obj::ToOwnedTable;

#[check(
    id = "linegaps",
    rationale = "
        The LineGap value is a space added to the line height created by the union
        of the (typo/hhea)Ascender and (typo/hhea)Descender. It is handled differently
        according to the environment.

        This leading value will be added above the text line in most desktop apps.
        It will be shared above and under in web browsers, and ignored in Windows
        if Use_Typo_Metrics is disabled.

        For better linespacing consistency across platforms,
        (typo/hhea)LineGap values must be 0.
    ",
    proposal = "https://github.com/fonttools/fontbakery/issues/4133",
    proposal = "https://googlefonts.github.io/gf-guide/metrics.html",
    title = "Checking Vertical Metric linegaps.",
    hotfix = fix_linegaps,
    fix_source = sourcefix_linegaps,
)]
fn linegaps(t: &Testable, _context: &Context) -> CheckFnResult {
    let f = testfont!(t);

    let os2 = f
        .font()
        .os2()
        .map_err(|_| FontspectorError::General("OS/2 table missing".to_string()))?;
    let hhea = f
        .font()
        .hhea()
        .map_err(|_| FontspectorError::General("hhea table missing".to_string()))?;
    let mut problems = vec![];
    if hhea.line_gap().to_i16() != 0 {
        let value = hhea.line_gap().to_i16();
        let message = "hhea lineGap is not equal to 0.";
        let mut status = Status::warn("hhea", message);
        status.add_metadata(Metadata::TableProblem {
            table_tag: "hhea".to_string(),
            field_name: Some("lineGap".to_string()),
            actual: Some(json!(value)),
            expected: Some(json!(0)),
            message: message.to_string(),
        });
        problems.push(status);
    }
    if os2.s_typo_line_gap() != 0 {
        let value = os2.s_typo_line_gap();
        let message = "OS/2 sTypoLineGap is not equal to 0.";
        let mut status = Status::warn("OS/2", message);
        status.add_metadata(Metadata::TableProblem {
            table_tag: "OS/2".to_string(),
            field_name: Some("sTypoLineGap".to_string()),
            actual: Some(json!(value)),
            expected: Some(json!(0)),
            message: message.to_string(),
        });
        problems.push(status);
    }
    return_result(problems)
}

fn fix_linegaps(
    t: &mut Testable,
    _replies: Option<MoreInfoReplies>,
) -> Result<FixResult, FontspectorError> {
    let f = testfont!(t);
    let mut os2: write_fonts::tables::os2::Os2 = f.font().os2()?.to_owned_table();
    let mut hhea: write_fonts::tables::hhea::Hhea = f.font().hhea()?.to_owned_table();
    os2.s_typo_line_gap = 0;
    hhea.line_gap = 0.into();
    // Rebuild with both tables
    let font_bytes = f.rebuild_with_new_table(&os2)?;
    t.set(font_bytes);
    let f = testfont!(t);
    t.set(f.rebuild_with_new_table(&hhea)?);
    Ok(FixResult::Fixed)
}

#[cfg(feature = "sourcefix")]
fn sourcefix_linegaps(
    s: &mut fontspector_checkapi::source::SourceFile,
    _problems: &[Status],
    _replies: Option<MoreInfoReplies>,
) -> Result<FixResult, FontspectorError> {
    let font = &mut s.source;
    for master in font.masters.iter_mut() {
        if let Some(linegap) = master.metrics.get_mut(&babelfont::MetricType::HheaLineGap) {
            *linegap = 0;
        }
        if let Some(os2_linegap) = master.metrics.get_mut(&babelfont::MetricType::TypoLineGap) {
            *os2_linegap = 0;
        }
    }
    Ok(FixResult::Fixed)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::linegaps;
    use fontspector_checkapi::{
        codetesting::{assert_pass, assert_results_contain, remove_table, run_check, test_able},
        FileTypeConvert, StatusCode, TTF,
    };
    use skrifa::raw::TableProvider;
    use write_fonts::{
        from_obj::ToOwnedTable,
        tables::{hhea::Hhea, os2::Os2},
        FontBuilder,
    };

    #[test]
    fn test_linegaps_warn() {
        let testable = test_able("mada/Mada-Regular.ttf");
        let results = run_check(linegaps, testable);
        assert_results_contain(&results, StatusCode::Warn, Some("hhea".to_string()));
    }

    #[test]
    fn test_linegaps_pass_after_fix() {
        let mut testable = test_able("mada/Mada-Regular.ttf");
        super::fix_linegaps(&mut testable, None).unwrap();
        let results = run_check(linegaps, testable);
        assert_pass(&results);
    }

    #[test]
    fn test_linegaps_independently_and_missing_os2() {
        let mut testable = test_able("mada/Mada-Regular.ttf");
        let font = TTF.from_testable(&testable).unwrap();
        let mut os2: Os2 = font.font().os2().unwrap().to_owned_table();
        let mut hhea: Hhea = font.font().hhea().unwrap().to_owned_table();
        os2.s_typo_line_gap = 0;
        hhea.line_gap = 1.into();
        testable.set(
            FontBuilder::new()
                .add_table(&os2)
                .unwrap()
                .add_table(&hhea)
                .unwrap()
                .copy_missing_tables(font.font())
                .build(),
        );
        let results = run_check(linegaps, testable.clone());
        assert_results_contain(&results, StatusCode::Warn, Some("hhea".into()));

        let font = TTF.from_testable(&testable).unwrap();
        os2.s_typo_line_gap = 1;
        hhea.line_gap = 0.into();
        testable.set(
            FontBuilder::new()
                .add_table(&os2)
                .unwrap()
                .add_table(&hhea)
                .unwrap()
                .copy_missing_tables(font.font())
                .build(),
        );
        let results = run_check(linegaps, testable.clone());
        assert_results_contain(&results, StatusCode::Warn, Some("OS/2".into()));

        let font = TTF.from_testable(&testable).unwrap();
        os2.s_typo_line_gap = 0;
        testable.set(font.rebuild_with_new_table(&os2).unwrap());
        assert_pass(&run_check(linegaps, testable.clone()));

        remove_table(&mut testable, b"OS/2");
        assert_eq!(
            run_check(linegaps, testable).unwrap().worst_status(),
            StatusCode::Error
        );
    }
}
