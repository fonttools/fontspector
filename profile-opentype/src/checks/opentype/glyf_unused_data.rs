use fontspector_checkapi::{prelude::*, testfont, FileTypeConvert, Metadata};
use serde_json::json;
use skrifa::{raw::TableProvider, Tag};
use std::cmp::Ordering;

#[check(
    id="opentype/glyf_unused_data",
    rationale="
        This check validates the structural integrity of the glyf table,
        by checking that all glyphs referenced in the loca table are
        actually present in the glyf table and that there is no unused
        data at the end of the glyf table. A failure here indicates a
        problem with the font compiler.
    ",
    proposal="https://github.com/fonttools/fontbakery/issues/4829",  // legacy check
    title="Is there any unused data at the end of the glyf table?"
)]
fn glyf_unused_data(t: &Testable, _context: &Context) -> CheckFnResult {
    let ttf = testfont!(t);
    let glyf = ttf
        .font()
        .table_data(Tag::new(b"glyf"))
        .ok_or(FontspectorError::skip("no-glyf", "No glyf table"))?;
    let loca = ttf
        .font()
        .loca(None)
        .map_err(|_| FontspectorError::General("No loca table".to_string()))?;
    let mut problems = vec![];
    if let Some(last_index) = loca.get_raw(loca.len()) {
        match glyf.len().cmp(&(last_index as usize)) {
            Ordering::Greater => {
                let msg = "Unused data at the end of the glyf table";
                let mut status = Status::fail("unreachable-data", msg);
                status.add_metadata(Metadata::TableProblem {
                    table_tag: "glyf".to_string(),
                    field_name: None,
                    actual: Some(json!(glyf.len())),
                    expected: Some(json!(last_index as usize)),
                    message: msg.to_string(),
                });
                problems.push(status);
            }
            Ordering::Less => {
                let msg = "Missing data at the end of the glyf table";
                let mut status = Status::fail("missing-data", msg);
                status.add_metadata(Metadata::TableProblem {
                    table_tag: "glyf".to_string(),
                    field_name: None,
                    actual: Some(json!(glyf.len())),
                    expected: Some(json!(last_index as usize)),
                    message: msg.to_string(),
                });
                problems.push(status);
            }
            Ordering::Equal => {
                // Pass
            }
        }
        return_result(problems)
    } else {
        Err(FontspectorError::General("Invalid loca table".to_string()))
    }
}

#[cfg(test)]
mod tests {
    use fontspector_checkapi::{
        codetesting::{assert_pass, assert_results_contain, run_check, test_able},
        StatusCode,
    };

    #[test]
    fn test_glyf_unused_data_pass() {
        let testable = test_able("nunito/Nunito-Regular.ttf");
        let result = run_check(super::glyf_unused_data, testable);
        assert_pass(&result);
    }

    #[test]
    fn test_glyf_unused_data_short_loca() {
        // Regenerate the shared fixture from the workspace root:
        // from fontTools.ttLib import TTFont
        // font = TTFont("resources/test/nunito/Nunito-Regular.ttf")
        // font["loca"].locations.pop()
        // font.save("resources/test/nunito/Nunito-Regular-short-loca.ttf")
        let testable = test_able("nunito/Nunito-Regular-short-loca.ttf");
        let result = run_check(super::glyf_unused_data, testable);
        assert_results_contain(&result, StatusCode::Fail, Some("unreachable-data".into()));
    }

    #[test]
    fn test_glyf_unused_data_extra_loca() {
        // Regenerate from the workspace root:
        // from fontTools.ttLib import TTFont
        // font = TTFont("resources/test/nunito/Nunito-Regular.ttf")
        // font.recalcTimestamp = False
        // font["loca"].locations.append(50000)
        // font.save("resources/test/nunito/Nunito-Regular-extra-loca.ttf")
        let testable = test_able("nunito/Nunito-Regular-extra-loca.ttf");
        let result = run_check(super::glyf_unused_data, testable);
        assert_results_contain(&result, StatusCode::Fail, Some("unreachable-data".into()));
    }
}
