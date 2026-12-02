use std::collections::BTreeMap;

use fontspector_checkapi::{prelude::*, skip, testfont, FileTypeConvert, TestFont};

const REGULAR_COORDINATE_EXPECTATIONS: [(&str, f32); 4] = [
    ("wght", 400.0),
    ("wdth", 100.0),
    ("slnt", 0.0),
    ("ital", 0.0),
];

fn find_regular(f: TestFont) -> Option<BTreeMap<String, f32>> {
    let mut instance = f.named_instances().find(|(name, _loc)| name == "Regular");
    if instance.is_none() {
        instance = f.named_instances().find(|(name, _loc)| name == "Italic");
    }
    if instance.is_none() {
        // Should not happen but anyway
        instance = f
            .named_instances()
            .find(|(name, _loc)| name == "Regular Italic");
    }

    instance.map(|(_name, loc)| loc)
}

#[check(
    id = "opentype/fvar/regular_coords_correct",
    title = "Axes and named instances fall within correct ranges?",
    rationale = "According to the Open-Type spec's registered design-variation tags, instances in a variable font should have certain prescribed values.
        If a variable font has a 'wght' (Weight) axis, the valid coordinate range is 1-1000.
        If a variable font has a 'wdth' (Width) axis, the valid numeric range is strictly greater than zero.
        If a variable font has a 'slnt' (Slant) axis, then the coordinate of its 'Regular' instance is required to be 0.
        If a variable font has a 'ital' (Slant) axis, then the coordinate of its 'Regular' instance is required to be 0.",
    proposal = "https://github.com/fonttools/fontbakery/issues/2572"
)]
fn regular_coords_correct(t: &Testable, _context: &Context) -> CheckFnResult {
    let f = testfont!(t);
    skip!(!f.is_variable_font(), "not-variable", "Not a variable font");
    let mut problems = vec![];
    if let Some(regular_location) = find_regular(f) {
        for (axis, expected) in REGULAR_COORDINATE_EXPECTATIONS {
            if let Some(actual) = regular_location.get(axis) {
                if *actual != expected {
                    problems.push(Status::fail(
                        &format!("{axis}-not-{expected:0}"),
                        &format!(
                            "Regular instance has {axis} coordinate of {actual}, expected {expected}"
                        ),
                    ));
                }
            }
        }

        if let Some(actual) = regular_location.get("opsz") {
            if !(10.0..=16.0).contains(actual) {
                problems.push(Status::warn(
                    "opsz",
                    &format!(
                        "Regular instance has opsz coordinate of {actual}, expected between 10 and 16"
                    ),
                ));
            }
        }
    } else {
        return Ok(Status::just_one_fail(
            "no-regular-instance",
            "\"Regular\" instance not present.",
        ));
    }
    return_result(problems)
}

#[allow(clippy::unwrap_used, clippy::expect_used)]
#[cfg(test)]
mod tests {
    use super::*;
    use fontspector_checkapi::{
        codetesting::{
            assert_messages_contain, assert_pass, assert_results_contain, modify_fvar, run_check,
            set_fvar_instance_coordinate, test_able,
        },
        StatusCode,
    };
    use skrifa::raw::types::NameId;

    #[test]
    fn test_regular_coords_pass() {
        let testable = test_able("cabinvfbeta/CabinVFBeta.ttf");
        let result = run_check(regular_coords_correct, testable);
        assert_pass(&result);
    }

    #[test]
    fn test_regular_coords_skip_static() {
        let testable = test_able("source-sans-pro/TTF/SourceSansPro-Bold.ttf");
        let result = run_check(regular_coords_correct, testable);
        assert_results_contain(&result, StatusCode::Skip, Some("not-variable".to_string()));
    }

    #[test]
    fn test_regular_coords_pass_italic() {
        let testable = test_able("varfont/OpenSans-Italic[wdth,wght].ttf");
        let result = run_check(regular_coords_correct, testable);
        assert_pass(&result);
    }

    /// Rename the Regular instance to Medium (nameID 259), leaving no instance
    /// called "Regular".
    fn rename_regular_to_medium(testable: &mut Testable) {
        modify_fvar(testable, |fvar| {
            fvar.axis_instance_arrays
                .instances
                .get_mut(0)
                .unwrap()
                .subfamily_name_id = NameId::new(259);
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn test_regular_coords_wght() {
        let mut testable = test_able("cabinvfbeta/CabinVFBeta.ttf");
        assert_pass(&run_check(regular_coords_correct, testable.clone()));

        set_fvar_instance_coordinate(&mut testable, 0, "wght", 500.0).unwrap();
        let result = run_check(regular_coords_correct, testable.clone());
        assert_results_contain(&result, StatusCode::Fail, Some("wght-not-400".into()));

        rename_regular_to_medium(&mut testable);
        let result = run_check(regular_coords_correct, testable);
        assert_results_contain(
            &result,
            StatusCode::Fail,
            Some("no-regular-instance".into()),
        );
        assert_messages_contain(&result, "\"Regular\" instance not present.");
    }

    #[test]
    fn test_regular_coords_wdth() {
        let mut testable = test_able("cabinvfbeta/CabinVFBeta.ttf");
        assert_pass(&run_check(regular_coords_correct, testable.clone()));

        set_fvar_instance_coordinate(&mut testable, 0, "wdth", 0.0).unwrap();
        let result = run_check(regular_coords_correct, testable.clone());
        assert_results_contain(&result, StatusCode::Fail, Some("wdth-not-100".into()));

        rename_regular_to_medium(&mut testable);
        let result = run_check(regular_coords_correct, testable);
        assert_results_contain(
            &result,
            StatusCode::Fail,
            Some("no-regular-instance".into()),
        );
    }

    #[test]
    fn test_regular_coords_slnt_and_ital() {
        // Regenerate from the workspace root:
        // from fontTools.ttLib import TTFont
        // from fontTools.ttLib.tables._f_v_a_r import Axis
        // font = TTFont("resources/test/cabinvfbeta/CabinVFBeta.ttf")
        // font.recalcTimestamp = False
        // for i, (tag, minimum, default, maximum, label) in enumerate(
        //     [
        //         ("slnt", -10, 0, 0, "Slant"),
        //         ("ital", 0, 0, 1, "Italic"),
        //         ("opsz", 8, 12, 72, "Optical Size"),
        //     ]
        // ):
        //     axis = Axis()
        //     axis.axisTag = tag
        //     axis.minValue = minimum
        //     axis.defaultValue = default
        //     axis.maxValue = maximum
        //     axis.axisNameID = 300 + i
        //     font["fvar"].axes.append(axis)
        //     for instance in font["fvar"].instances:
        //         instance.coordinates[tag] = default
        //     font["name"].setName(label, axis.axisNameID, 3, 1, 0x409)
        // for tag in ("gvar", "avar", "HVAR", "MVAR"):
        //     if tag in font:
        //         del font[tag]
        // font.save("resources/test/cabinvfbeta/CabinVFBeta-extra-axes.ttf")
        let base = test_able("cabinvfbeta/CabinVFBeta-extra-axes.ttf");
        assert_pass(&run_check(regular_coords_correct, base.clone()));

        for (axis, bad_value) in [("slnt", 12.0), ("ital", 123.0)] {
            let mut testable = base.clone();
            set_fvar_instance_coordinate(&mut testable, 0, axis, bad_value).unwrap();
            let result = run_check(regular_coords_correct, testable.clone());
            assert_results_contain(&result, StatusCode::Fail, Some(format!("{axis}-not-0")));

            set_fvar_instance_coordinate(&mut testable, 0, axis, 0.0).unwrap();
            assert_pass(&run_check(regular_coords_correct, testable.clone()));

            rename_regular_to_medium(&mut testable);
            let result = run_check(regular_coords_correct, testable);
            assert_results_contain(
                &result,
                StatusCode::Fail,
                Some("no-regular-instance".into()),
            );
        }
    }

    #[test]
    fn test_regular_coords_opsz() {
        // CabinVFBeta-extra-axes.ttf is generated in test_regular_coords_slnt_and_ital.
        let base = test_able("cabinvfbeta/CabinVFBeta-extra-axes.ttf");

        for bad_value in [9.0, 17.0] {
            let mut testable = base.clone();
            set_fvar_instance_coordinate(&mut testable, 0, "opsz", bad_value).unwrap();
            let result = run_check(regular_coords_correct, testable);
            assert_results_contain(&result, StatusCode::Warn, Some("opsz".into()));
        }

        for good_value in [10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0] {
            let mut testable = base.clone();
            set_fvar_instance_coordinate(&mut testable, 0, "opsz", good_value).unwrap();
            assert_pass(&run_check(regular_coords_correct, testable));
        }

        let mut testable = base.clone();
        rename_regular_to_medium(&mut testable);
        let result = run_check(regular_coords_correct, testable);
        assert_results_contain(
            &result,
            StatusCode::Fail,
            Some("no-regular-instance".into()),
        );
    }
}
