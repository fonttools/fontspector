//
// flags.rs
//
// Copyright © 2026 Monotype Imaging, Inc. All rights reserved
//

use fontspector_checkapi::{prelude::*, skip, testfont, FileTypeConvert};
use skrifa::raw::{tables::stat::AxisValueTableFlags, TableProvider};

#[check(
    id = "monotype/STAT/flags",
    rationale = "
        olderSiblingFontAttribute must remain unset on STAT axis value records;
        elidable names are validated separately (microsoft/STAT_table_eliding_bit).
    ",
    proposal = "https://github.com/Monotype/fontspector/issues/70",
    title = "Is the STAT olderSiblingFontAttribute flag unset?"
)]
fn flags(t: &Testable, _context: &Context) -> CheckFnResult {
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

    let mut problems = vec![];
    for (i, value) in subtable.axis_values().iter().flatten().enumerate() {
        if value
            .flags()
            .contains(AxisValueTableFlags::OLDER_SIBLING_FONT_ATTRIBUTE)
        {
            problems.push(Status::fail(
                "older-sibling-flag-set",
                &format!(
                    "STAT axis value record {i} (format {}) has \
                     olderSiblingFontAttribute set.",
                    value.format()
                ),
            ));
        }
    }
    return_result(problems)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::flags;
    use fontspector_checkapi::{
        codetesting::{assert_pass, assert_results_contain, run_check, test_able},
        FileTypeConvert, StatusCode, TTF,
    };
    use skrifa::raw::TableProvider;
    use write_fonts::{
        from_obj::ToOwnedTable,
        tables::stat::{AxisValue as WriteAxisValue, Stat},
        types::{Fixed, NameId},
    };

    #[test]
    fn pass_cabin_vf() {
        assert_pass(&run_check(flags, test_able("cabinvf/Cabin[wdth,wght].ttf")));
    }

    #[test]
    fn fail_when_older_sibling_set() {
        let mut testable = test_able("cabinvf/Cabin[wdth,wght].ttf");
        let f = TTF.from_testable(&testable).unwrap();
        let mut stat: Stat = f.font().stat().unwrap().to_owned_table();
        if let Some(values) = stat.offset_to_axis_values.as_mut() {
            values.clear();
            values.push(
                WriteAxisValue::format_1(
                    0,
                    skrifa::raw::tables::stat::AxisValueTableFlags::OLDER_SIBLING_FONT_ATTRIBUTE,
                    NameId::from(256),
                    Fixed::from_f64(400.0),
                )
                .into(),
            );
        }
        testable.set(f.rebuild_with_new_table(&stat).unwrap());
        assert_results_contain(
            &run_check(flags, testable),
            StatusCode::Fail,
            Some("older-sibling-flag-set".to_string()),
        );
    }
}
