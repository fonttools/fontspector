use fontspector_checkapi::{prelude::*, testfont, FileTypeConvert, Metadata};
use serde_json::json;
use skrifa::raw::TableProvider;

#[check(
    id = "monotype/vertical_metrics_sane",
    rationale = "
        Ensures vertical metrics are sane and consistent:

        - Sign / non-zero checks on OS/2 sTypo*, usWin*, and hhea*
        - sTypoAscender - sTypoDescender ≥ unitsPerEm
        - hhea matches sTypo* (incl. lineGap) OR usWin* with hhea.lineGap == 0
        - fsSelection.useTypoMetrics agrees with which set hhea matched
        - usWinAscent/Descent cover head.yMax / |head.yMin|
    ",
    proposal = "https://github.com/Monotype/fontspector/issues/3",
    proposal = "https://github.com/Monotype/fontspector/issues/53",
    proposal = "https://github.com/Monotype/fontspector/issues/91",
    title = "Are the vertical metrics sane and consistent with each other?"
)]
fn vertical_metrics_sane(t: &Testable, _context: &Context) -> CheckFnResult {
    let f = testfont!(t);
    let mut problems = vec![];
    let metrics = f.vertical_metrics()?;
    let head = f.font().head()?;
    let use_typo = f.use_typo_metrics()?;

    // Is OS/2.sTypoAscender > 0?
    if metrics.os2_typo_ascender <= 0 {
        problems.push(Status::fail(
            "bad-os2-typo-ascender",
            &format!(
                "OS/2.sTypoAscender is {}; it should be strictly positive",
                metrics.os2_typo_ascender
            ),
        ));
    }

    // Is OS/2.sTypoDescender < 0?
    if metrics.os2_typo_descender >= 0 {
        problems.push(Status::fail(
            "bad-os2-typo-descender",
            &format!(
                "OS/2.sTypoDescender is {}; it should be strictly negative",
                metrics.os2_typo_descender
            ),
        ));
    }

    // Is OS/2.sTypoLineGap ≥ 0?
    if metrics.os2_typo_linegap < 0 {
        problems.push(Status::fail(
            "bad-os2-typo-linegap",
            &format!(
                "OS/2.sTypoLineGap is {}; it should be non-negative",
                metrics.os2_typo_linegap
            ),
        ));
    }

    // Is OS/2.usWinAscent > 0?
    if metrics.os2_win_ascent == 0 {
        problems.push(Status::fail(
            "bad-os2-win-ascent",
            "OS/2.usWinAscent is 0; it should be strictly positive",
        ));
    }

    // Is OS/2.usWinDescent > 0?
    if metrics.os2_win_descent == 0 {
        problems.push(Status::fail(
            "bad-os2-win-descent",
            "OS/2.usWinDescent is 0; it should be strictly positive",
        ));
    }

    // Is hhea.ascent > 0?
    if metrics.hhea_ascent <= 0 {
        problems.push(Status::fail(
            "bad-hhea-ascent",
            &format!(
                "hhea.ascent is {}; it should be strictly positive",
                metrics.hhea_ascent
            ),
        ));
    }

    // Is hhea.descent < 0?
    if metrics.hhea_descent >= 0 {
        problems.push(Status::fail(
            "bad-hhea-descent",
            &format!(
                "hhea.descent is {}; it should be strictly negative",
                metrics.hhea_descent
            ),
        ));
    }

    // Is hhea.lineGap ≥ 0?
    if metrics.hhea_linegap < 0 {
        problems.push(Status::fail(
            "bad-hhea-linegap",
            &format!(
                "hhea.lineGap is {}; it should be non-negative",
                metrics.hhea_linegap
            ),
        ));
    }

    // ID 172: sTypoAscender - sTypoDescender ≥ unitsPerEm
    let typo_range = i32::from(metrics.os2_typo_ascender) - i32::from(metrics.os2_typo_descender);
    if typo_range < i32::from(metrics.upm) {
        let msg = format!(
            "OS/2 sTypoAscender - sTypoDescender ({typo_range}) is less than unitsPerEm ({}).",
            metrics.upm
        );
        let mut status = Status::fail("typo-range-below-upm", &msg);
        status.add_metadata(Metadata::TableProblem {
            table_tag: "OS/2".to_string(),
            field_name: Some("sTypoAscender/sTypoDescender".to_string()),
            actual: Some(json!(typo_range)),
            expected: Some(json!(format!(">= {}", metrics.upm))),
            message: msg.clone(),
        });
        problems.push(status);
    }

    let matches_typo = metrics.hhea_ascent == metrics.os2_typo_ascender
        && metrics.hhea_descent == metrics.os2_typo_descender
        && metrics.hhea_linegap == metrics.os2_typo_linegap;

    let matches_win = metrics.hhea_ascent as u16 == metrics.os2_win_ascent
        && metrics.hhea_descent.unsigned_abs() == metrics.os2_win_descent
        && metrics.hhea_linegap == 0;

    // ID 173
    if !matches_typo && !matches_win {
        let msg = format!(
            "hhea ascent/descent/lineGap ({}/{}/{}) match neither OS/2 sTypo ({}/{}/{}) nor usWin ({}/{} with lineGap 0).",
            metrics.hhea_ascent,
            metrics.hhea_descent,
            metrics.hhea_linegap,
            metrics.os2_typo_ascender,
            metrics.os2_typo_descender,
            metrics.os2_typo_linegap,
            metrics.os2_win_ascent,
            metrics.os2_win_descent
        );
        let mut status = Status::fail("hhea-matches-neither-typo-nor-win", &msg);
        status.add_metadata(Metadata::TableProblem {
            table_tag: "hhea".to_string(),
            field_name: Some("ascent/descent/lineGap".to_string()),
            actual: Some(json!([
                metrics.hhea_ascent,
                metrics.hhea_descent,
                metrics.hhea_linegap
            ])),
            expected: Some(json!("match sTypo* or usWin* with lineGap 0")),
            message: msg.clone(),
        });
        problems.push(status);
    }

    // ID 174: matches usWin only → useTypoMetrics should be false
    if matches_win && !matches_typo && use_typo {
        let msg = "hhea matches usWin* only, but OS/2.fsSelection.useTypoMetrics is set; it should be unset."
            .to_string();
        let mut status = Status::fail("use-typo-metrics-should-be-off", &msg);
        status.add_metadata(Metadata::TableProblem {
            table_tag: "OS/2".to_string(),
            field_name: Some("fsSelection.useTypoMetrics".to_string()),
            actual: Some(json!(true)),
            expected: Some(json!(false)),
            message: msg.clone(),
        });
        problems.push(status);
    }

    // ID 175: matches sTypo only → useTypoMetrics should be true
    if matches_typo && !matches_win && !use_typo {
        let msg = "hhea matches sTypo* only, but OS/2.fsSelection.useTypoMetrics is unset; it should be set."
            .to_string();
        let mut status = Status::fail("use-typo-metrics-should-be-on", &msg);
        status.add_metadata(Metadata::TableProblem {
            table_tag: "OS/2".to_string(),
            field_name: Some("fsSelection.useTypoMetrics".to_string()),
            actual: Some(json!(false)),
            expected: Some(json!(true)),
            message: msg.clone(),
        });
        problems.push(status);
    }

    // ID 176 / 176b: usWin covers head y extents
    let y_max = head.y_max();
    let y_min = head.y_min();
    if i32::from(metrics.os2_win_ascent) < i32::from(y_max) {
        let msg = format!(
            "OS/2.usWinAscent ({}) is less than head.yMax ({y_max}); glyphs may clip on Windows.",
            metrics.os2_win_ascent
        );
        let mut status = Status::fail("win-ascent-below-ymax", &msg);
        status.add_metadata(Metadata::TableProblem {
            table_tag: "OS/2".to_string(),
            field_name: Some("usWinAscent".to_string()),
            actual: Some(json!(metrics.os2_win_ascent)),
            expected: Some(json!(format!(">= {y_max}"))),
            message: msg.clone(),
        });
        problems.push(status);
    }
    let abs_ymin = y_min.unsigned_abs();
    if metrics.os2_win_descent < abs_ymin {
        let msg = format!(
            "OS/2.usWinDescent ({}) is less than abs(head.yMin) ({abs_ymin}); glyphs may clip on Windows.",
            metrics.os2_win_descent
        );
        let mut status = Status::fail("win-descent-below-ymin", &msg);
        status.add_metadata(Metadata::TableProblem {
            table_tag: "OS/2".to_string(),
            field_name: Some("usWinDescent".to_string()),
            actual: Some(json!(metrics.os2_win_descent)),
            expected: Some(json!(format!(">= {abs_ymin}"))),
            message: msg.clone(),
        });
        problems.push(status);
    }

    return_result(problems)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::vertical_metrics_sane;
    use fontspector_checkapi::{
        codetesting::{assert_pass, assert_results_contain, run_check, test_able},
        StatusCode, Testable,
    };
    use write_fonts::{
        tables::{
            head::Head,
            hhea::Hhea,
            maxp::Maxp,
            os2::{Os2, SelectionFlags},
        },
        FontBuilder,
    };

    #[test]
    fn test_vertical_metrics_sane_pass() {
        let testable = test_able("montserrat/Montserrat-Black.ttf");
        let results = run_check(vertical_metrics_sane, testable);
        assert_pass(&results);
    }

    #[test]
    fn test_vertical_metrics_sane_fail() {
        let new_hhea: Hhea = Hhea {
            ascender: 1000.into(),
            descender: (-200).into(),
            line_gap: 0.into(),
            ..Default::default()
        };

        let new_os2: Os2 = Os2 {
            us_win_ascent: 1000,
            us_win_descent: 200,
            s_typo_ascender: 1000,
            s_typo_descender: -200,
            s_typo_line_gap: 0,
            ..Default::default()
        };
        let vertical_metrics_tests = [
            (
                new_hhea.clone(),
                {
                    let mut os2 = new_os2.clone();
                    os2.us_win_descent = 0;
                    os2
                },
                Some("bad-os2-win-descent".to_string()),
            ),
            (
                new_hhea.clone(),
                {
                    let mut os2 = new_os2.clone();
                    os2.us_win_ascent = 0;
                    os2
                },
                Some("bad-os2-win-ascent".to_string()),
            ),
            (
                new_hhea.clone(),
                {
                    let mut os2 = new_os2.clone();
                    os2.s_typo_ascender = 0;
                    os2
                },
                Some("bad-os2-typo-ascender".to_string()),
            ),
            (
                new_hhea.clone(),
                {
                    let mut os2 = new_os2.clone();
                    os2.s_typo_descender = 0;
                    os2
                },
                Some("bad-os2-typo-descender".to_string()),
            ),
            (
                new_hhea.clone(),
                {
                    let mut os2 = new_os2.clone();
                    os2.s_typo_line_gap = -200;
                    os2
                },
                Some("bad-os2-typo-linegap".to_string()),
            ),
            (
                {
                    let mut hhea = new_hhea.clone();
                    hhea.line_gap = (-200).into();
                    hhea
                },
                new_os2.clone(),
                Some("bad-hhea-linegap".to_string()),
            ),
            (
                {
                    let mut hhea = new_hhea.clone();
                    hhea.ascender = 0.into();
                    hhea
                },
                new_os2.clone(),
                Some("bad-hhea-ascent".to_string()),
            ),
            (
                {
                    let mut hhea = new_hhea.clone();
                    hhea.descender = 0.into();
                    hhea
                },
                new_os2.clone(),
                Some("bad-hhea-descent".to_string()),
            ),
            (
                Hhea {
                    ascender: 900.into(),
                    descender: (-100).into(),
                    line_gap: 50.into(),
                    ..Default::default()
                },
                new_os2.clone(),
                Some("hhea-matches-neither-typo-nor-win".to_string()),
            ),
        ];
        for (hhea, os2, expected_code) in vertical_metrics_tests {
            let mut font_builder = FontBuilder::new();
            let maxp = Maxp::default();
            font_builder.add_table(&maxp).unwrap();

            let head: Head = Head {
                units_per_em: 1000,
                y_max: 800,
                y_min: -200,
                ..Default::default()
            };
            font_builder.add_table(&head).unwrap();
            font_builder.add_table(&hhea).unwrap();
            font_builder.add_table(&os2).unwrap();

            let font = font_builder.build();

            let testable = Testable::new_with_contents("demo.otf", font);
            let results = run_check(vertical_metrics_sane, testable);
            assert_results_contain(&results, StatusCode::Fail, expected_code);
        }
    }

    #[test]
    fn test_typo_range_below_upm() {
        let hhea = Hhea {
            ascender: 500.into(),
            descender: (-200).into(),
            line_gap: 0.into(),
            ..Default::default()
        };
        let os2 = Os2 {
            us_win_ascent: 500,
            us_win_descent: 200,
            s_typo_ascender: 500,
            s_typo_descender: -200,
            s_typo_line_gap: 0,
            ..Default::default()
        };
        let mut font_builder = FontBuilder::new();
        font_builder.add_table(&Maxp::default()).unwrap();
        font_builder
            .add_table(&Head {
                units_per_em: 1000,
                y_max: 400,
                y_min: -100,
                ..Default::default()
            })
            .unwrap();
        font_builder.add_table(&hhea).unwrap();
        font_builder.add_table(&os2).unwrap();
        let results = run_check(
            vertical_metrics_sane,
            Testable::new_with_contents("demo.ttf", font_builder.build()),
        );
        assert_results_contain(
            &results,
            StatusCode::Fail,
            Some("typo-range-below-upm".to_string()),
        );
    }

    fn build_metrics_font(hhea: Hhea, os2: Os2, head: Head) -> Testable {
        let mut font_builder = FontBuilder::new();
        font_builder.add_table(&Maxp::default()).unwrap();
        font_builder.add_table(&head).unwrap();
        font_builder.add_table(&hhea).unwrap();
        font_builder.add_table(&os2).unwrap();
        Testable::new_with_contents("demo.ttf", font_builder.build())
    }

    #[test]
    fn test_use_typo_metrics_should_be_off() {
        // hhea matches usWin* only, but USE_TYPO_METRICS is set.
        let hhea = Hhea {
            ascender: 800.into(),
            descender: (-200).into(),
            line_gap: 0.into(),
            ..Default::default()
        };
        let os2 = Os2 {
            us_win_ascent: 800,
            us_win_descent: 200,
            s_typo_ascender: 1000,
            s_typo_descender: -200,
            s_typo_line_gap: 0,
            fs_selection: SelectionFlags::USE_TYPO_METRICS,
            ..Default::default()
        };
        let head = Head {
            units_per_em: 1000,
            y_max: 800,
            y_min: -200,
            ..Default::default()
        };
        let results = run_check(vertical_metrics_sane, build_metrics_font(hhea, os2, head));
        assert_results_contain(
            &results,
            StatusCode::Fail,
            Some("use-typo-metrics-should-be-off".to_string()),
        );
    }

    #[test]
    fn test_use_typo_metrics_should_be_on() {
        // hhea matches sTypo* only, but USE_TYPO_METRICS is unset.
        let hhea = Hhea {
            ascender: 1000.into(),
            descender: (-200).into(),
            line_gap: 50.into(),
            ..Default::default()
        };
        let os2 = Os2 {
            us_win_ascent: 800,
            us_win_descent: 200,
            s_typo_ascender: 1000,
            s_typo_descender: -200,
            s_typo_line_gap: 50,
            ..Default::default()
        };
        let head = Head {
            units_per_em: 1000,
            y_max: 800,
            y_min: -200,
            ..Default::default()
        };
        let results = run_check(vertical_metrics_sane, build_metrics_font(hhea, os2, head));
        assert_results_contain(
            &results,
            StatusCode::Fail,
            Some("use-typo-metrics-should-be-on".to_string()),
        );
    }

    #[test]
    fn test_win_ascent_below_ymax() {
        let hhea = Hhea {
            ascender: 1000.into(),
            descender: (-200).into(),
            line_gap: 0.into(),
            ..Default::default()
        };
        let os2 = Os2 {
            us_win_ascent: 500,
            us_win_descent: 200,
            s_typo_ascender: 1000,
            s_typo_descender: -200,
            s_typo_line_gap: 0,
            fs_selection: SelectionFlags::USE_TYPO_METRICS,
            ..Default::default()
        };
        let head = Head {
            units_per_em: 1000,
            y_max: 800,
            y_min: -100,
            ..Default::default()
        };
        let results = run_check(vertical_metrics_sane, build_metrics_font(hhea, os2, head));
        assert_results_contain(
            &results,
            StatusCode::Fail,
            Some("win-ascent-below-ymax".to_string()),
        );
    }

    #[test]
    fn test_win_descent_below_ymin() {
        let hhea = Hhea {
            ascender: 1000.into(),
            descender: (-200).into(),
            line_gap: 0.into(),
            ..Default::default()
        };
        let os2 = Os2 {
            us_win_ascent: 1000,
            us_win_descent: 50,
            s_typo_ascender: 1000,
            s_typo_descender: -200,
            s_typo_line_gap: 0,
            fs_selection: SelectionFlags::USE_TYPO_METRICS,
            ..Default::default()
        };
        let head = Head {
            units_per_em: 1000,
            y_max: 800,
            y_min: -200,
            ..Default::default()
        };
        let results = run_check(vertical_metrics_sane, build_metrics_font(hhea, os2, head));
        assert_results_contain(
            &results,
            StatusCode::Fail,
            Some("win-descent-below-ymin".to_string()),
        );
    }
}
