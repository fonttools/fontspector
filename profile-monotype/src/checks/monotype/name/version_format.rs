//
// version_format.rs
//
// Copyright © 2026 Monotype Imaging, Inc. All rights reserved
//
use fontspector_checkapi::{
    get_name_entry_string, get_name_platform_tuples, prelude::*, skip,
    supported_name_entry_encoding, testfont, FileTypeConvert, PlatformSelector,
};
use regex::Regex;
use skrifa::raw::types::NameId;
use std::sync::LazyLock;

static MONOTYPE_VERSION_PREFIX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^Version\s+\d+\.\d{2}$").expect("version prefix regex"));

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
        if MONOTYPE_VERSION_PREFIX.is_match(value.trim()) {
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
