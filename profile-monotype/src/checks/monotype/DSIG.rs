use fontspector_checkapi::{prelude::*, testfont, FileTypeConvert, Metadata};
use serde_json::json;
use skrifa::raw::types::Tag;
use write_fonts::FontBuilder;

#[check(
    id = "monotype/DSIG",
    rationale = "
        Monotype requires a DSIG table (digital signature). A placeholder DSIG
        with version 1 and no signatures is sufficient. The universal `dsig`
        check does the opposite (warns when DSIG is present); the Monotype
        profile excludes that check and uses this one instead.
    ",
    proposal = "https://github.com/Monotype/fontspector/issues/52",
    title = "Does the font have a DSIG table (digital signature)?",
    hotfix = add_DSIG,
)]
fn DSIG(t: &Testable, _context: &Context) -> CheckFnResult {
    let f = testfont!(t);
    if f.has_table(b"DSIG") {
        return Ok(Status::just_one_pass());
    }
    let message = "Font is missing the DSIG table, which Monotype requires \
         (a placeholder DSIG with version 1 and no signatures is sufficient).";
    let mut status = Status::fail("missing-dsig", message);
    status.add_metadata(Metadata::TableProblem {
        table_tag: "DSIG".to_string(),
        field_name: None,
        actual: Some(json!("missing")),
        expected: Some(json!("present")),
        message: message.to_string(),
    });
    return_result(vec![status])
}

fn add_DSIG(
    t: &mut Testable,
    _replies: Option<MoreInfoReplies>,
) -> Result<FixResult, FontspectorError> {
    let f = testfont!(t);
    if f.has_table(b"DSIG") {
        return Ok(FixResult::Unfixable);
    }
    // Placeholder DSIG: version 1, numSignatures 0, flags 0.
    let dsig_data: &[u8] = &[0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00];
    let mut new_font = FontBuilder::new();
    new_font.add_raw(Tag::new(b"DSIG"), dsig_data);
    new_font.copy_missing_tables(f.font());
    t.set(new_font.build());
    Ok(FixResult::Fixed)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::DSIG;
    use fontspector_checkapi::{
        codetesting::{assert_pass, assert_results_contain, run_check},
        StatusCode, Testable,
    };
    use write_fonts::{tables::maxp::Maxp, FontBuilder};

    #[test]
    fn test_missing_dsig_fails() {
        let mut builder = FontBuilder::new();
        builder.add_table(&Maxp::default()).unwrap();
        let testable = Testable::new_with_contents("demo.ttf", builder.build());
        let results = run_check(DSIG, testable);
        assert_results_contain(&results, StatusCode::Fail, Some("missing-dsig".to_string()));
    }

    #[test]
    fn test_present_dsig_passes() {
        let mut builder = FontBuilder::new();
        builder.add_table(&Maxp::default()).unwrap();
        let dsig_data: Vec<u8> = vec![0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00];
        builder.add_raw(skrifa::raw::types::Tag::new(b"DSIG"), &dsig_data);
        let testable = Testable::new_with_contents("demo.ttf", builder.build());
        let results = run_check(DSIG, testable);
        assert_pass(&results);
    }
}
