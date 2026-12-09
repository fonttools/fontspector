use std::collections::BTreeMap;

use super::stat_constructed_name::stat_constructed_instance_name;
use fontspector_checkapi::{prelude::*, skip, testfont, FileTypeConvert};
use skrifa::MetadataProvider;

#[check(
    id = "monotype/fvar/instances",
    rationale = "
        Named instances should stay within declared fvar axis ranges, and each
        instance subfamily name should match the style name STAT would build from
        the same axis coordinates (including elidable axis value names).
    ",
    proposal = "https://github.com/Monotype/fontspector/issues/72",
    title = "Do fvar instances match STAT names and stay within the axis ranges?"
)]
fn instances(t: &Testable, _context: &Context) -> CheckFnResult {
    let f = testfont!(t);
    skip!(!f.is_variable_font(), "not-variable", "Not a variable font");

    let axis_limits: BTreeMap<String, (f32, f32)> = f
        .font()
        .axes()
        .iter()
        .map(|axis| (axis.tag().to_string(), (axis.min_value(), axis.max_value())))
        .collect();

    let mut problems = vec![];

    for (instance_name, coords) in f.named_instances() {
        for (tag, &value) in &coords {
            if let Some(&(min_v, max_v)) = axis_limits.get(tag) {
                if value < min_v || value > max_v {
                    problems.push(Status::fail(
                        "instance-coordinate-out-of-range",
                        &format!(
                            "Instance '{instance_name}' has {tag}={value}, outside fvar range [{min_v}, {max_v}]."
                        ),
                    ));
                }
            }
        }

        match stat_constructed_instance_name(&f, &coords) {
            Ok(Some(expected)) => {
                if instance_name != expected {
                    problems.push(Status::fail(
                        "instance-name-mismatch-stat",
                        &format!(
                            "Instance subfamily name '{instance_name}' does not match the name constructed from STAT ('{expected}') for the same axis coordinates."
                        ),
                    ));
                }
            }
            Ok(None) => {
                problems.push(Status::fail(
                    "instance-name-mismatch-stat",
                    &format!(
                        "Could not construct a STAT style name for instance '{instance_name}' from its axis coordinates."
                    ),
                ));
            }
            Err(e) => {
                skip!(
                    "stat-read-error",
                    &format!("Could not read STAT table: {e}")
                );
            }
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
            assert_pass, assert_results_contain, assert_skip, run_check,
            set_fvar_instance_coordinate, test_able,
        },
        StatusCode,
    };
    #[test]
    fn test_instances_pass_cabin() {
        let testable = test_able("cabinvf/Cabin[wdth,wght].ttf");
        let results = run_check(instances, testable);
        assert_pass(&results);
    }

    #[test]
    fn test_instances_skip_static() {
        let testable = test_able("mada/Mada-Regular.ttf");
        let results = run_check(instances, testable);
        assert_skip(&results);
    }

    #[test]
    fn test_instances_coordinate_out_of_range() {
        let mut testable = test_able("cabinvf/Cabin[wdth,wght].ttf");
        set_fvar_instance_coordinate(&mut testable, 0, "wght", 900.0).unwrap();
        let results = run_check(instances, testable);
        assert_results_contain(
            &results,
            StatusCode::Fail,
            Some("instance-coordinate-out-of-range".to_string()),
        );
    }

    #[test]
    fn test_instances_name_mismatch() {
        let mut testable = test_able("cabinvf/Cabin[wdth,wght].ttf");
        set_fvar_instance_coordinate(&mut testable, 0, "wght", 700.0).unwrap();
        let results = run_check(instances, testable);
        assert_results_contain(
            &results,
            StatusCode::Fail,
            Some("instance-name-mismatch-stat".to_string()),
        );
    }
}
