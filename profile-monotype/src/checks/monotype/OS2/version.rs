use fontspector_checkapi::{prelude::*, testfont, FileTypeConvert};
use skrifa::raw::TableProvider;

const MIN_OS2_VERSION: u16 = 4;

#[check(
    id = "monotype/OS2/version",
    title = "Is the OS/2 table version 4 or higher?",
    rationale = "
        Monotype clearance (ID 141) requires OS/2 version 4 or above so metrics and
        fields such as typo metrics and Unicode ranges are available.

        FontSniffer `check_OS2` reports an error when version is not exactly 4; this check
        follows the usability sheet and fails when version is below 4.
    ",
    proposal = "https://github.com/Monotype/fontspector/issues/75"
)]
fn version(t: &Testable, _context: &Context) -> CheckFnResult {
    let f = testfont!(t);
    let os2_version = f.font().os2()?.version();
    Ok(if os2_version < MIN_OS2_VERSION {
        Status::just_one_fail(
            "os2-version-too-old",
            &format!("OS/2 version is {os2_version}, but must be {MIN_OS2_VERSION} or higher."),
        )
    } else {
        Status::just_one_pass()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use fontspector_checkapi::codetesting::{
        assert_pass, assert_results_contain, run_check, test_able,
    };
    use skrifa::raw::TableProvider;
    use write_fonts::{from_obj::ToOwnedTable, FontBuilder};

    #[test]
    fn test_os2_version_pass() {
        let results = run_check(version, test_able("montserrat/Montserrat-Regular.ttf"));
        assert_pass(&results);
    }

    #[test]
    fn test_os2_version_fail() {
        let mut testable = test_able("montserrat/Montserrat-Regular.ttf");
        let f = fontspector_checkapi::TTF.from_testable(&testable).unwrap();
        let mut os2: write_fonts::tables::os2::Os2 = f.font().os2().unwrap().to_owned_table();
        os2.sx_height = None;
        os2.s_cap_height = None;
        os2.us_default_char = None;
        os2.us_break_char = None;
        os2.us_max_context = None;
        os2.ul_code_page_range_1 = None;
        os2.ul_code_page_range_2 = None;
        let new_bytes = FontBuilder::new()
            .add_table(&os2)
            .unwrap()
            .copy_missing_tables(f.font())
            .build();
        testable.contents = new_bytes;
        let results = run_check(version, testable);
        use fontspector_checkapi::StatusCode;
        assert_results_contain(
            &results,
            StatusCode::Fail,
            Some("os2-version-too-old".to_string()),
        );
    }
}
