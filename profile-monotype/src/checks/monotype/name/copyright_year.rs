use chrono::Utc;
use fontspector_checkapi::{
    get_name_entry_string, get_name_platform_tuples, prelude::*, skip,
    supported_name_entry_encoding, testfont, FileTypeConvert, PlatformSelector,
};
use skrifa::raw::types::NameId;

#[check(
    id = "monotype/name/copyright_year",
    rationale = "
        Monotype clearance ID 67: every decodable copyright string (name ID 0)
        must contain at least one four-digit year, and the latest year within
        that string must equal the current calendar year on release. A later
        year implies protection that has not started yet; an earlier year is
        stale. Copyright format (ID 66) is covered by monotype/name/foundry_entries.
    ",
    proposal = "https://github.com/Monotype/fontspector/issues/56",
    title = "Is the latest year in the copyright notice the current year?"
)]
fn copyright_year(t: &Testable, _context: &Context) -> CheckFnResult {
    let font = testfont!(t);
    skip!(!font.has_table(b"name"), "no-name", "No name table.");

    let entries = decodable_copyright_entries(&font);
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

fn decodable_copyright_entries(
    font: &fontspector_checkapi::TestFont,
) -> Vec<(PlatformSelector, String)> {
    let mut entries = vec![];
    for platform_tuple in get_name_platform_tuples(font.font()) {
        if !supported_name_entry_encoding(platform_tuple.0, platform_tuple.1) {
            continue;
        }
        let selector = PlatformSelector {
            platform_id: platform_tuple.0,
            encoding_id: platform_tuple.1,
            language_id: platform_tuple.2,
        };
        if let Some(name_string) =
            get_name_entry_string(&font.font(), selector.clone(), NameId::new(0))
        {
            entries.push((selector, name_string.to_string()));
        }
    }
    entries
}

fn latest_year_in_copyright(text: &str) -> Option<u16> {
    let bytes = text.as_bytes();
    let mut max_year = None;
    for (start, _) in text.char_indices() {
        let Some(year) = four_digit_year_at(text, bytes, start) else {
            continue;
        };
        max_year = Some(max_year.map_or(year, |m: u16| m.max(year)));
    }
    max_year
}

fn four_digit_year_at(text: &str, bytes: &[u8], start: usize) -> Option<u16> {
    if !year_token_boundary_before(bytes, start) {
        return None;
    }
    let chunk = text.get(start..start.checked_add(4)?)?;
    let chunk_bytes = chunk.as_bytes();
    if chunk_bytes.len() != 4 {
        return None;
    }
    if !year_token_boundary_after(bytes, start + 4) {
        return None;
    }
    let (Some(b0), Some(b1), Some(b2), Some(b3)) = (
        chunk_bytes.first(),
        chunk_bytes.get(1),
        chunk_bytes.get(2),
        chunk_bytes.get(3),
    ) else {
        return None;
    };
    let valid_prefix = matches!((*b0, *b1), (b'1', b'9') | (b'2', b'0'));
    if !valid_prefix || !b2.is_ascii_digit() || !b3.is_ascii_digit() {
        return None;
    }
    chunk.parse().ok()
}

fn year_token_boundary_before(bytes: &[u8], index: usize) -> bool {
    index == 0 || !bytes.get(index - 1).is_some_and(u8::is_ascii_alphanumeric)
}

fn year_token_boundary_after(bytes: &[u8], index: usize) -> bool {
    !bytes.get(index).is_some_and(u8::is_ascii_alphanumeric)
}

fn run_copyright_year_check(
    entries: &[(PlatformSelector, String)],
    current_year: i32,
) -> CheckFnResult {
    let mut problems = vec![];
    for (selector, text) in entries {
        let label = format!(
            "({},{},{})",
            selector.platform_id, selector.encoding_id, selector.language_id
        );
        let Some(latest) = latest_year_in_copyright(text) else {
            problems.push(Status::fail(
                "copyright-year-missing",
                &format!("Copyright name ID 0 {label} has no four-digit year."),
            ));
            continue;
        };
        if (latest as i32) != current_year {
            problems.push(Status::warn(
                "copyright-year-not-current",
                &format!(
                    "Copyright name ID 0 {label}: latest year is {latest} but the current year is {current_year}."
                ),
            ));
        }
    }
    return_result(problems)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::{copyright_year, latest_year_in_copyright, run_copyright_year_check};
    use fontspector_checkapi::codetesting::{
        assert_pass, assert_results_contain, remove_name_entry, run_check, set_name_entry,
        test_able,
    };
    use fontspector_checkapi::{PlatformSelector, StatusCode};
    use skrifa::raw::types::NameId;

    fn entries(strings: &[&str]) -> Vec<(PlatformSelector, String)> {
        strings
            .iter()
            .map(|text| {
                (
                    PlatformSelector {
                        platform_id: 3,
                        encoding_id: 1,
                        language_id: 0x0409,
                    },
                    (*text).to_string(),
                )
            })
            .collect()
    }

    #[test]
    fn latest_year_uses_max_in_range() {
        assert_eq!(
            latest_year_in_copyright("Copyright © 2015-2016 Example"),
            Some(2016)
        );
    }

    #[test]
    fn warns_when_year_before_current() {
        let status = run_copyright_year_check(&entries(&["Copyright © 2015 Example"]), 2026)
            .unwrap()
            .next()
            .unwrap();
        assert_eq!(status.severity, StatusCode::Warn);
        assert_eq!(status.code.as_deref(), Some("copyright-year-not-current"));
    }

    #[test]
    fn warns_when_year_after_current() {
        let status = run_copyright_year_check(&entries(&["Copyright © 2027 Example"]), 2026)
            .unwrap()
            .next()
            .unwrap();
        assert_eq!(status.severity, StatusCode::Warn);
        assert_eq!(status.code.as_deref(), Some("copyright-year-not-current"));
    }

    #[test]
    fn warns_when_range_ends_in_future_year() {
        let status = run_copyright_year_check(&entries(&["Copyright © 2015-2027 Example"]), 2026)
            .unwrap()
            .next()
            .unwrap();
        assert_eq!(status.severity, StatusCode::Warn);
    }

    #[test]
    fn passes_when_year_equals_current() {
        let status = run_copyright_year_check(&entries(&["Copyright © 2026 Example"]), 2026)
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
    fn warns_when_one_copyright_entry_is_stale_even_if_another_is_current() {
        let status = run_copyright_year_check(
            &entries(&["Copyright © 2026 Example", "Copyright © 2015 Example"]),
            2026,
        )
        .unwrap()
        .collect::<Vec<_>>();
        assert_eq!(status.len(), 1);
        assert_eq!(status[0].severity, StatusCode::Warn);
        assert_eq!(
            status[0].code.as_deref(),
            Some("copyright-year-not-current")
        );
    }

    #[test]
    fn integration_pass_when_copyright_year_is_current() {
        let mut testable = test_able("mada/Mada-Regular.ttf");
        let year = chrono::Utc::now().format("%Y").to_string();
        for (platform_id, encoding_id, language_id) in [(3, 1, 0x0409), (1, 0, 0)] {
            set_name_entry(
                &mut testable,
                platform_id,
                encoding_id,
                language_id,
                NameId::new(0),
                format!("Copyright © {year} Example"),
            );
        }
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
        let status = run_copyright_year_check(&entries(&["Copyright © Example"]), 2026)
            .unwrap()
            .next()
            .unwrap();
        assert_eq!(status.severity, StatusCode::Fail);
        assert_eq!(status.code.as_deref(), Some("copyright-year-missing"));
    }
}
