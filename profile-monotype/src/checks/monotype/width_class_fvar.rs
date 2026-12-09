use fontspector_checkapi::{prelude::*, skip, testfont, FileTypeConvert, Metadata};
use serde_json::json;
use skrifa::raw::TableProvider;

/// `fonttoolkit.data.style_attributes.width_classes_static_to_var` /
/// FontSniffer `check_OS2` variable-font `wdth` rule.
fn wdth_default_for_us_width_class(us_width_class: u16) -> Option<f32> {
    match us_width_class {
        1 => Some(50.0),
        2 => Some(62.5),
        3 => Some(75.0),
        4 => Some(87.5),
        5 => Some(100.0),
        6 => Some(112.5),
        7 => Some(125.0),
        8 => Some(150.0),
        9 => Some(200.0),
        _ => None,
    }
}

fn approx_eq(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.0001
}

#[check(
    id = "monotype/width_class_fvar",
    rationale = "
        FontSniffer `check_OS2` requires fvar `wdth` defaultValue to equal the
        canonical wdth percentage for OS/2 usWidthClass (`width_classes_static_to_var`).
    ",
    proposal = "https://github.com/Monotype/fontspector/issues/74",
    title = "Does OS/2 usWidthClass match the fvar wdth default?"
)]
fn width_class_fvar(t: &Testable, _context: &Context) -> CheckFnResult {
    let f = testfont!(t);
    skip!(!f.is_variable_font(), "not-variable", "Not a variable font");
    let Some((_, _, wdth_default, _)) = f.axis_ranges().find(|(tag, _, _, _)| tag == "wdth") else {
        return Err(FontspectorError::skip("no-wdth", "No 'wdth' axis"));
    };
    let os2_value = f
        .font()
        .os2()
        .map_err(|_| FontspectorError::skip("no-os2", "No OS/2 table"))?
        .us_width_class();
    let mut problems = vec![];

    let Some(expected_wdth) = wdth_default_for_us_width_class(os2_value) else {
        problems.push(Status::fail(
            "bad-width-class",
            &format!(
                "OS/2 usWidthClass is {os2_value}, which is not in the range 1–9 needed to compare with fvar wdth default."
            ),
        ));
        return return_result(problems);
    };

    if !approx_eq(wdth_default, expected_wdth) {
        let msg = format!(
            "OS/2 usWidthClass {os2_value} implies fvar wdth default {expected_wdth}, but fvar default is {wdth_default}. Either OS/2 or fvar need to be fixed."
        );
        let mut status = Status::fail("bad-width-class", &msg);
        status.add_metadata(Metadata::TableProblem {
            table_tag: "OS/2".to_string(),
            field_name: Some("usWidthClass".to_string()),
            actual: Some(json!(wdth_default)),
            expected: Some(json!(expected_wdth)),
            message: msg,
        });
        problems.push(status);
    }
    return_result(problems)
}

#[allow(clippy::unwrap_used, clippy::expect_used)]
#[cfg(test)]
mod tests {
    use super::*;
    use fontspector_checkapi::{
        codetesting::{
            assert_pass, assert_results_contain, assert_skip, modify_fvar, run_check, test_able,
        },
        FileTypeConvert, StatusCode, TTF,
    };
    use skrifa::raw::TableProvider;
    use skrifa::Tag;
    use write_fonts::from_obj::ToOwnedTable;

    #[test]
    fn test_width_class_fvar_pass() {
        let testable = test_able("varfont/OpenSans[wdth,wght].ttf");
        assert_pass(&run_check(width_class_fvar, testable));
    }

    #[test]
    fn test_width_class_fvar_mismatch_us_width_class() {
        let mut testable = test_able("varfont/OpenSans[wdth,wght].ttf");
        let f = TTF.from_testable(&testable).unwrap();
        let mut os2: write_fonts::tables::os2::Os2 = f.font().os2().unwrap().to_owned_table();
        os2.us_width_class = 3;
        testable.set(f.rebuild_with_new_table(&os2).unwrap());
        assert_results_contain(
            &run_check(width_class_fvar, testable),
            StatusCode::Fail,
            Some("bad-width-class".to_string()),
        );
    }

    #[test]
    fn test_width_class_fvar_sniffer_exact_wdth_not_interpolated() {
        let mut testable = test_able("varfont/OpenSans[wdth,wght].ttf");
        modify_fvar(&mut testable, |fvar| {
            let axis = fvar
                .axis_instance_arrays
                .axes
                .iter_mut()
                .find(|a| a.axis_tag == Tag::new(b"wdth"))
                .unwrap();
            axis.default_value = write_fonts::types::Fixed::from_f64(93.0);
            Ok(())
        })
        .unwrap();
        assert_results_contain(
            &run_check(width_class_fvar, testable),
            StatusCode::Fail,
            Some("bad-width-class".to_string()),
        );
    }

    #[test]
    fn test_wdth_default_for_us_width_class_table() {
        assert_eq!(wdth_default_for_us_width_class(5), Some(100.0));
        assert_eq!(wdth_default_for_us_width_class(9), Some(200.0));
        assert_eq!(wdth_default_for_us_width_class(10), None);
    }

    #[test]
    fn test_width_class_fvar_no_wdth_skip() {
        let testable = test_able("BadGrades/BadGrades-VF.ttf");
        assert_skip(&run_check(width_class_fvar, testable));
    }
}
