//
// axis_value_ranges.rs
//
// Copyright © 2026 Monotype Imaging, Inc. All rights reserved
//

use fontspector_checkapi::{prelude::*, skip, testfont, FileTypeConvert};
use skrifa::raw::{tables::stat::AxisValue, types::Fixed, TableProvider};
use skrifa::MetadataProvider;

use super::style_names::weight_class_for_style_name;

const NEG_INF: f32 = -32768.0;
const POS_INF: f32 = 32767.0;

fn axis_index(stat_axes: &[skrifa::raw::tables::stat::AxisRecord], tag: &str) -> Option<usize> {
    stat_axes.iter().position(|a| a.axis_tag() == tag)
}

fn fvar_limits(f: &fontspector_checkapi::TestFont, tag: &str) -> Option<(f32, f32)> {
    f.font()
        .axes()
        .iter()
        .find(|a| a.tag() == tag)
        .map(|a| (a.min_value(), a.max_value()))
}

fn is_infinity(v: f32) -> bool {
    (v - NEG_INF).abs() < 1.0 || (v - POS_INF).abs() < 1.0
}

#[check(
    id = "monotype/STAT/axis_value_ranges",
    rationale = "
        STAT range records should stay within fvar min/max, weight nominals should match
        Monotype weight classes, and ranges on each axis must not overlap.
    ",
    proposal = "https://github.com/Monotype/fontspector/issues/71",
    title = "Are STAT axis value ranges valid and non-overlapping?"
)]
fn axis_value_ranges(t: &Testable, _context: &Context) -> CheckFnResult {
    let f = testfont!(t);
    skip!(
        !f.is_variable_font(),
        "not-variable",
        "Font is not a variable font"
    );
    let Ok(stat) = f.font().stat() else {
        skip!("no-stat", "STAT table not found");
    };
    let Some(Ok(subtable)) = stat.offset_to_axis_values() else {
        return Ok(Status::just_one_skip(
            "no-axis-values",
            "STAT table has no axis values",
        ));
    };

    let axes = stat.design_axes()?;
    let wght_idx = axis_index(axes, "wght").map(|i| i as u16);
    let values: Vec<_> = subtable.axis_values().iter().flatten().collect();
    let mut problems = vec![];

    for value in &values {
        let AxisValue::Format2(rec) = value else {
            continue;
        };
        let ax = rec.axis_index();
        let tag = axes
            .get(ax as usize)
            .map(|a| a.axis_tag().to_string())
            .unwrap_or_default();
        let min_v = rec.range_min_value().to_f32();
        let max_v = rec.range_max_value().to_f32();

        if let Some((fvar_min, fvar_max)) = fvar_limits(&f, &tag) {
            if !is_infinity(min_v) && min_v < fvar_min {
                problems.push(Status::fail(
                    "range-min-below-fvar-min",
                    &format!(
                        "Axis '{tag}' STAT rangeMinValue {min_v} is below fvar minValue {fvar_min}."
                    ),
                ));
            }
            if !is_infinity(max_v) && max_v > fvar_max {
                problems.push(Status::fail(
                    "range-max-above-fvar-max",
                    &format!(
                        "Axis '{tag}' STAT rangeMaxValue {max_v} is above fvar maxValue {fvar_max}."
                    ),
                ));
            }
        }

        if Some(ax) == wght_idx {
            if let Some(name) = f.get_best_name(&[rec.value_name_id()]) {
                if let Some(expected_class) = weight_class_for_style_name(&name) {
                    let nominal = rec.nominal_value().to_f32();
                    if (nominal - expected_class as f32).abs() > 0.01 {
                        problems.push(Status::fail(
                            "weight-value-outside-class-range",
                            &format!(
                                "Weight axis value '{name}' has nominal {nominal}; expected \
                                 Monotype weight class {expected_class}."
                            ),
                        ));
                    }
                }
            }
        }
    }

    for ax in 0..axes.len() as u16 {
        let mut ranges: Vec<(Fixed, Fixed)> = values
            .iter()
            .filter_map(|v| match v {
                AxisValue::Format2(r) if r.axis_index() == ax => {
                    Some((r.range_min_value(), r.range_max_value()))
                }
                _ => None,
            })
            .collect();
        ranges.sort_by_key(|(min, _)| min.to_bits());
        for pair in ranges.windows(2) {
            let (Some(left), Some(right)) = (pair.first(), pair.get(1)) else {
                continue;
            };
            let (_, max_a) = left;
            let (min_b, _) = right;
            if max_a.to_f32() > min_b.to_f32() {
                problems.push(Status::fail(
                    "overlapping-axis-value-ranges",
                    &format!("Overlapping STAT format-2 ranges on axis index {ax}."),
                ));
                break;
            }
        }
    }

    return_result(problems)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::axis_value_ranges;
    use fontspector_checkapi::codetesting::{run_check, test_able};

    #[test]
    fn run_on_cabin_without_panic() {
        let _ = run_check(axis_value_ranges, test_able("cabinvf/Cabin[wdth,wght].ttf"));
    }
}
