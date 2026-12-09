use fontspector_checkapi::{prelude::*, skip, testfont, FileTypeConvert};
use skrifa::raw::TableProvider;

fn approx_eq(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.0001
}

#[check(
    id = "monotype/fvar/axis_ranges",
    rationale = "
        Monotype expects registered variation axes to use conventional ranges
        and defaults: wght 1–1000 with default 400, wdth 50–200 with default 100,
        boolean ital, slnt within typographic slant conventions, and opsz default
        near text sizes for UI expectations.
    ",
    proposal = "https://github.com/Monotype/fontspector/issues/73",
    title = "Are the registered fvar axis ranges and defaults valid?"
)]
fn axis_ranges(t: &Testable, _context: &Context) -> CheckFnResult {
    let f = testfont!(t);
    skip!(!f.is_variable_font(), "not-variable", "Not a variable font");

    let is_italic = f.is_italic().unwrap_or(false);
    let post_slant = f.font().post().ok().map(|post| post.italic_angle().to_f32());

    let mut problems = vec![];

    for (tag, min_v, default_v, max_v) in f.axis_ranges() {
        match tag.as_str() {
            "wght" => {
                if min_v < 1.0 || max_v > 1000.0 {
                    problems.push(Status::fail(
                        "wght-range-invalid",
                        &format!(
                            "wght axis range [{min_v}, {max_v}] must have min ≥ 1 and max ≤ 1000."
                        ),
                    ));
                }
                if !approx_eq(default_v, 400.0) {
                    problems.push(Status::fail(
                        "wght-default-not-400",
                        &format!("wght axis default is {default_v}; expected 400."),
                    ));
                }
            }
            "wdth" => {
                if min_v < 50.0 || max_v > 200.0 {
                    problems.push(Status::fail(
                        "wdth-range-invalid",
                        &format!(
                            "wdth axis range [{min_v}, {max_v}] must have min ≥ 50 and max ≤ 200."
                        ),
                    ));
                }
                if !approx_eq(default_v, 100.0) {
                    problems.push(Status::fail(
                        "wdth-default-not-100",
                        &format!("wdth axis default is {default_v}; expected 100."),
                    ));
                }
            }
            "ital" => {
                if min_v < 0.0 || max_v > 1.0 || min_v > max_v {
                    problems.push(Status::fail(
                        "ital-range-invalid",
                        &format!("ital axis range [{min_v}, {max_v}] must stay within [0, 1]."),
                    ));
                }
                let expected_default = if is_italic { 1.0 } else { 0.0 };
                if !approx_eq(default_v, expected_default) {
                    problems.push(Status::fail(
                        "ital-default-mismatch",
                        &format!(
                            "ital axis default is {default_v}; expected {expected_default} for this font's italic posture."
                        ),
                    ));
                }
            }
            "slnt" => {
                if min_v < -90.0 || max_v > 0.0 || min_v > max_v {
                    problems.push(Status::fail(
                        "slnt-range-invalid",
                        &format!(
                            "slnt axis range [{min_v}, {max_v}] should use negative or zero slant values within [-90, 0]."
                        ),
                    ));
                }
                if let Some(angle) = post_slant {
                    if !approx_eq(default_v, angle) {
                        problems.push(Status::fail(
                            "slnt-default-mismatch-italic-angle",
                            &format!(
                                "slnt axis default is {default_v}; expected post.italicAngle ({angle})."
                            ),
                        ));
                    }
                }
            }
            "opsz" if !(9.0..=13.0).contains(&default_v) => {
                problems.push(Status::warn(
                    "opsz-default-out-of-range",
                    &format!(
                        "opsz axis default is {default_v}; expected a value between 9 and 13."
                    ),
                ));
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
    fn test_axis_ranges_wdth_default() {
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
            StatusCode::Fail,
            Some("wdth-default-not-100".to_string()),
        );
    }
}