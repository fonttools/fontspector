use fontspector_checkapi::{prelude::*, skip, testfont, FileTypeConvert, Metadata};
use serde_json::json;
use skrifa::raw::{tables::gasp::GaspRangeBehavior, TableProvider};

#[check(
    id = "monotype/gasp",
    rationale = "
        Beyond googlefonts/gasp (presence and 0xFFFF default flags), Monotype
        requires gasp version 1, a range keyed to head.lowestRecPPEM - 1, and
        for small ppem ranges (≤ 24) both doGray and symmetric smoothing.
    ",
    proposal = "https://github.com/Monotype/fontspector/issues/54",
    title = "Are Monotype gasp table version and ranges correct?"
)]
fn gasp(t: &Testable, _context: &Context) -> CheckFnResult {
    let f = testfont!(t);
    skip!(
        f.has_table(b"CFF ") || f.has_table(b"CFF2"),
        "not-ttf",
        "Skip Monotype gasp checks for CFF/CFF2 fonts."
    );
    skip!(
        !f.has_table(b"gasp"),
        "no-gasp",
        "No gasp table; googlefonts/gasp reports lacks-gasp."
    );

    let mut problems = vec![];
    let gasp_table = f.font().gasp()?;
    let head = f.font().head()?;

    if gasp_table.version() != 1 {
        let msg = format!(
            "gasp table version is {}; Monotype requires version 1.",
            gasp_table.version()
        );
        let mut status = Status::fail("bad-gasp-version", &msg);
        status.add_metadata(Metadata::TableProblem {
            table_tag: "gasp".to_string(),
            field_name: Some("version".to_string()),
            actual: Some(json!(gasp_table.version())),
            expected: Some(json!(1)),
            message: msg.clone(),
        });
        problems.push(status);
    }

    let expected_key = head.lowest_rec_ppem().saturating_sub(1);
    let has_expected_key = gasp_table
        .gasp_ranges()
        .iter()
        .any(|r| r.range_max_ppem == expected_key);
    if !has_expected_key {
        let msg = format!(
            "gasp has no range with rangeMaxPPEM == head.lowestRecPPEM - 1 (expected {expected_key})."
        );
        let mut status = Status::warn("gasp-range-not-lowest-rec-ppem-minus-1", &msg);
        status.add_metadata(Metadata::TableProblem {
            table_tag: "gasp".to_string(),
            field_name: Some("rangeMaxPPEM".to_string()),
            actual: Some(json!(gasp_table
                .gasp_ranges()
                .iter()
                .map(|r| r.range_max_ppem)
                .collect::<Vec<_>>())),
            expected: Some(json!(expected_key)),
            message: msg.clone(),
        });
        problems.push(status);
    }

    let needed = GaspRangeBehavior::GASP_DOGRAY | GaspRangeBehavior::GASP_SYMMETRIC_SMOOTHING;
    for range in gasp_table.gasp_ranges() {
        let max_ppem = range.range_max_ppem.get();
        if max_ppem > 24 {
            continue;
        }
        let flags = range.range_gasp_behavior.get();
        if !flags.contains(needed) {
            let msg = format!(
                "gasp range PPM <= {max_ppem}: behavior 0x{:02X} should include doGray and symmetric smoothing (0x{:02X}).",
                flags.bits(),
                needed.bits()
            );
            let mut status = Status::warn("gasp-small-ppem-flags-incomplete", &msg);
            status.add_metadata(Metadata::TableProblem {
                table_tag: "gasp".to_string(),
                field_name: Some("rangeGaspBehavior".to_string()),
                actual: Some(json!(format!("0x{:02X}", flags.bits()))),
                expected: Some(json!(format!("includes 0x{:02X}", needed.bits()))),
                message: msg.clone(),
            });
            problems.push(status);
        }
    }

    return_result(problems)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::gasp;
    use fontspector_checkapi::{
        codetesting::{assert_results_contain, assert_skip, run_check, test_able},
        StatusCode, Testable,
    };
    use write_fonts::{
        tables::{
            gasp::{Gasp, GaspRange, GaspRangeBehavior},
            head::Head,
            maxp::Maxp,
        },
        FontBuilder,
    };

    fn font_with_gasp(version: u16, lowest_rec_ppem: u16, ranges: Vec<GaspRange>) -> Testable {
        let mut builder = FontBuilder::new();
        builder.add_table(&Maxp::default()).unwrap();
        builder
            .add_table(&Head {
                lowest_rec_ppem,
                ..Default::default()
            })
            .unwrap();
        builder
            .add_table(&Gasp {
                version,
                num_ranges: ranges.len() as u16,
                gasp_ranges: ranges,
            })
            .unwrap();
        Testable::new_with_contents("demo.ttf", builder.build())
    }

    #[test]
    fn test_skip_cff() {
        let testable = test_able("source-sans-pro/OTF/SourceSansPro-Regular.otf");
        let results = run_check(gasp, testable);
        assert_skip(&results);
    }

    #[test]
    fn test_montserrat_gasp() {
        let testable = test_able("montserrat/Montserrat-Black.ttf");
        let results = run_check(gasp, testable);
        // Fixture may pass or warn on range/flags; must not fail version if version is 1.
        let worst = results.as_ref().unwrap().worst_status();
        assert!(
            worst == StatusCode::Pass || worst == StatusCode::Warn || worst == StatusCode::Info,
            "unexpected status {:?}",
            worst
        );
    }

    #[test]
    fn test_skip_missing_gasp() {
        let mut testable = test_able("mada/Mada-Regular.ttf");
        fontspector_checkapi::codetesting::remove_table(&mut testable, b"gasp");
        let results = run_check(gasp, testable);
        assert_skip(&results);
    }

    #[test]
    fn test_mada_has_gasp_runs() {
        let testable = test_able("mada/Mada-Regular.ttf");
        let results = run_check(gasp, testable);
        assert!(results.is_some());
    }

    #[test]
    fn test_bad_gasp_version() {
        let testable = font_with_gasp(
            0,
            9,
            vec![GaspRange {
                range_max_ppem: 0xFFFF,
                range_gasp_behavior: GaspRangeBehavior::GASP_DOGRAY
                    | GaspRangeBehavior::GASP_SYMMETRIC_SMOOTHING,
            }],
        );
        let results = run_check(gasp, testable);
        assert_results_contain(
            &results,
            StatusCode::Fail,
            Some("bad-gasp-version".to_string()),
        );
    }

    #[test]
    fn test_gasp_range_not_lowest_rec_ppem_minus_1() {
        let testable = font_with_gasp(
            1,
            9, // expected rangeMaxPPEM key = 8
            vec![GaspRange {
                range_max_ppem: 0xFFFF,
                range_gasp_behavior: GaspRangeBehavior::GASP_DOGRAY
                    | GaspRangeBehavior::GASP_SYMMETRIC_SMOOTHING,
            }],
        );
        let results = run_check(gasp, testable);
        assert_results_contain(
            &results,
            StatusCode::Warn,
            Some("gasp-range-not-lowest-rec-ppem-minus-1".to_string()),
        );
    }

    #[test]
    fn test_gasp_small_ppem_flags_incomplete() {
        let testable = font_with_gasp(
            1,
            9, // expected key 8 present so range warn is avoided
            vec![
                GaspRange {
                    range_max_ppem: 8,
                    range_gasp_behavior: GaspRangeBehavior::GASP_GRIDFIT,
                },
                GaspRange {
                    range_max_ppem: 0xFFFF,
                    range_gasp_behavior: GaspRangeBehavior::GASP_DOGRAY
                        | GaspRangeBehavior::GASP_SYMMETRIC_SMOOTHING,
                },
            ],
        );
        let results = run_check(gasp, testable);
        assert_results_contain(
            &results,
            StatusCode::Warn,
            Some("gasp-small-ppem-flags-incomplete".to_string()),
        );
    }
}
