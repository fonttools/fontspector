//
// axis_names_registered.rs
//
// Copyright © 2026 Monotype Imaging, Inc. All rights reserved
//

use fontspector_checkapi::{prelude::*, skip, testfont, FileTypeConvert};
use skrifa::raw::TableProvider;

const REGISTERED_AXIS_NAMES: &[(&str, &str)] = &[
    ("ital", "Italic"),
    ("opsz", "Optical Size"),
    ("slnt", "Slant"),
    ("wdth", "Width"),
    ("wght", "Weight"),
];

#[check(
    id = "monotype/STAT/axis_names_registered",
    rationale = "
        For registered OpenType variation axes, the STAT axis name string should match
        the name in the OpenType specification axis registry.
    ",
    proposal = "https://github.com/Monotype/fontspector/issues/66",
    title = "Do STAT axis names match the registered axis names?"
)]
fn axis_names_registered(t: &Testable, _context: &Context) -> CheckFnResult {
    let f = testfont!(t);
    let Ok(stat) = f.font().stat() else {
        skip!("no-stat", "STAT table not found");
    };

    let mut problems = vec![];
    for axis in stat.design_axes()?.iter() {
        let tag = axis.axis_tag().to_string();
        let Some((_, registered)) = REGISTERED_AXIS_NAMES.iter().find(|(t, _)| *t == tag) else {
            continue;
        };
        let Some(name) = f.get_best_name(&[axis.axis_name_id()]) else {
            problems.push(Status::fail(
                "unregistered-axis-name",
                &format!("STAT axis '{tag}' has no resolvable axis name."),
            ));
            continue;
        };
        if name != *registered {
            problems.push(Status::fail(
                "unregistered-axis-name",
                &format!(
                    "STAT axis '{tag}' name is '{name}'; expected registered name '{registered}'."
                ),
            ));
        }
    }
    return_result(problems)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::axis_names_registered;
    use fontspector_checkapi::{
        codetesting::{assert_pass, assert_results_contain, run_check, test_able},
        FileTypeConvert, StatusCode, TTF,
    };
    use skrifa::raw::TableProvider;
    use write_fonts::types::NameId;
    use write_fonts::{from_obj::ToOwnedTable, tables::stat::Stat};

    #[test]
    fn pass_cabin_vf() {
        assert_pass(&run_check(
            axis_names_registered,
            test_able("cabinvf/Cabin[wdth,wght].ttf"),
        ));
    }

    #[test]
    fn fail_wrong_wght_name() {
        let mut testable = test_able("cabinvf/Cabin[wdth,wght].ttf");
        let f = TTF.from_testable(&testable).unwrap();
        let mut stat: Stat = f.font().stat().unwrap().to_owned_table();
        for axis in stat.design_axes.iter_mut() {
            if axis.axis_tag == write_fonts::types::Tag::new(b"wght") {
                axis.axis_name_id = NameId::from(9999);
            }
        }
        testable.set(f.rebuild_with_new_table(&stat).unwrap());
        assert_results_contain(
            &run_check(axis_names_registered, testable),
            StatusCode::Fail,
            Some("unregistered-axis-name".to_string()),
        );
    }
}
