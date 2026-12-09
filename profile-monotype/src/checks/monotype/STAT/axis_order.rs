//
// axis_order.rs
//
// Copyright © 2026 Monotype Imaging, Inc. All rights reserved
//

use fontspector_checkapi::{prelude::*, skip, testfont, FileTypeConvert};
use skrifa::raw::TableProvider;

const MONOTYPE_AXIS_ORDER: [&str; 3] = ["wdth", "wght", "ital"];

#[check(
    id = "monotype/STAT/axis_order",
    rationale = "
        Monotype variable fonts declare STAT design axes in wdth → wght → ital order
        (by axisOrdering), matching house menu conventions.
    ",
    proposal = "https://github.com/Monotype/fontspector/issues/67",
    title = "Are STAT axes ordered wdth, wght, ital?"
)]
fn axis_order(t: &Testable, _context: &Context) -> CheckFnResult {
    let f = testfont!(t);
    let Ok(stat) = f.font().stat() else {
        skip!("no-stat", "STAT table not found");
    };
    let mut axes = stat
        .design_axes()?
        .iter()
        .map(|axis| (axis.axis_tag().to_string(), axis.axis_ordering()))
        .collect::<Vec<_>>();
    axes.sort_by_key(|(_, order)| *order);

    let tags_in_order: Vec<&str> = axes.iter().map(|(tag, _)| tag.as_str()).collect();
    let present_expected: Vec<&str> = MONOTYPE_AXIS_ORDER
        .iter()
        .copied()
        .filter(|tag| tags_in_order.contains(tag))
        .collect();
    let actual_subset: Vec<&str> = tags_in_order
        .iter()
        .copied()
        .filter(|tag| MONOTYPE_AXIS_ORDER.contains(tag))
        .collect();

    if present_expected == actual_subset {
        Ok(Status::just_one_pass())
    } else {
        Ok(Status::just_one_fail(
            "bad-axis-order",
            &format!(
                "STAT axis order by axisOrdering is [{}]; expected wdth, wght, and ital \
                 (when present) in that relative order.",
                tags_in_order.join(", ")
            ),
        ))
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::axis_order;
    use fontspector_checkapi::{
        codetesting::{assert_pass, run_check, test_able},
        FileTypeConvert, TTF,
    };
    use skrifa::raw::TableProvider;
    use write_fonts::{from_obj::ToOwnedTable, tables::stat::Stat};

    #[test]
    fn pass_cabin_wdth_wght() {
        assert_pass(&run_check(
            axis_order,
            test_able("cabinvf/Cabin[wdth,wght].ttf"),
        ));
    }

    #[test]
    fn fail_when_wght_before_wdth() {
        let mut testable = test_able("cabinvf/Cabin[wdth,wght].ttf");
        let f = TTF.from_testable(&testable).unwrap();
        let mut stat: Stat = f.font().stat().unwrap().to_owned_table();
        if stat.design_axes.len() >= 2 {
            stat.design_axes[0].axis_ordering = 1;
            stat.design_axes[1].axis_ordering = 0;
        }
        testable.set(f.rebuild_with_new_table(&stat).unwrap());
        let results = run_check(axis_order, testable);
        assert!(results
            .as_ref()
            .expect("results")
            .subresults
            .iter()
            .any(|s| s.code.as_deref() == Some("bad-axis-order")));
    }
}
