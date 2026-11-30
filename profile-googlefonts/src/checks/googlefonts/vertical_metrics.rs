use crate::network_conditions::is_listed_on_google_fonts;
use fontspector_checkapi::{prelude::*, skip, testfont, FileTypeConvert};

#[check(
    id = "googlefonts/vertical_metrics",
    rationale = "
        
        This check generally enforces Google Fonts’ vertical metrics specifications.
        In particular:
        * lineGap must be 0
        * Sum of hhea ascender + abs(descender) + linegap must be
          between 120% and 200% of UPM
        * Warning if sum is over 150% of UPM

        The threshold levels 150% (WARN) and 200% (FAIL) are somewhat arbitrarily chosen
        and may hint at a glaring mistake in the metrics calculations or UPM settings.

        Our documentation includes further information:
        https://github.com/googlefonts/gf-docs/tree/main/VerticalMetrics
    
    ",
    proposal = "https://github.com/fonttools/fontbakery/pull/3762 and https://github.com/fonttools/fontbakery/pull/3921",
    title = "Check font follows the Google Fonts vertical metric schema"
)]
fn vertical_metrics(t: &Testable, context: &Context) -> CheckFnResult {
    let f = testfont!(t);
    let mut problems = vec![];
    let family_name = f.best_familyname().ok_or(FontspectorError::General(
        "Font lacks a family name".to_string(),
    ))?;
    if !context.skip_network {
        skip!(
            is_listed_on_google_fonts(&family_name, context)?,
            "already-onboarded",
            "Not checking vertical metrics for fonts already onboarded to Google Fonts"
        );
    }
    skip!(
        f.is_cjk_font(Some(context)),
        "cjk",
        "Not checking CJK fonts"
    );
    let metrics = f.vertical_metrics()?;

    if metrics.os2_typo_linegap != 0 {
        problems.push(Status::fail(
            "bad-OS/2.sTypoLineGap",
            &format!(
                "OS/2.sTypoLineGap is {}; it should be 0",
                metrics.os2_typo_linegap
            ),
        ));
    }
    if metrics.hhea_linegap != 0 {
        problems.push(Status::fail(
            "bad-hhea.lineGap",
            &format!("hhea.lineGap is {}; it should be 0", metrics.hhea_linegap),
        ));
    }

    // Convert them all to f32 when adding to avoid potential overflow
    let hhea_sum = (metrics.hhea_ascent as f32
        + metrics.hhea_descent.abs() as f32
        + metrics.hhea_linegap as f32)
        / metrics.upm as f32;
    if hhea_sum < 1.2 {
        problems.push(Status::fail(
            "bad-hhea-range",
            &format!(
                "The sum of hhea.ascender + abs(hhea.descender) + hhea.lineGap is {} when it should be at least {}",
                (hhea_sum * metrics.upm as f32) as i32,
                (metrics.upm as f32 * 1.2) as i32
            ),
        ));
    } else if hhea_sum > 2.0 {
        problems.push(Status::fail(
            "bad-hhea-range",
            &format!(
                "The sum of hhea.ascender + abs(hhea.descender) + hhea.lineGap is {} when it should be at most {}",
                (hhea_sum * metrics.upm as f32) as i32,
                (metrics.upm as f32 * 2.0) as i32
            ),
        ));
    } else if hhea_sum > 1.5 {
        problems.push(Status::warn(
            "bad-hhea-range",
            &format!(
                "We recommend the absolute sum of the hhea metrics should be between 1.2-1.5x of the font's upm. This font has {}x ({})",
                hhea_sum,
                (hhea_sum * metrics.upm as f32) as i32
            ),
        ));
    }

    if metrics.os2_typo_ascender < 0 {
        problems.push(Status::fail(
            "typo-ascender",
            &format!(
                "OS/2.sTypoAscender is {}; it must be strictly positive",
                metrics.os2_typo_ascender
            ),
        ));
    }
    if metrics.hhea_ascent <= 0 {
        problems.push(Status::fail(
            "hhea-ascent",
            &format!(
                "hhea.ascent is {}; it must be strictly positive",
                metrics.hhea_ascent
            ),
        ));
    }
    if metrics.os2_typo_descender > 0 {
        problems.push(Status::fail(
            "typo-descender",
            &format!(
                "OS/2.sTypoDescender is {}; it must be negative or zero",
                metrics.os2_typo_descender
            ),
        ));
    }
    if metrics.hhea_descent > 0 {
        problems.push(Status::fail(
            "hhea-descent",
            &format!(
                "hhea.descender is {}; it must be negative or zero",
                metrics.hhea_descent
            ),
        ));
    }
    return_result(problems)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use std::collections::HashMap;

    use super::vertical_metrics;
    use fontspector_checkapi::{
        codetesting::{
            assert_messages_contain, assert_pass, assert_results_contain,
            run_check_with_config_and_network, test_able,
        },
        FileTypeConvert, StatusCode, Testable, TestableType, TTF,
    };
    use skrifa::raw::TableProvider;
    use write_fonts::{
        from_obj::ToOwnedTable,
        tables::{hhea::Hhea, os2::Os2},
        FontBuilder,
    };

    fn run(testable: Testable) -> Option<fontspector_checkapi::CheckResult> {
        run_check_with_config_and_network(
            vertical_metrics,
            TestableType::Single(&testable),
            HashMap::new(),
            true,
        )
    }

    fn update(
        testable: &mut Testable,
        update_os2: impl FnOnce(&mut Os2),
        update_hhea: impl FnOnce(&mut Hhea),
    ) {
        let f = TTF.from_testable(testable).unwrap();
        let mut os2: Os2 = f.font().os2().unwrap().to_owned_table();
        let mut hhea: Hhea = f.font().hhea().unwrap().to_owned_table();
        update_os2(&mut os2);
        update_hhea(&mut hhea);
        let bytes = FontBuilder::new()
            .add_table(&os2)
            .unwrap()
            .add_table(&hhea)
            .unwrap()
            .copy_missing_tables(f.font())
            .build();
        testable.set(bytes);
    }

    fn reset_metrics(testable: &mut Testable) {
        update(
            testable,
            |os2| {
                os2.s_typo_ascender = 900;
                os2.s_typo_descender = -300;
                os2.s_typo_line_gap = 0;
                os2.us_win_ascent = 900;
                os2.us_win_descent = 300;
            },
            |hhea| {
                hhea.ascender = 900.into();
                hhea.descender = (-300).into();
                hhea.line_gap = 0.into();
            },
        );
    }

    #[test]
    fn test_vertical_metrics() {
        let mut testable = test_able("akshar/Akshar[wght].ttf");
        let results = run(testable.clone());
        assert_results_contain(
            &results,
            StatusCode::Fail,
            Some("bad-hhea.lineGap".to_string()),
        );
        assert_messages_contain(&results, "hhea.lineGap is 150; it should be 0");

        // hhea sum is above 2000 -> FAIL
        update(
            &mut testable,
            |os2| {
                os2.s_typo_line_gap = 0;
                os2.s_typo_descender = -2000;
            },
            |hhea| {
                hhea.line_gap = 0.into();
                hhea.descender = (-2000).into();
            },
        );
        let results = run(testable.clone());
        assert_results_contain(&results, StatusCode::Fail, Some("bad-hhea-range".into()));

        // hhea sum is below 1200 -> FAIL
        update(
            &mut testable,
            |os2| os2.s_typo_descender = 0,
            |hhea| hhea.descender = 0.into(),
        );
        let results = run(testable.clone());
        assert_results_contain(&results, StatusCode::Fail, Some("bad-hhea-range".into()));

        // hhea sum is above 1500 -> WARN
        update(
            &mut testable,
            |os2| os2.s_typo_descender = -700,
            |hhea| hhea.descender = (-700).into(),
        );
        let results = run(testable.clone());
        assert_results_contain(&results, StatusCode::Warn, Some("bad-hhea-range".into()));

        // hhea sum is in range
        update(
            &mut testable,
            |os2| os2.s_typo_descender = -300,
            |hhea| hhea.descender = (-300).into(),
        );
        assert_pass(&run(testable.clone()));

        // Ascenders are negative
        reset_metrics(&mut testable);
        update(&mut testable, |os2| os2.s_typo_ascender = -900, |_hhea| {});
        let results = run(testable.clone());
        assert_results_contain(&results, StatusCode::Fail, Some("typo-ascender".into()));

        reset_metrics(&mut testable);
        update(
            &mut testable,
            |_os2| {},
            |hhea| hhea.ascender = (-900).into(),
        );
        let results = run(testable.clone());
        assert_results_contain(&results, StatusCode::Fail, Some("hhea-ascent".into()));

        // Descenders are positive
        reset_metrics(&mut testable);
        update(&mut testable, |os2| os2.s_typo_descender = 300, |_hhea| {});
        let results = run(testable.clone());
        assert_results_contain(&results, StatusCode::Fail, Some("typo-descender".into()));

        reset_metrics(&mut testable);
        update(&mut testable, |_os2| {}, |hhea| hhea.descender = 300.into());
        let results = run(testable);
        assert_results_contain(&results, StatusCode::Fail, Some("hhea-descent".into()));
    }
}
