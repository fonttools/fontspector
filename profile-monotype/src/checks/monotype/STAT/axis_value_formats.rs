//
// axis_value_formats.rs
//
// Copyright © 2026 Monotype Imaging, Inc. All rights reserved
//
//! STAT axis value record formats aligned with FontSniffer house rules (clearance 235–238).

use fontspector_checkapi::{prelude::*, skip, testfont, FileTypeConvert};
use skrifa::raw::{tables::stat::AxisValue, TableProvider};

fn axis_index(stat_axes: &[skrifa::raw::tables::stat::AxisRecord], tag: &str) -> Option<usize> {
    stat_axes
        .iter()
        .position(|a| a.axis_tag().to_string() == tag)
}

fn record_axis_index(value: &AxisValue) -> Option<u16> {
    match value {
        AxisValue::Format1(v) => Some(v.axis_index()),
        AxisValue::Format2(v) => Some(v.axis_index()),
        AxisValue::Format3(v) => Some(v.axis_index()),
        AxisValue::Format4(_) => None,
    }
}

#[check(
    id = "monotype/STAT/axis_value_formats",
    rationale = "
        Monotype STAT payloads use format-2 ranges for intermediate stops, linked format-3
        for upright ital and for the Regular wght instance, and format-1 for italic ital.
    ",
    proposal = "https://github.com/Monotype/fontspector/issues/69",
    title = "Do STAT axis values use the expected formats and linked values?"
)]
fn axis_value_formats(t: &Testable, _context: &Context) -> CheckFnResult {
    let f = testfont!(t);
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
    let ital_idx = axis_index(&axes, "ital");
    let wght_idx = axis_index(&axes, "wght");
    let is_italic = f.is_italic().unwrap_or(false);

    let values: Vec<_> = subtable.axis_values().iter().flatten().collect();
    let mut problems = vec![];

    if let Some(ital_pos) = ital_idx {
        let ital_u16 = ital_pos as u16;
        if is_italic {
            let ok = values.iter().any(|v| match v {
                AxisValue::Format1(rec) => {
                    rec.axis_index() == ital_u16 && rec.value().to_f32() == 1.0
                }
                _ => false,
            });
            if !ok {
                problems.push(Status::fail(
                    "bad-italic-ital-value",
                    "Italic font: expected ital axisValue 1 in format 1 (single).",
                ));
            }
        } else {
            let ok = values.iter().any(|v| match v {
                AxisValue::Format3(rec) => {
                    rec.axis_index() == ital_u16
                        && rec.value().to_f32() == 0.0
                        && rec.linked_value().to_f32() == 1.0
                }
                _ => false,
            });
            if !ok {
                problems.push(Status::fail(
                    "bad-upright-ital-value",
                    "Upright font: expected ital axisValue 0, format linked (3), linkedValue 1.",
                ));
            }
        }
    }

    if let Some(wght_pos) = wght_idx {
        let wght_u16 = wght_pos as u16;
        let wght_records: Vec<(usize, &AxisValue)> = values
            .iter()
            .enumerate()
            .filter(|(_, v)| record_axis_index(v) == Some(wght_u16))
            .collect();

        if let Some((_, last)) = wght_records.last() {
            let linked_ok = match last {
                AxisValue::Format3(rec) => {
                    let name_ok = f
                        .get_best_name(&[rec.value_name_id()])
                        .is_some_and(|n| n == "Regular");
                    name_ok
                        && (rec.value().to_f32() - 400.0).abs() < 0.01
                        && (rec.linked_value().to_f32() - 700.0).abs() < 0.01
                }
                _ => false,
            };
            if !linked_ok {
                problems.push(Status::fail(
                    "bad-regular-wght-link",
                    "Last wght axisValue should be format 3 (linked) named 'Regular', value 400, linkedValue 700.",
                ));
            }
        }

        let last_wght_index = wght_records.last().map(|(i, _)| *i);
        for (i, value) in values.iter().enumerate() {
            if record_axis_index(value) != Some(wght_u16) {
                continue;
            }
            if Some(i) == last_wght_index {
                continue;
            }
            if !matches!(value, AxisValue::Format2(_)) {
                problems.push(Status::fail(
                    "axis-value-not-range-format",
                    &format!(
                        "Non-terminal wght axisValue at record {i} should use format 2 (Range)."
                    ),
                ));
            }
        }
    }

    if let Some(ital_pos) = ital_idx {
        let ital_u16 = ital_pos as u16;
        let last_indices: std::collections::HashMap<u16, usize> = {
            let mut map = std::collections::HashMap::new();
            for (i, v) in values.iter().enumerate() {
                if let Some(ax) = record_axis_index(v) {
                    map.insert(ax, i);
                }
            }
            map
        };
        for (i, value) in values.iter().enumerate() {
            let Some(ax) = record_axis_index(value) else {
                continue;
            };
            if ax == ital_u16 {
                continue;
            }
            if last_indices.get(&ax) == Some(&i) {
                continue;
            }
            if !matches!(value, AxisValue::Format2(_)) {
                problems.push(Status::fail(
                    "axis-value-not-range-format",
                    &format!(
                        "Non-terminal axisValue at record {i} (axis index {ax}) should use format 2 (Range)."
                    ),
                ));
            }
        }
    }

    return_result(problems)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::axis_value_formats;
    use fontspector_checkapi::codetesting::{run_check, test_able};

    #[test]
    fn run_on_cabin_without_panic() {
        let _ = run_check(
            axis_value_formats,
            test_able("cabinvf/Cabin[wdth,wght].ttf"),
        );
    }
}
