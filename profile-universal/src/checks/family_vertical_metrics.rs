use std::collections::HashMap;

use fontspector_checkapi::{prelude::*, FileTypeConvert};
use skrifa::raw::TableProvider;

#[check(
    id = "family/vertical_metrics",
    rationale = "
        We want all fonts within a family to have the same vertical metrics so
        their line spacing is consistent across the family.
    ",
    implementation = "all",
    title = "Each font in a family must have the same set of vertical metrics values.",
    proposal = "https://github.com/fonttools/fontbakery/issues/1487"
)]
fn family_vertical_metrics(c: &TestableCollection, context: &Context) -> CheckFnResult {
    let fonts = TTF.from_collection(c);
    let mut problems = vec![];
    let mut metrics = HashMap::new();
    let mut font_names = vec![];
    for font in fonts.iter() {
        let basename = font
            .filename
            .file_name()
            .and_then(|x| x.to_str())
            .map(|x| x.to_string())
            .unwrap_or("A font".to_string());
        if let Ok(os2) = font.font().os2() {
            metrics
                .entry("sTypoAscender")
                .or_insert_with(Vec::new)
                .push(os2.s_typo_ascender());
            metrics
                .entry("sTypoDescender")
                .or_insert_with(Vec::new)
                .push(os2.s_typo_descender());
            metrics
                .entry("sTypoLineGap")
                .or_insert_with(Vec::new)
                .push(os2.s_typo_line_gap());
            metrics
                .entry("usWinAscent")
                .or_insert_with(Vec::new)
                .push(os2.us_win_ascent() as i16);
            metrics
                .entry("usWinDescent")
                .or_insert_with(Vec::new)
                .push(os2.us_win_descent() as i16);
        } else {
            problems.push(Status::fail(
                "lacks-OS/2",
                &format!("{basename} lacks an 'OS/2' table."),
            ));
        }
        if let Ok(hhea) = font.font().hhea() {
            metrics
                .entry("ascent")
                .or_insert_with(Vec::new)
                .push(hhea.ascender().to_i16());
            metrics
                .entry("descent")
                .or_insert_with(Vec::new)
                .push(hhea.descender().to_i16());
            metrics
                .entry("lineGap")
                .or_insert_with(Vec::new)
                .push(hhea.line_gap().to_i16());
        } else {
            problems.push(Status::fail(
                "lacks-hhea",
                &format!("{basename} lacks a 'hhea' table."),
            ));
        }
        font_names.push(basename);
    }
    if !problems.is_empty() {
        return return_result(problems);
    }

    for (key, values) in metrics.iter() {
        #[allow(clippy::indexing_slicing)] // if we're inside an all, then values is not empty
        let all_the_same = values.iter().all(|a| a == &values[0]);
        if !all_the_same {
            problems.push(Status::fail(
                &format!("{key}-mismatch"),
                &format!(
                    "{} is not the same across the family:\n\n{}",
                    key,
                    bullet_list(
                        context,
                        values
                            .iter()
                            .zip(font_names.iter())
                            .map(|(a, b)| format!("{b}: {a}"))
                    )
                ),
            ))
        }
    }

    return_result(problems)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use std::collections::HashMap;

    use super::family_vertical_metrics;
    use fontspector_checkapi::{
        codetesting::{
            assert_messages_contain, assert_pass, assert_results_contain, remove_table,
            run_check_with_config, test_able,
        },
        CheckResult, FileTypeConvert, StatusCode, Testable, TestableCollection, TestableType, TTF,
    };
    use skrifa::raw::TableProvider;
    use write_fonts::{from_obj::ToOwnedTable, tables::os2::Os2};

    fn run(fonts: Vec<Testable>) -> Option<CheckResult> {
        let collection = TestableCollection::from_testables(fonts, None);
        run_check_with_config(
            family_vertical_metrics,
            TestableType::Collection(&collection),
            HashMap::new(),
        )
    }

    #[test]
    fn test_family_vertical_metrics_pass() {
        let testables = vec![
            test_able("montserrat/Montserrat-Black.ttf"),
            test_able("montserrat/Montserrat-BlackItalic.ttf"),
            test_able("montserrat/Montserrat-Bold.ttf"),
            test_able("montserrat/Montserrat-BoldItalic.ttf"),
            test_able("montserrat/Montserrat-ExtraBold.ttf"),
            test_able("montserrat/Montserrat-ExtraBoldItalic.ttf"),
            test_able("montserrat/Montserrat-ExtraLight.ttf"),
            test_able("montserrat/Montserrat-ExtraLightItalic.ttf"),
            test_able("montserrat/Montserrat-Italic.ttf"),
            test_able("montserrat/Montserrat-Light.ttf"),
            test_able("montserrat/Montserrat-LightItalic.ttf"),
            test_able("montserrat/Montserrat-Medium.ttf"),
            test_able("montserrat/Montserrat-MediumItalic.ttf"),
            test_able("montserrat/Montserrat-Regular.ttf"),
            test_able("montserrat/Montserrat-SemiBold.ttf"),
            test_able("montserrat/Montserrat-SemiBoldItalic.ttf"),
            test_able("montserrat/Montserrat-Thin.ttf"),
            test_able("montserrat/Montserrat-ThinItalic.ttf"),
        ];
        let collection = TestableCollection::from_testables(testables, None);
        let results = run_check_with_config(
            family_vertical_metrics,
            TestableType::Collection(&collection),
            HashMap::new(),
        );
        assert_pass(&results);
    }

    #[test]
    fn test_family_vertical_metrics_mismatch_and_missing_tables() {
        let mut black = test_able("montserrat/Montserrat-Black.ttf");
        let mut italic = test_able("montserrat/Montserrat-BlackItalic.ttf");
        let mut bold = test_able("montserrat/Montserrat-Bold.ttf");
        let mut bold_italic = test_able("montserrat/Montserrat-BoldItalic.ttf");
        let font = TTF.from_testable(&black).unwrap();
        let mut os2: Os2 = font.font().os2().unwrap().to_owned_table();
        os2.s_typo_ascender = 3333;
        black.set(font.rebuild_with_new_table(&os2).unwrap());
        let font = TTF.from_testable(&italic).unwrap();
        let mut os2: Os2 = font.font().os2().unwrap().to_owned_table();
        os2.us_win_ascent = 4444;
        italic.set(font.rebuild_with_new_table(&os2).unwrap());

        let results = run(vec![
            black.clone(),
            italic.clone(),
            bold.clone(),
            bold_italic.clone(),
        ]);
        assert_results_contain(
            &results,
            StatusCode::Fail,
            Some("sTypoAscender-mismatch".into()),
        );
        assert_messages_contain(&results, "Montserrat-Black.ttf: 3333");
        assert_results_contain(
            &results,
            StatusCode::Fail,
            Some("usWinAscent-mismatch".into()),
        );
        assert_messages_contain(&results, "Montserrat-BlackItalic.ttf: 4444");

        remove_table(&mut bold, b"OS/2");
        remove_table(&mut bold_italic, b"hhea");
        let results = run(vec![black, italic, bold, bold_italic]);
        assert_results_contain(&results, StatusCode::Fail, Some("lacks-OS/2".into()));
        assert_messages_contain(&results, "Montserrat-Bold.ttf lacks an 'OS/2' table.");
        assert_results_contain(&results, StatusCode::Fail, Some("lacks-hhea".into()));
        assert_messages_contain(&results, "Montserrat-BoldItalic.ttf lacks a 'hhea' table.");
    }
}
