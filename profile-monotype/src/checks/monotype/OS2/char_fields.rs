use fontspector_checkapi::{prelude::*, testfont, FileTypeConvert};
use skrifa::raw::TableProvider;

const EXPECTED_BREAK_CHAR: u16 = 0x0020;
const EXPECTED_DEFAULT_CHAR: u16 = 0x0000;

fn clamped_index(codepoint: u32) -> u16 {
    if codepoint > 0xFFFF {
        0xFFFF
    } else {
        codepoint as u16
    }
}

#[check(
    id = "monotype/OS2/char_fields",
    title = "Are the OS/2 character fields (break, default, first and last char) correct?",
    rationale = "
        For OS/2 versions after 1, Monotype expects `usBreakChar` to be U+0020 (space),
        `usDefaultChar` to be 0, and `usFirstCharIndex` / `usLastCharIndex` to match the
        minimum and maximum Unicode codepoints in the cmap (each clamped to 0xFFFF).

        Logic aligned with FontSniffer `check_OS2` (usBreakChar through usLastCharIndex).
    ",
    proposal = "https://github.com/Monotype/fontspector/issues/77"
)]
fn char_fields(t: &Testable, context: &Context) -> CheckFnResult {
    let f = testfont!(t);
    let os2 = f.font().os2()?;
    if os2.version() <= 1 {
        return Ok(Status::just_one_pass());
    }

    let codepoints = f.codepoints(Some(context));
    let mut iter = codepoints.iter().copied();
    let Some(first) = iter.next() else {
        return Err(FontspectorError::skip(
            "no-codepoints",
            "Cannot derive usFirstCharIndex / usLastCharIndex without cmap Unicode mappings.",
        ));
    };
    let (min_code, max_code) =
        iter.fold((first, first), |(min, max), cp| (min.min(cp), max.max(cp)));
    let expected_first = clamped_index(min_code);
    let expected_last = clamped_index(max_code);

    let mut statuses = Vec::new();

    match os2.us_break_char() {
        Some(us_break) if us_break == EXPECTED_BREAK_CHAR => {}
        Some(us_break) => statuses.push(Status::fail(
            "bad-break-char",
            &format!(
                "OS/2 usBreakChar is U+{us_break:04X}, but must be U+{EXPECTED_BREAK_CHAR:04X} (space)."
            ),
        )),
        None => statuses.push(Status::fail(
            "bad-break-char",
            &format!(
                "OS/2 usBreakChar is missing, but must be U+{EXPECTED_BREAK_CHAR:04X} (space) when OS/2 version > 1."
            ),
        )),
    }

    match os2.us_default_char() {
        Some(us_default) if us_default == EXPECTED_DEFAULT_CHAR => {}
        Some(us_default) => statuses.push(Status::fail(
            "bad-default-char",
            &format!(
                "OS/2 usDefaultChar is U+{us_default:04X}, but must be U+{EXPECTED_DEFAULT_CHAR:04X}."
            ),
        )),
        None => statuses.push(Status::fail(
            "bad-default-char",
            &format!(
                "OS/2 usDefaultChar is missing, but must be U+{EXPECTED_DEFAULT_CHAR:04X}."
            ),
        )),
    }

    let first = os2.us_first_char_index();
    if first != expected_first {
        statuses.push(Status::fail(
            "bad-first-char-index",
            &format!(
                "OS/2 usFirstCharIndex is U+{first:04X}, but must be U+{expected_first:04X} (smallest cmap codepoint, clamped)."
            ),
        ));
    }

    let last = os2.us_last_char_index();
    if last != expected_last {
        statuses.push(Status::fail(
            "bad-last-char-index",
            &format!(
                "OS/2 usLastCharIndex is U+{last:04X}, but must be U+{expected_last:04X} (largest cmap codepoint, clamped)."
            ),
        ));
    }

    return_result(statuses)
}

#[cfg(test)]
mod tests {
    use super::*;
    use fontspector_checkapi::{
        codetesting::{assert_pass, assert_results_contain, run_check, test_able},
        StatusCode,
    };
    use skrifa::raw::TableProvider;
    use write_fonts::{from_obj::ToOwnedTable, FontBuilder};

    #[test]
    fn test_char_fields_pass() {
        let results = run_check(char_fields, test_able("montserrat/Montserrat-Regular.ttf"));
        assert_pass(&results);
    }

    #[test]
    fn test_bad_break_char() {
        let mut testable = test_able("montserrat/Montserrat-Regular.ttf");
        let f = fontspector_checkapi::TTF.from_testable(&testable).unwrap();
        let mut os2: write_fonts::tables::os2::Os2 = f.font().os2().unwrap().to_owned_table();
        os2.us_break_char = Some(0x0021);
        let new_bytes = FontBuilder::new()
            .add_table(&os2)
            .unwrap()
            .copy_missing_tables(f.font())
            .build();
        testable.contents = new_bytes;
        let results = run_check(char_fields, testable);
        assert_results_contain(
            &results,
            StatusCode::Fail,
            Some("bad-break-char".to_string()),
        );
    }

    #[test]
    fn test_bad_first_char_index() {
        let mut testable = test_able("montserrat/Montserrat-Regular.ttf");
        let f = fontspector_checkapi::TTF.from_testable(&testable).unwrap();
        let mut os2: write_fonts::tables::os2::Os2 = f.font().os2().unwrap().to_owned_table();
        os2.us_first_char_index = 0x0001;
        let new_bytes = FontBuilder::new()
            .add_table(&os2)
            .unwrap()
            .copy_missing_tables(f.font())
            .build();
        testable.contents = new_bytes;
        let results = run_check(char_fields, testable);
        assert_results_contain(
            &results,
            StatusCode::Fail,
            Some("bad-first-char-index".to_string()),
        );
    }
}
