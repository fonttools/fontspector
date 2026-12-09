use std::collections::{HashMap, HashSet};

use super::style_names::{monotype_weight_names, monotype_width_names};
use fontspector_checkapi::{prelude::*, skip, testfont, FileTypeConvert};
use skrifa::raw::{
    tables::stat::{AxisValue, AxisValueTableFlags},
    types::{Fixed, NameId},
    TableProvider,
};

fn axis_value_axis_index(value: &AxisValue) -> Option<u16> {
    match value {
        AxisValue::Format1(v) => Some(v.axis_index()),
        AxisValue::Format2(v) => Some(v.axis_index()),
        AxisValue::Format3(v) => Some(v.axis_index()),
        AxisValue::Format4(_) => None,
    }
}

#[check(
    id = "monotype/STAT/axis_value_names",
    rationale = "
        STAT axis value records each carry a valueNameID. Resolved name strings
        should be unique across the STAT axis values subtable (global within STAT).
        Duplicate labels create ambiguous entries in application font menus.

        Records are counted in two buckets by the ELIDABLE_AXIS_VALUE_NAME flag.
        When the same resolved name appears more than once:
        - FAIL if more than one occurrence is non-elidable (regardless of whether
          any elidable duplicates also exist)
        - WARN if the name is duplicated but at most one occurrence is non-elidable
          (all elidable, or one non-elidable sharing a name with elidable ones)

        Format 3 linkedValue is a numeric style-link target only and does not
        contribute a second name. The format 3 record's own valueNameID is still
        counted like any other axis value name, except when OpenType allows a
        format 2 + format 3 pair for the same axisIndex/value with the same
        valueNameID — in that case the format 3 record is excluded from the count
        to avoid a false duplicate.
    ",
    proposal = "https://github.com/Monotype/fontspector/issues/37",
    title = "Are STAT axisValue names unique and valid Monotype style names?"
)]
#[allow(non_snake_case)]
fn axis_value_names(t: &Testable, _context: &Context) -> CheckFnResult {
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

    // OpenType allows format 2 + format 3 for the same axis value when they
    // share flags/valueNameID. Exclude those format 3 records from uniqueness.
    let format2_keys: HashSet<(u16, Fixed, NameId)> = subtable
        .axis_values()
        .iter()
        .flatten()
        .filter_map(|axis_value| match axis_value {
            AxisValue::Format2(v) => Some((v.axis_index(), v.nominal_value(), v.value_name_id())),
            _ => None,
        })
        .collect();

    let mut non_elidable_counts: HashMap<String, usize> = HashMap::new();
    let mut elidable_counts: HashMap<String, usize> = HashMap::new();
    for axis_value in subtable.axis_values().iter().flatten() {
        if let AxisValue::Format3(v) = &axis_value {
            let key = (v.axis_index(), v.value(), v.value_name_id());
            if format2_keys.contains(&key) {
                continue;
            }
        }
        let Some(name) = f.get_best_name(&[axis_value.value_name_id()]) else {
            continue;
        };
        if name.is_empty() {
            continue;
        }
        let elidable = axis_value
            .flags()
            .contains(AxisValueTableFlags::ELIDABLE_AXIS_VALUE_NAME);
        if elidable {
            *elidable_counts.entry(name).or_insert(0) += 1;
        } else {
            *non_elidable_counts.entry(name).or_insert(0) += 1;
        }
    }

    let mut names: Vec<String> = non_elidable_counts
        .keys()
        .chain(elidable_counts.keys())
        .cloned()
        .collect();
    names.sort();
    names.dedup();

    let mut problems = vec![];

    let wght_idx = stat.design_axes().ok().and_then(|axes| {
        axes.iter()
            .position(|a| a.axis_tag().to_string() == "wght")
            .map(|i| i as u16)
    });
    let wdth_idx = stat.design_axes().ok().and_then(|axes| {
        axes.iter()
            .position(|a| a.axis_tag().to_string() == "wdth")
            .map(|i| i as u16)
    });
    let ital_idx = stat.design_axes().ok().and_then(|axes| {
        axes.iter()
            .position(|a| a.axis_tag().to_string() == "ital")
            .map(|i| i as u16)
    });

    let weight_names = monotype_weight_names();
    let width_names = monotype_width_names();
    let subfamily_name = f.get_best_name(&[NameId::SUBFAMILY_NAME]);

    for axis_value in subtable.axis_values().iter().flatten() {
        if let AxisValue::Format3(v) = &axis_value {
            let key = (v.axis_index(), v.value(), v.value_name_id());
            if format2_keys.contains(&key) {
                continue;
            }
        }
        let Some(name) = f.get_best_name(&[axis_value.value_name_id()]) else {
            continue;
        };
        if name.is_empty() {
            continue;
        }
        if let Some(ax) = axis_value_axis_index(&axis_value) {
            if wght_idx == Some(ax) && !weight_names.contains(&name) {
                problems.push(Status::fail(
                    "unknown-weight-name",
                    &format!(
                        "STAT weight axis value name '{name}' is not a valid Monotype weight name."
                    ),
                ));
            }
            if wdth_idx == Some(ax) && !width_names.contains(&name) {
                problems.push(Status::fail(
                    "unknown-width-name",
                    &format!(
                        "STAT width axis value name '{name}' is not a valid Monotype width name."
                    ),
                ));
            }
            if ital_idx == Some(ax) && name != "Italic" && name != "Regular" {
                problems.push(Status::fail(
                    "bad-ital-name",
                    &format!(
                        "STAT ital axis value name is '{name}'; expected 'Italic' or 'Regular'."
                    ),
                ));
            }
            if ital_idx == Some(ax) {
                if let Some(sub) = &subfamily_name {
                    if &name != sub {
                        problems.push(Status::fail(
                            "ital-name-differs-from-subfamily",
                            &format!(
                                "STAT ital axis value name '{name}' does not match name ID 2 '{sub}'."
                            ),
                        ));
                    }
                }
            }
        }
    }

    for name in names {
        let elidable = elidable_counts.get(&name).copied().unwrap_or(0);
        let non_elidable = non_elidable_counts.get(&name).copied().unwrap_or(0);
        let count = elidable + non_elidable;
        if count <= 1 {
            continue;
        }
        if non_elidable <= 1 {
            problems.push(Status::warn(
                "duplicate-stat-axis-value-name-elidable",
                &format!(
                    "STAT axis value name '{name}' is used {count} times \
                     (including {elidable} elidable). Duplicate elidable names \
                     may still create ambiguous labels in font menus."
                ),
            ));
        } else {
            problems.push(Status::fail(
                "duplicate-stat-axis-value-name",
                &format!(
                    "STAT axis value name '{name}' is used {count} times. \
                     Duplicate names create ambiguous labels in font menus."
                ),
            ));
        }
    }
    return_result(problems)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

    use super::axis_value_names;
    use fontspector_checkapi::codetesting::{
        assert_pass, assert_results_contain, assert_skip, run_check, test_able,
    };
    use fontspector_checkapi::{FileTypeConvert, StatusCode, TTF};
    use skrifa::raw::{tables::stat::AxisValueTableFlags, TableProvider};
    use write_fonts::{
        from_obj::ToOwnedTable,
        tables::stat::{AxisValue as WriteAxisValue, Stat},
        types::{Fixed, NameId},
    };

    fn cabin_with_axis_values(axis_values: Vec<WriteAxisValue>) -> fontspector_checkapi::Testable {
        let mut testable = test_able("cabinvf/Cabin[wdth,wght].ttf");
        let f = TTF.from_testable(&testable).unwrap();
        let mut stat: Stat = f.font().stat().unwrap().to_owned_table();
        if let Some(values) = stat.offset_to_axis_values.as_mut() {
            values.clear();
            values.extend(axis_values.into_iter().map(Into::into));
        }
        testable.set(f.rebuild_with_new_table(&stat).unwrap());
        testable
    }

    fn first_axis_value_name_id(stat: &Stat) -> NameId {
        match &**stat
            .offset_to_axis_values
            .as_ref()
            .unwrap()
            .first()
            .unwrap()
        {
            WriteAxisValue::Format1(v) => v.value_name_id,
            WriteAxisValue::Format2(v) => v.value_name_id,
            WriteAxisValue::Format3(v) => v.value_name_id,
            WriteAxisValue::Format4(v) => v.value_name_id,
        }
    }

    fn set_all_axis_value_name_ids(stat: &mut Stat, name_id: NameId) {
        if let Some(values) = stat.offset_to_axis_values.as_mut() {
            for value in values.iter_mut() {
                match &mut **value {
                    WriteAxisValue::Format1(v) => v.value_name_id = name_id,
                    WriteAxisValue::Format2(v) => v.value_name_id = name_id,
                    WriteAxisValue::Format3(v) => v.value_name_id = name_id,
                    WriteAxisValue::Format4(v) => v.value_name_id = name_id,
                }
            }
        }
    }

    fn set_all_axis_value_flags(stat: &mut Stat, flags: AxisValueTableFlags) {
        if let Some(values) = stat.offset_to_axis_values.as_mut() {
            for value in values.iter_mut() {
                match &mut **value {
                    WriteAxisValue::Format1(v) => v.flags = flags,
                    WriteAxisValue::Format2(v) => v.flags = flags,
                    WriteAxisValue::Format3(v) => v.flags = flags,
                    WriteAxisValue::Format4(v) => v.flags = flags,
                }
            }
        }
    }

    fn set_first_axis_value_flags(stat: &mut Stat, flags: AxisValueTableFlags) {
        if let Some(values) = stat.offset_to_axis_values.as_mut() {
            if let Some(value) = values.first_mut() {
                match &mut **value {
                    WriteAxisValue::Format1(v) => v.flags = flags,
                    WriteAxisValue::Format2(v) => v.flags = flags,
                    WriteAxisValue::Format3(v) => v.flags = flags,
                    WriteAxisValue::Format4(v) => v.flags = flags,
                }
            }
        }
    }

    fn cabin_with_shared_axis_value_name(
        name_flags: AxisValueTableFlags,
    ) -> fontspector_checkapi::Testable {
        let mut testable = test_able("cabinvf/Cabin[wdth,wght].ttf");
        let f = TTF.from_testable(&testable).unwrap();
        let mut stat: Stat = f.font().stat().unwrap().to_owned_table();
        let shared_name_id = first_axis_value_name_id(&stat);
        set_all_axis_value_name_ids(&mut stat, shared_name_id);
        set_all_axis_value_flags(&mut stat, name_flags);
        testable.set(f.rebuild_with_new_table(&stat).unwrap());
        testable
    }

    #[test]
    fn test_stat_axis_value_names_skip_no_stat() {
        let testable = test_able("montserrat/Montserrat-Regular.ttf");
        let results = run_check(axis_value_names, testable);
        assert_results_contain(&results, StatusCode::Skip, Some("no-stat".to_string()));
    }

    #[test]
    fn test_stat_axis_value_names_no_fail_on_cabin_vf() {
        let results = run_check(axis_value_names, test_able("cabinvf/Cabin[wdth,wght].ttf"));
        let subresults = &results.as_ref().expect("results").subresults;
        assert!(
            !subresults.iter().any(|s| s.severity == StatusCode::Fail),
            "Cabin VF may WARN on elidable duplicates but must not FAIL house name rules"
        );
    }

    #[test]
    fn test_stat_axis_value_names_duplicate_non_elidable_fail() {
        let testable = cabin_with_shared_axis_value_name(AxisValueTableFlags::empty());
        let results = run_check(axis_value_names, testable);
        assert_results_contain(
            &results,
            StatusCode::Fail,
            Some("duplicate-stat-axis-value-name".to_string()),
        );
    }

    #[test]
    fn test_stat_axis_value_names_duplicate_elidable_warn() {
        let testable =
            cabin_with_shared_axis_value_name(AxisValueTableFlags::ELIDABLE_AXIS_VALUE_NAME);
        let results = run_check(axis_value_names, testable);
        assert_results_contain(
            &results,
            StatusCode::Warn,
            Some("duplicate-stat-axis-value-name-elidable".to_string()),
        );
    }

    #[test]
    fn test_stat_axis_value_names_duplicate_mixed_non_elidable_fail() {
        // More than one non-elidable share the name (plus one elidable) → FAIL,
        // regardless of the elidable duplicate.
        let mut testable = test_able("cabinvf/Cabin[wdth,wght].ttf");
        let f = TTF.from_testable(&testable).unwrap();
        let mut stat: Stat = f.font().stat().unwrap().to_owned_table();
        let shared_name_id = first_axis_value_name_id(&stat);
        set_all_axis_value_name_ids(&mut stat, shared_name_id);
        set_all_axis_value_flags(&mut stat, AxisValueTableFlags::empty());
        set_first_axis_value_flags(&mut stat, AxisValueTableFlags::ELIDABLE_AXIS_VALUE_NAME);
        testable.set(f.rebuild_with_new_table(&stat).unwrap());

        let results = run_check(axis_value_names, testable);
        assert_results_contain(
            &results,
            StatusCode::Fail,
            Some("duplicate-stat-axis-value-name".to_string()),
        );
    }

    #[test]
    fn test_stat_axis_value_names_skip_no_axis_values() {
        let mut testable = test_able("cabinvf/Cabin[wdth,wght].ttf");
        let f = TTF.from_testable(&testable).unwrap();
        let mut stat: Stat = f.font().stat().unwrap().to_owned_table();
        stat.offset_to_axis_values = Default::default();
        testable.set(f.rebuild_with_new_table(&stat).unwrap());

        let results = run_check(axis_value_names, testable);
        assert_skip(&results);
        assert_results_contain(
            &results,
            StatusCode::Skip,
            Some("no-axis-values".to_string()),
        );
    }

    #[test]
    fn test_stat_axis_value_names_format2_format3_same_value_pass() {
        // OpenType allows format 2 + format 3 for the same axis value with the
        // same valueNameID; the format 3 record should not count as a duplicate.
        let probe = test_able("cabinvf/Cabin[wdth,wght].ttf");
        let f = TTF.from_testable(&probe).unwrap();
        let stat: Stat = f.font().stat().unwrap().to_owned_table();
        let name_id = first_axis_value_name_id(&stat);
        let flags = AxisValueTableFlags::empty();
        let value = Fixed::from_f64(400.0);

        let testable = cabin_with_axis_values(vec![
            WriteAxisValue::format_2(
                0,
                flags,
                name_id,
                value,
                Fixed::from_f64(1.0),
                Fixed::from_f64(500.0),
            ),
            WriteAxisValue::format_3(0, flags, name_id, value, Fixed::from_f64(700.0)),
        ]);
        let results = run_check(axis_value_names, testable);
        assert_pass(&results);
    }

    #[test]
    fn test_stat_axis_value_names_format3_without_matching_format2_still_counted() {
        // Format 3 with no matching format 2 still counts toward uniqueness.
        let probe = test_able("cabinvf/Cabin[wdth,wght].ttf");
        let f = TTF.from_testable(&probe).unwrap();
        let stat: Stat = f.font().stat().unwrap().to_owned_table();
        let name_id = first_axis_value_name_id(&stat);
        let flags = AxisValueTableFlags::empty();

        let testable = cabin_with_axis_values(vec![
            WriteAxisValue::format_1(0, flags, name_id, Fixed::from_f64(400.0)),
            WriteAxisValue::format_3(
                0,
                flags,
                name_id,
                Fixed::from_f64(300.0),
                Fixed::from_f64(700.0),
            ),
        ]);
        let results = run_check(axis_value_names, testable);
        assert_results_contain(
            &results,
            StatusCode::Fail,
            Some("duplicate-stat-axis-value-name".to_string()),
        );
    }
}
