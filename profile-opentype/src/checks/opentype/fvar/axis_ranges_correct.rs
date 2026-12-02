use fontspector_checkapi::{prelude::*, skip, testfont, FileTypeConvert};
use skrifa::MetadataProvider;

#[check(
    id = "opentype/fvar/axis_ranges_correct",
    title = "Axes and named instances fall within correct ranges?",
    rationale = "According to the Open-Type spec's registered design-variation tags, instances in a variable font should have certain prescribed values.
        If a variable font has a 'wght' (Weight) axis, the valid coordinate range is 1-1000.
        If a variable font has a 'wdth' (Width) axis, the valid numeric range is strictly greater than zero.
        If a variable font has a 'slnt' (Slant) axis, then the coordinate of its 'Regular' instance is required to be 0.
        If a variable font has a 'ital' (Slant) axis, then the coordinate of its 'Regular' instance is required to be 0.",
    proposal = "https://github.com/fonttools/fontbakery/issues/2572"
)]
fn axis_ranges_correct(t: &Testable, _context: &Context) -> CheckFnResult {
    let f = testfont!(t);
    skip!(!f.is_variable_font(), "not-variable", "Not a variable font");

    let mut problems = vec![];
    for (name, location) in f.named_instances() {
        if let Some(wght) = location.get("wght") {
            if !(1.0..=1000.0).contains(wght) {
                problems.push(Status::fail(
                    "wght-out-of-range",
                    &format!(
                        "Instance {name} has wght coordinate of {wght}, expected between 1 and 1000"
                    ),
                ));
            }
        }
        if let Some(wdth) = location.get("wdth") {
            if *wdth < 1.0 {
                problems.push(Status::fail(
                    "wdth-out-of-range",
                    &format!("Instance {name} has wdth coordinate of {wdth}, expected at least 1"),
                ));
            }
            if *wdth > 1000.0 {
                problems.push(Status::warn(
                    "wdth-greater-than-1000",
                    &format!(
                        "Instance {name} has wdth coordinate of {wdth}, which is valid but unusual"
                    ),
                ));
            }
        }
    }

    let axes = f.font().axes();
    if let Some(ital) = axes.iter().find(|axis| axis.tag() == "ital") {
        if !(ital.min_value() == 0.0 && ital.max_value() == 1.0) {
            problems.push(Status::fail(
                "invalid-ital-range",
                &format!(
                    "The range of values for the \"ital\" axis in this font is {} to {}.
                    The italic axis range must be 0 to 1, where Roman is 0 and Italic 1.
                    If you prefer a bigger variation range consider using the \"Slant\" axis instead of \"Italic\".",
                    ital.min_value(), ital.max_value()
                ),
            ));
        }
    }

    if let Some(slnt) = axes.iter().find(|axis| axis.tag() == "slnt") {
        if !(slnt.min_value() < 0.0 && slnt.max_value() >= 0.0) {
            problems.push(Status::warn(
                "unusual-slnt-range",
                &format!(
                    "The range of values for the \"slnt\" axis in this font only allows positive coordinates (from {} to {}),
                    indicating that this may be a back slanted design, which is rare. If that's not the case, then
                    the \"slnt\" axis should be a range of negative values instead.",
                    slnt.min_value(), slnt.max_value()
                ),
            ));
        }
    }
    return_result(problems)
}

#[allow(clippy::unwrap_used, clippy::expect_used)]
#[cfg(test)]
mod tests {
    use super::*;
    use fontspector_checkapi::{
        codetesting::{
            assert_pass, assert_results_contain, modify_fvar, run_check,
            set_fvar_instance_coordinate, test_able,
        },
        StatusCode,
    };
    use skrifa::Tag;

    #[test]
    fn test_axis_ranges_pass() {
        let testable = test_able("cabinvfbeta/CabinVFBeta.ttf");
        let result = run_check(axis_ranges_correct, testable);
        assert_pass(&result);
    }

    #[test]
    fn test_axis_ranges_unusual_slnt() {
        let testable = test_able("varfont/inter/Inter[slnt,wght].ttf");
        let result = run_check(axis_ranges_correct, testable);
        assert_results_contain(
            &result,
            StatusCode::Warn,
            Some("unusual-slnt-range".to_string()),
        );
    }

    #[test]
    fn test_axis_ranges_wght() {
        let mut testable = test_able("cabinvfbeta/CabinVFBeta.ttf");
        assert_pass(&run_check(axis_ranges_correct, testable.clone()));

        set_fvar_instance_coordinate(&mut testable, 0, "wght", 0.0).unwrap();
        let result = run_check(axis_ranges_correct, testable.clone());
        assert_results_contain(&result, StatusCode::Fail, Some("wght-out-of-range".into()));

        set_fvar_instance_coordinate(&mut testable, 0, "wght", 1001.0).unwrap();
        let result = run_check(axis_ranges_correct, testable);
        assert_results_contain(&result, StatusCode::Fail, Some("wght-out-of-range".into()));
    }

    #[test]
    fn test_axis_ranges_wdth() {
        let mut testable = test_able("cabinvfbeta/CabinVFBeta.ttf");
        assert_pass(&run_check(axis_ranges_correct, testable.clone()));

        set_fvar_instance_coordinate(&mut testable, 0, "wdth", 0.0).unwrap();
        let result = run_check(axis_ranges_correct, testable.clone());
        assert_results_contain(&result, StatusCode::Fail, Some("wdth-out-of-range".into()));

        set_fvar_instance_coordinate(&mut testable, 0, "wdth", 1001.0).unwrap();
        let result = run_check(axis_ranges_correct, testable);
        assert_results_contain(
            &result,
            StatusCode::Warn,
            Some("wdth-greater-than-1000".into()),
        );
    }

    #[test]
    fn test_axis_ranges_slnt_fixed() {
        let mut testable = test_able("varfont/inter/Inter[slnt,wght].ttf");
        modify_fvar(&mut testable, |fvar| {
            let axis = fvar
                .axis_instance_arrays
                .axes
                .iter_mut()
                .find(|axis| axis.axis_tag == Tag::new(b"slnt"))
                .unwrap();
            let (min_value, max_value) = (axis.min_value, axis.max_value);
            axis.min_value = -max_value;
            axis.max_value = -min_value;
            Ok(())
        })
        .unwrap();
        assert_pass(&run_check(axis_ranges_correct, testable));
    }
}
