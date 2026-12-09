use fontspector_checkapi::{prelude::*, skip, testfont, FileTypeConvert};
use skrifa::raw::{types::NameId, TableProvider};

fn approx_eq(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.0001
}

fn subfamily_contains_italic(f: &fontspector_checkapi::TestFont) -> bool {
    f.get_best_name(&[NameId::SUBFAMILY_NAME])
        .is_some_and(|s| s.contains("Italic"))
}

/// FontSniffer `check_FvarTable` — `slnt` uses the ±90° corridor (min field toward backslant, max toward italic).
fn check_slnt_axis_range(min_v: f32, max_v: f32) -> Option<String> {
    const BACKSLANT: f32 = 90.0;
    const UPRIGHT: f32 = 0.0;
    const ITALIC_END: f32 = -90.0;

    let sniffer_min_ok = (UPRIGHT..=BACKSLANT).contains(&min_v);
    // `0 <= max <= -90` in Python is empty; Sniffer intent is italic endpoint in [−90°, 0°].
    let sniffer_max_ok = (ITALIC_END..=UPRIGHT).contains(&max_v);

    if sniffer_min_ok && sniffer_max_ok {
        return None;
    }

    // Common fvar layout: both endpoints on the italic side, min ≤ max (e.g. −10 … 0).
    let conventional_ok = (ITALIC_END..=UPRIGHT).contains(&min_v)
        && (ITALIC_END..=UPRIGHT).contains(&max_v)
        && min_v <= max_v;

    if conventional_ok {
        return None;
    }

    Some(format!(
        "slnt axis minValue '{min_v}' must be between '{UPRIGHT}' and '{BACKSLANT}', and maxValue '{max_v}' must be between '{ITALIC_END}' and '{UPRIGHT}' (FontSniffer fvar/slnt corridor)."
    ))
}

fn push_default_out_of_range(
    problems: &mut Vec<Status>,
    tag: &str,
    default_v: f32,
    expected_lo: f32,
    expected_hi: f32,
    code: &str,
    fail_only_for_wght_400: bool,
) {
    if (expected_lo..=expected_hi).contains(&default_v) {
        return;
    }
    let msg = if approx_eq(expected_lo, expected_hi) {
        format!("{tag} axis default is {default_v}; expected {expected_lo}.")
    } else {
        format!("{tag} axis default is {default_v}; expected a value between {expected_lo} and {expected_hi}.")
    };
    let use_fail = tag == "wght" && fail_only_for_wght_400 && approx_eq(expected_lo, 400.0);
    if use_fail {
        problems.push(Status::fail(code, &msg));
    } else {
        problems.push(Status::warn(code, &msg));
    }
}

#[check(
    id = "monotype/fvar/axis_ranges",
    rationale = "
        Mirrors FontSniffer `check_FvarTable` registered-axis min/max/default rules
        (wght, wdth, ital, slnt, opsz).
    ",
    proposal = "https://github.com/Monotype/fontspector/issues/73",
    title = "Are the registered fvar axis ranges and defaults valid?"
)]
fn axis_ranges(t: &Testable, _context: &Context) -> CheckFnResult {
    let f = testfont!(t);
    skip!(!f.is_variable_font(), "not-variable", "Not a variable font");

    let italic_in_nid2 = subfamily_contains_italic(&f);
    let mut problems = vec![];

    for (tag, min_v, default_v, max_v) in f.axis_ranges() {
        match tag.as_str() {
            "wght" => {
                if min_v < 1.0 {
                    problems.push(Status::fail(
                        "wght-range-invalid",
                        &format!("wght axis minValue '{min_v}' must be greater or equal '1'."),
                    ));
                }
                if max_v > 1000.0 {
                    problems.push(Status::fail(
                        "wght-range-invalid",
                        &format!("wght axis maxValue '{max_v}' must be smaller or equal '1000'."),
                    ));
                }
                push_default_out_of_range(
                    &mut problems,
                    "wght",
                    default_v,
                    400.0,
                    400.0,
                    "wght-default-not-400",
                    true,
                );
            }
            "wdth" => {
                if min_v < 50.0 {
                    problems.push(Status::fail(
                        "wdth-range-invalid",
                        &format!("wdth axis minValue '{min_v}' must be greater or equal '50'."),
                    ));
                }
                if max_v > 200.0 {
                    problems.push(Status::fail(
                        "wdth-range-invalid",
                        &format!("wdth axis maxValue '{max_v}' must be smaller or equal '200'."),
                    ));
                }
                push_default_out_of_range(
                    &mut problems,
                    "wdth",
                    default_v,
                    100.0,
                    100.0,
                    "wdth-default-not-100",
                    false,
                );
            }
            "ital" => {
                if min_v < 0.0 {
                    problems.push(Status::fail(
                        "ital-range-invalid",
                        &format!("ital axis minValue '{min_v}' must be greater or equal '0'."),
                    ));
                }
                if max_v > 1.0 {
                    problems.push(Status::fail(
                        "ital-range-invalid",
                        &format!("ital axis maxValue '{max_v}' must be smaller or equal '1'."),
                    ));
                }
                let expected_default = if italic_in_nid2 { 1.0 } else { 0.0 };
                if !approx_eq(default_v, expected_default) {
                    problems.push(Status::warn(
                        "ital-default-mismatch",
                        &format!(
                            "ital axis default is {default_v}; expected {expected_default} (FontSniffer: 'Italic' in name ID 2 → 1, else 0)."
                        ),
                    ));
                }
            }
            "slnt" => {
                if let Some(msg) = check_slnt_axis_range(min_v, max_v) {
                    problems.push(Status::fail("slnt-range-invalid", &msg));
                }
                match f.font().post() {
                    Ok(post) => {
                        let angle = post.italic_angle().to_f32();
                        if !approx_eq(default_v, angle) {
                            problems.push(Status::fail(
                                "slnt-default-mismatch-italic-angle",
                                &format!(
                                    "slnt axis defaultValue '{default_v}' must equal post table italicAngle '{angle}'."
                                ),
                            ));
                        }
                    }
                    Err(_) => {
                        problems.push(Status::fail(
                            "slnt-default-mismatch-italic-angle",
                            "Cannot compare slnt default to post.italicAngle: post table missing.",
                        ));
                    }
                }
            }
            "opsz" => {
                if min_v < 0.0 {
                    problems.push(Status::fail(
                        "opsz-range-invalid",
                        &format!("opsz axis minValue '{min_v}' must be greater or equal '0'."),
                    ));
                }
                push_default_out_of_range(
                    &mut problems,
                    "opsz",
                    default_v,
                    9.0,
                    13.0,
                    "opsz-default-out-of-range",
                    false,
                );
            }
            _ => {}
        }
    }

    return_result(problems)
}

#[allow(clippy::unwrap_used, clippy::expect_used)]
#[cfg(test)]
mod tests {
    use super::*;
    use fontspector_checkapi::{
        codetesting::{assert_pass, assert_results_contain, modify_fvar, run_check, test_able},
        StatusCode,
    };
    use skrifa::Tag;

    #[test]
    fn test_axis_ranges_cabin_pass() {
        let testable = test_able("cabinvf/Cabin[wdth,wght].ttf");
        assert_pass(&run_check(axis_ranges, testable));
    }

    #[test]
    fn test_axis_ranges_wght_invalid() {
        let mut testable = test_able("cabinvf/Cabin[wdth,wght].ttf");
        modify_fvar(&mut testable, |fvar| {
            let axis = fvar
                .axis_instance_arrays
                .axes
                .iter_mut()
                .find(|a| a.axis_tag == Tag::new(b"wght"))
                .unwrap();
            axis.min_value = write_fonts::types::Fixed::from_f64(0.0);
            Ok(())
        })
        .unwrap();
        assert_results_contain(
            &run_check(axis_ranges, testable),
            StatusCode::Fail,
            Some("wght-range-invalid".to_string()),
        );
    }

    #[test]
    fn test_axis_ranges_wdth_default_warns_like_sniffer() {
        let mut testable = test_able("cabinvf/Cabin[wdth,wght].ttf");
        modify_fvar(&mut testable, |fvar| {
            let axis = fvar
                .axis_instance_arrays
                .axes
                .iter_mut()
                .find(|a| a.axis_tag == Tag::new(b"wdth"))
                .unwrap();
            axis.default_value = write_fonts::types::Fixed::from_f64(99.0);
            Ok(())
        })
        .unwrap();
        assert_results_contain(
            &run_check(axis_ranges, testable),
            StatusCode::Warn,
            Some("wdth-default-not-100".to_string()),
        );
    }

    #[test]
    fn test_slnt_conventional_negative_range_passes() {
        assert!(check_slnt_axis_range(-10.0, 0.0).is_none());
    }

    #[test]
    fn test_slnt_sniffer_backslant_corridor_passes() {
        assert!(check_slnt_axis_range(30.0, -20.0).is_none());
    }

    #[test]
    fn test_slnt_range_invalid() {
        assert!(check_slnt_axis_range(100.0, 5.0).is_some());
    }
}
