//
// version_format.rs
//
// Copyright © 2026 Monotype Imaging, Inc. All rights reserved
//
use fontspector_checkapi::{
    get_name_entry_string, get_name_platform_tuples, prelude::*, skip,
    supported_name_entry_encoding, testfont, FileTypeConvert, PlatformSelector,
};
use skrifa::raw::types::NameId;

#[check(
    id = "monotype/name/version_format",
    rationale = "
        Monotype clearance ID 58: name ID 5 must start with 'Version <major>.<minor>'
        with exactly two fractional digits (FontSniffer / MT NID rules).
        Agreement with head.fontRevision is clearance ID 59 (opentype/font_version).
    ",
    proposal = "https://github.com/Monotype/fontspector/issues/63",
    title = "Does name ID 5 start with 'Version <number>.<number>'?"
)]
fn version_format(t: &Testable, _context: &Context) -> CheckFnResult {
    let font = testfont!(t);
    skip!(!font.has_table(b"name"), "no-name", "No name table.");

    let mut problems = vec![];
    for platform_tuple in get_name_platform_tuples(font.font()) {
        if !supported_name_entry_encoding(platform_tuple.0, platform_tuple.1) {
            continue;
        }
        let selector = PlatformSelector {
            platform_id: platform_tuple.0,
            encoding_id: platform_tuple.1,
            language_id: platform_tuple.2,
        };
        let Some(value) = get_name_entry_string(&font.font(), selector, NameId::VERSION_STRING)
            .map(|s| s.to_string())
        else {
            continue;
        };
        if matches_monotype_version_prefix(&value) {
            continue;
        }
        problems.push(Status::fail(
            "bad-version-format",
            &format!("Name ID 5 \"{value}\" does not start with \"Version <number>.<number>\"."),
        ));
    }

    if problems.is_empty() {
        Ok(Status::just_one_pass())
    } else {
        return_result(problems)
    }
}

fn matches_monotype_version_prefix(value: &str) -> bool {
    let bytes = value.trim().as_bytes();
    const PREFIX: &[u8] = b"Version";
    if bytes.len() < PREFIX.len() + 4 {
        return false;
    }
    for (index, expected) in PREFIX.iter().enumerate() {
        let Some(actual) = bytes.get(index) else {
            return false;
        };
        if !actual.eq_ignore_ascii_case(expected) {
            return false;
        }
    }
    let mut index = PREFIX.len();
    let Some(first_ws) = bytes.get(index) else {
        return false;
    };
    if !first_ws.is_ascii_whitespace() {
        return false;
    }
    index += 1;
    while bytes
        .get(index)
        .is_some_and(|byte| byte.is_ascii_whitespace())
    {
        index += 1;
    }
    let major_start = index;
    while bytes.get(index).is_some_and(|byte| byte.is_ascii_digit()) {
        index += 1;
    }
    if index == major_start {
        return false;
    }
    if bytes.get(index) != Some(&b'.') {
        return false;
    }
    index += 1;
    let Some(minor_tens) = bytes.get(index) else {
        return false;
    };
    let Some(minor_ones) = bytes.get(index + 1) else {
        return false;
    };
    if !minor_tens.is_ascii_digit() || !minor_ones.is_ascii_digit() {
        return false;
    }
    index += 2;
    index == bytes.len()
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::version_format;
    use fontspector_checkapi::codetesting::{
        assert_pass, assert_results_contain, run_check, set_name_entry, test_able,
    };
    use fontspector_checkapi::StatusCode;
    use skrifa::raw::types::NameId;

    #[test]
    fn pass_when_version_string_matches_monotype_pattern() {
        let mut testable = test_able("mada/Mada-Regular.ttf");
        set_name_entry(
            &mut testable,
            3,
            1,
            0x0409,
            NameId::VERSION_STRING,
            "Version 1.00".to_string(),
        );
        assert_pass(&run_check(version_format, testable));
    }

    #[test]
    fn fail_when_version_word_missing() {
        let mut testable = test_able("mada/Mada-Regular.ttf");
        set_name_entry(
            &mut testable,
            3,
            1,
            0x0409,
            NameId::VERSION_STRING,
            "1.001".to_string(),
        );
        let results = run_check(version_format, testable);
        assert_results_contain(
            &results,
            StatusCode::Fail,
            Some("bad-version-format".to_string()),
        );
    }
}
