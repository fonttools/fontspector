//! Build an instance style name from STAT axis values (OpenType eliding rules).

use std::collections::BTreeMap;

use fontspector_checkapi::TestFont;
use skrifa::raw::{
    tables::stat::{AxisValue, AxisValueTableFlags},
    types::NameId,
    TableProvider,
};

fn float_eq(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.0001
}

fn format4_matches(
    stat_axis_tags: &[String],
    coords: &BTreeMap<String, f32>,
    fmt4: &skrifa::raw::tables::stat::AxisValueFormat4,
) -> bool {
    let mut stat_coord_set = BTreeMap::new();
    for av in fmt4.axis_values().iter() {
        let axis_index = av.axis_index();
        if axis_index as usize >= stat_axis_tags.len() {
            return false;
        }
        #[allow(clippy::indexing_slicing)]
        let tag = &stat_axis_tags[axis_index as usize];
        stat_coord_set.insert(tag.clone(), av.value().to_f32());
    }
    stat_coord_set == *coords
}

fn label_for_axis(
    f: &TestFont,
    stat_axis_tags: &[String],
    axis_tag: &str,
    value: f32,
    axis_values: &[AxisValue<'_>],
) -> Option<(String, bool)> {
    let axis_index = stat_axis_tags
        .iter()
        .position(|t| t == axis_tag)? as u16;
    for stat_axis_value_record in axis_values {
        let (name_id, elidable) = match stat_axis_value_record {
            AxisValue::Format1(av1) if av1.axis_index() == axis_index => {
                if !float_eq(av1.value().to_f32(), value) {
                    continue;
                }
                (
                    av1.value_name_id(),
                    av1
                        .flags()
                        .contains(AxisValueTableFlags::ELIDABLE_AXIS_VALUE_NAME),
                )
            }
            AxisValue::Format2(av2) if av2.axis_index() == axis_index => {
                if !float_eq(av2.nominal_value().to_f32(), value) {
                    continue;
                }
                (
                    av2.value_name_id(),
                    av2
                        .flags()
                        .contains(AxisValueTableFlags::ELIDABLE_AXIS_VALUE_NAME),
                )
            }
            AxisValue::Format3(av3) if av3.axis_index() == axis_index => {
                if !float_eq(av3.value().to_f32(), value) {
                    continue;
                }
                (
                    av3.value_name_id(),
                    av3
                        .flags()
                        .contains(AxisValueTableFlags::ELIDABLE_AXIS_VALUE_NAME),
                )
            }
            _ => continue,
        };
        let Some(name) = f.get_best_name(&[name_id]).filter(|s| !s.is_empty()) else {
            continue;
        };
        return Some((name, elidable));
    }
    None
}

/// Name an fvar instance location would get from STAT axis value records.
pub fn stat_constructed_instance_name(
    f: &TestFont,
    coords: &BTreeMap<String, f32>,
) -> Result<Option<String>, skrifa::raw::ReadError> {
    let stat = f.font().stat()?;
    let stat_axis_tags: Vec<String> = stat
        .design_axes()?
        .iter()
        .map(|axis| axis.axis_tag().to_string())
        .collect();
    let Some(Ok(subtable)) = stat.offset_to_axis_values() else {
        return Ok(None);
    };
    let axis_values: Vec<_> = subtable.axis_values().iter().flatten().collect();

    for axis_value in &axis_values {
        if let AxisValue::Format4(fmt4) = axis_value {
            if format4_matches(&stat_axis_tags, coords, fmt4) {
                if let Some(name) = f
                    .get_best_name(&[fmt4.value_name_id()])
                    .filter(|s| !s.is_empty())
                {
                    return Ok(Some(name));
                }
            }
        }
    }

    let mut parts = Vec::new();
    let mut wght_label: Option<String> = None;

    for axis_tag in &stat_axis_tags {
        let Some(&value) = coords.get(axis_tag) else {
            continue;
        };
        let Some((name, elidable)) =
            label_for_axis(f, &stat_axis_tags, axis_tag, value, &axis_values)
        else {
            return Ok(None);
        };
        if axis_tag == "wght" {
            wght_label = Some(name.clone());
        }
        if elidable {
            continue;
        }
        parts.push(name);
    }

    if !parts.is_empty() {
        return Ok(Some(parts.join(" ")));
    }

    if let Some(name) = wght_label {
        return Ok(Some(name));
    }

    if let Some(fallback_id) = stat.elided_fallback_name_id() {
        if let Some(name) = f.get_best_name(&[fallback_id]).filter(|s| !s.is_empty()) {
            return Ok(Some(name));
        }
    }

    Ok(f
        .get_best_name(&[NameId::SUBFAMILY_NAME])
        .filter(|s| !s.is_empty()))
}

#[allow(clippy::unwrap_used)]
#[cfg(test)]
mod tests {
    use super::*;
    use fontspector_checkapi::{codetesting::test_able, FileTypeConvert, TTF};

    #[test]
    fn cabin_regular_instance_matches_stat() {
        let testable = test_able("cabinvf/Cabin[wdth,wght].ttf");
        let f = TTF.from_testable(&testable).unwrap();
        let coords = f
            .named_instances()
            .find(|(name, _)| name == "Regular")
            .map(|(_, c)| c)
            .expect("Regular instance");
        let built = stat_constructed_instance_name(&f, &coords)
            .unwrap()
            .expect("STAT name");
        assert_eq!(built, "Regular");
    }
}