use chrono::Utc;
use fontspector_checkapi::{
    get_name_entry_string, get_name_platform_tuples, prelude::*, skip,
    supported_name_entry_encoding, testfont, FileTypeConvert, PlatformSelector,
};
use regex::Regex;
use skrifa::raw::types::NameId;

static YEAR_IN_COPYRIGHT: std::sync::LazyLock<Regex> =
    std::sync::LazyLock::new(|| Regex::new(r"\b(19|20)\d{2}\b").expect("valid year regex"));

#[check(
    id = "monotype/name/copyright_year",
    rationale = "
        Monotype clearance ID 67: the copyright notice (name ID 0) must
        contain at least one four-digit year, and the most recent such year
        must equal the current calendar year on release. A later year implies
        protection that has not started yet; an earlier year is stale. Copyright
        format (ID 66) is covered by monotype/name/foundry_entries.
    ",
    proposal = "https://github.com/Monotype/fontspector/issues/56",
    title = "Is the latest year in the copyright notice the current year?"
)]
fn copyright_year(t: &Testable, _context: &Context) -> CheckFnResult {
    let font = testfont!(t);
    skip!(!font.has_table(b"name"), "no-name", "No name table.");

    let entries = decodable_copyright_strings(&font);
    if entries.is_empty() {
        return Ok(Status::just_one_fail(
            "copyright-year-missing",
            "No decodable copyright (name ID 0) entry found.",
        ));
    }

    run_copyright_year_check(&entries, current_calendar_year())
}

fn current_calendar_year() -> i32 {
    Utc::now().format("%Y").to_string().parse().unwrap_or(0)
}

fn decodable_copyright_strings(font: &fontspector_checkapi::TestFont) -> Vec<String> {
    let mut strings = vec![];
    for platform_tuple in get_name_platform_tuples(font.font()) {
        if !supported_name_entry_encoding(platform_tuple.0, platform_tuple.1) {
            continue;
        }
        let selector = PlatformSelector {
            platform_id: platform_tuple.0,
            encoding_id: platform_tuple.1,
            language_id: platform_tuple.2,
        };
        if let Some(name_string) = get_name_entry_string(&font.font(), selector, NameId::new(0)) {
            strings.push(name_string.to_string());
        }
    }
    strings
}

fn latest_year_in_copyright(text: &str) -> Option<u16> {
    YEAR_IN_COPYRIGHT
        .find_iter(text)
        .filter_map(|m| m.as_str().parse().ok())
        .max()
}

fn latest_year_in_entries(entries: &[String]) -> Option<u16> {
    entries
        .iter()
        .filter_map(|text| latest_year_in_copyright(text))
        .max()
}

fn run_copyright_year_check(entries: &[String], current_year: i32) -> CheckFnResult {
    let Some(latest) = latest_year_in_entries(entries) else {
        return Ok(Status::just_one_fail(
            "copyright-year-missing",
            "Copyright (name ID 0) has no four-digit year.",
        ));
    };
    if (latest as i32) != current_year {
        return Ok(Status::just_one_warn(
            "copyright-year-not-current",
            &format!("Latest copyright year is {latest} but the current year is {current_year}."),
        ));
    }
    Ok(Status::just_one_pass())
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::{copyright_year, latest_year_in_copyright, run_copyright_year_check};
    use fontspector_checkapi::codetesting::{
        assert_pass, assert_results_contain, remove_name_entry, run_check,
        set_name_entry, test_able,
    };
    use fontspector_checkapi::StatusCode;
    use skrifa::raw::types::NameId;

    #[test]
    fn latest_year_uses_max_in_range() {
        assert_eq!(
            latest_year_in_copyright("Copyright © 2015-2016 Example"),
            Some(2016)
        );
    }

    #[test]
    fn warns_when_year_before_current() {
        let entries = vec!["Copyright © 2015 Example".to_string()];
        let status = run_copyright_year_check(&entries, 2026)
            .unwrap()
            .next()
            .unwrap();
        assert_eq!(status.severity, StatusCode::Warn);
        assert_eq!(status.code.as_deref(), Some("copyright-year-not-current"));
    }

    #[test]
    fn warns_when_year_after_current() {
        let entries = vec!["Copyright © 2027 Example".to_string()];
        let status = run_copyright_year_check(&entries, 2026)
            .unwrap()
            .next()
            .unwrap();
        assert_eq!(status.severity, StatusCode::Warn);
        assert_eq!(status.code.as_deref(), Some("copyright-year-not-current"));
    }

    #[test]
    fn warns_when_range_ends_in_future_year() {
        let entries = vec!["Copyright © 2015-2027 Example".to_string()];
        let status = run_copyright_year_check(&entries, 2026)
            .unwrap()
            .next()
            .unwrap();
        assert_eq!(status.severity, StatusCode::Warn);
    }

    #[test]
    fn passes_when_year_equals_current() {
        let entries = vec!["Copyright © 2026 Example".to_string()];
        let status = run_copyright_year_check(&entries, 2026)
            .unwrap()
            .next()
            .unwrap();
        assert_eq!(status.severity, StatusCode::Pass);
    }

    #[test]
    fn integration_warn_on_stale_mada_copyright() {
        let testable = test_able("mada/Mada-Regular.ttf");
        let results = run_check(copyright_year, testable);
        assert_results_contain(
            &results,
            StatusCode::Warn,
            Some("copyright-year-not-current".to_string()),
        );
    }

    #[test]
    fn integration_pass_when_copyright_year_is_current() {
        let mut testable = test_able("mada/Mada-Regular.ttf");
        let year = chrono::Utc::now().format("%Y").to_string();
        set_name_entry(
            &mut testable,
            3,
            1,
            0x0409,
            NameId::new(0),
            format!("Copyright © {year} Example"),
        );
        assert_pass(&run_check(copyright_year, testable));
    }

    #[test]
    fn fails_when_copyright_removed() {
        let mut testable = test_able("mada/Mada-Regular.ttf");
        remove_name_entry(&mut testable, NameId::new(0));
        assert_results_contain(
            &run_check(copyright_year, testable),
            StatusCode::Fail,
            Some("copyright-year-missing".to_string()),
        );
    }

    #[test]
    fn fails_when_copyright_has_no_year() {
        let entries = vec!["Copyright © Example".to_string()];
        let status = run_copyright_year_check(&entries, 2026)
            .unwrap()
            .next()
            .unwrap();
        assert_eq!(status.severity, StatusCode::Fail);
        assert_eq!(status.code.as_deref(), Some("copyright-year-missing"));
    }
}
