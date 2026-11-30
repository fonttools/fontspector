use std::collections::HashMap;

use fontspector_checkapi::{prelude::*, skip, testfont, FileTypeConvert, Metadata};
use serde_json::json;
use skrifa::{
    raw::{tables::stat::AxisValue, TableProvider},
    Tag,
};

#[check(
    id = "STAT_in_statics",
    rationale = "
        Adobe feature syntax allows for the definition of a STAT table. Fonts built
        with a hand-coded STAT table in feature syntax may be built either as static
        or variable, but will end up with the same STAT table.

        This is a problem, because a STAT table which works on variable fonts
        will not be appropriate for static instances. The examples in the OpenType spec
        of non-variable fonts with a STAT table show that the table entries must be
        restricted to those entries which refer to the static font's position in
        the designspace. i.e. a Regular weight static should only have the following
        entry for the weight axis:

        ```xml
        <AxisIndex value=\"0\"/>
        <Flags value=\"2\"/>  <!-- ElidableAxisValueName -->
        <ValueNameID value=\"265\"/>  <!-- Regular -->
        <Value value=\"400.0\"/>
        ```

        However, if the STAT table intended for a variable font is compiled into a
        static, it will have many entries for this axis. In this case, Windows will
        read the first entry only, causing all instances to report themselves
        as \"Thin Condensed\".
    ",
    proposal = "https://github.com/fonttools/fontbakery/issues/4149",
    title = "Checking STAT table entries in static fonts."
)]
fn STAT_in_statics(t: &Testable, _context: &Context) -> CheckFnResult {
    let f = testfont!(t);
    skip!(!f.has_table(b"STAT"), "no-stat", "No STAT table.");
    skip!(
        f.is_variable_font(),
        "variable-font",
        "This is a variable font."
    );
    let mut counter: HashMap<Tag, usize> = HashMap::new();
    let stat = f.font().stat()?;
    let axes = stat.design_axes()?;
    if let Some(Ok(subtable)) = stat.offset_to_axis_values() {
        for axis_value in subtable.axis_values().iter().flatten() {
            match axis_value {
                AxisValue::Format1(v) => {
                    let axis_tag = axes
                        .get(v.axis_index() as usize)
                        .ok_or(FontspectorError::General(
                            "Bad axis index in avis value record".to_string(),
                        ))?
                        .axis_tag();
                    *counter.entry(axis_tag).or_insert(0) += 1;
                }
                AxisValue::Format2(v) => {
                    let axis_tag = axes
                        .get(v.axis_index() as usize)
                        .ok_or(FontspectorError::General(
                            "Bad axis index in avis value record".to_string(),
                        ))?
                        .axis_tag();
                    *counter.entry(axis_tag).or_insert(0) += 1;
                }
                AxisValue::Format3(v) => {
                    let axis_tag = axes
                        .get(v.axis_index() as usize)
                        .ok_or(FontspectorError::General(
                            "Bad axis index in avis value record".to_string(),
                        ))?
                        .axis_tag();
                    *counter.entry(axis_tag).or_insert(0) += 1;
                }
                AxisValue::Format4(v) => {
                    for axis_value in v.axis_values() {
                        let axis_tag = axes
                            .get(axis_value.axis_index() as usize)
                            .ok_or(FontspectorError::General(
                                "Bad axis index in avis value record".to_string(),
                            ))?
                            .axis_tag();
                        *counter.entry(axis_tag).or_insert(0) += 1;
                    }
                }
            }
        }
    }
    let problems: Vec<Status> = counter
        .into_iter()
        .filter(|&(_axis, count)| { count > 1 })
        .map(|(axis, count)| {
            let message = format!(
                "The STAT table has more than a single entry for the '{}' axis ({}) on this static font which will causes problems on Windows.",
                axis, count
            );
            let mut status = Status::fail("multiple-STAT-entries", &message);
            status.add_metadata(Metadata::TableProblem {
                table_tag: "STAT".to_string(),
                field_name: Some(format!("axis_{}", axis)),
                actual: Some(json!(count)),
                expected: Some(json!(1)),
                message: message.clone(),
            });
            status
        })
        .collect();
    return_result(problems)
}

#[cfg(test)]
mod tests {
    use super::STAT_in_statics;
    use fontspector_checkapi::{
        codetesting::{
            assert_messages_contain, assert_pass, assert_results_contain, assert_skip, run_check,
            test_able,
        },
        StatusCode,
    };

    #[test]
    fn test_STAT_in_statics_skip_no_stat() {
        let testable = test_able("cabin/Cabin-Regular.ttf");
        let results = run_check(STAT_in_statics, testable);
        assert_skip(&results);
        assert_results_contain(&results, StatusCode::Skip, Some("no-stat".into()));
        assert_messages_contain(&results, "No STAT table.");
    }

    #[test]
    fn test_STAT_in_statics_variable_and_axis_value_counts() {
        // Regenerate both static fixtures from the workspace root:
        // from fontTools import subset
        // from fontTools.ttLib import TTFont
        // font = TTFont("fontspector-py/data/test/varfont/RobotoSerif[GRAD,opsz,wdth,wght].ttf")
        // font.recalcTimestamp = False
        // subsetter = subset.Subsetter()
        // subsetter.populate(text="A")
        // subsetter.subset(font)
        // for tag in ("fvar", "gvar", "avar", "HVAR", "MVAR", "VVAR"):
        //     if tag in font:
        //         del font[tag]
        // font.save("resources/test/varfont/RobotoSerif-static-multiple-stat.ttf")
        // stat = font["STAT"].table
        // stat.AxisValueArray.AxisValue = stat.AxisValueArray.AxisValue[:1]
        // stat.AxisValueArray.AxisCount = 1
        // font.save("resources/test/varfont/RobotoSerif-static-single-stat.ttf")
        let variable = test_able("varfont/OpenSans[wdth,wght].ttf");
        let results = run_check(STAT_in_statics, variable);
        assert_results_contain(&results, StatusCode::Skip, Some("variable-font".into()));
        assert_messages_contain(&results, "This is a variable font.");

        let multiple = test_able("varfont/RobotoSerif-static-multiple-stat.ttf");
        let results = run_check(STAT_in_statics, multiple);
        assert_results_contain(
            &results,
            StatusCode::Fail,
            Some("multiple-STAT-entries".into()),
        );
        assert_messages_contain(&results, "'wght' axis (9)");

        let single = test_able("varfont/RobotoSerif-static-single-stat.ttf");
        assert_pass(&run_check(STAT_in_statics, single));
    }
}
