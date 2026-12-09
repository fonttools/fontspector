use fontspector_checkapi::{prelude::*, skip, testfont, FileTypeConvert, Metadata};
use serde_json::json;
use skrifa::raw::TableProvider;

/// Map fvar `wdth` user coordinates to OS/2.usWidthClass (OpenType / FontTools rules).
fn width_class_from_wdth(wdth: f32) -> u16 {
    const PERCENTS: [f32; 9] = [50.0, 62.5, 75.0, 87.5, 100.0, 112.5, 125.0, 150.0, 200.0];
    let mut thresholds = Vec::new();
    for i in 0..PERCENTS.len().saturating_sub(1) {
        let Some((&lo, &hi)) = PERCENTS.get(i).zip(PERCENTS.get(i + 1)) else {
            continue;
        };
        let half = (lo + hi) / 2.0;
        thresholds.push((half, (i + 1) as u16));
    }
    thresholds.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (threshold, class) in thresholds {
        if wdth < threshold {
            return class;
        }
    }
    9
}

#[check(
    id = "monotype/width_class_fvar",
    rationale = "
        The fvar wdth default must map to the OS/2 usWidthClass on the font's
        default instance, using the OpenType percentage-to-width-class table.
    ",
    proposal = "https://github.com/Monotype/fontspector/issues/74",
    title = "Does OS/2 usWidthClass match the fvar wdth default?"
)]
fn width_class_fvar(t: &Testable, _context: &Context) -> CheckFnResult {
    let f = testfont!(t);
    skip!(!f.is_variable_font(), "not-variable", "Not a variable font");
    let Some((_, _, wdth_default, _)) = f
        .axis_ranges()
        .find(|(tag, _, _, _)| tag == "wdth")
    else {
        return Err(FontspectorError::skip("no-wdth", "No 'wdth' axis"));
    };
    let os2_value = f
        .font()
        .os2()
        .map_err(|_| FontspectorError::skip("no-os2", "No OS/2 table"))?
        .us_width_class();
    let expected = width_class_from_wdth(wdth_default);
    let mut problems = vec![];
    if os2_value != expected {
        let msg = format!(
            "OS/2 usWidthClass is {os2_value}, but fvar wdth default {wdth_default} maps to width class {expected}."
        );
        let mut status = Status::fail("bad-width-class", &msg);
        status.add_metadata(Metadata::TableProblem {
            table_tag: "OS/2".to_string(),
            field_name: Some("usWidthClass".to_string()),
            actual: Some(json!(os2_value)),
            expected: Some(json!(expected)),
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
        codetesting::{assert_pass, assert_results_contain, assert_skip, run_check, test_able},
        FileTypeConvert, StatusCode, TTF,
    };
    use skrifa::raw::TableProvider;
    use write_fonts::from_obj::ToOwnedTable;

    #[test]
    fn test_width_class_fvar_pass() {
        let testable = test_able("varfont/OpenSans[wdth,wght].ttf");
        assert_pass(&run_check(width_class_fvar, testable));
    }

    #[test]
    fn test_width_class_fvar_mismatch() {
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
    fn test_width_class_mapping() {
        assert_eq!(width_class_from_wdth(50.0), 1);
        assert_eq!(width_class_from_wdth(100.0), 5);
        assert_eq!(width_class_from_wdth(200.0), 9);
        assert_eq!(width_class_from_wdth(250.0), 9);
    }

    #[test]
    fn test_width_class_fvar_no_wdth_skip() {
        let testable = test_able("BadGrades/BadGrades-VF.ttf");
        assert_skip(&run_check(width_class_fvar, testable));
    }
}