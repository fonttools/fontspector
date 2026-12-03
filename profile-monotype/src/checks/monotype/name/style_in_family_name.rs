use fontspector_checkapi::{
    get_name_entry_string, get_name_platform_tuples, prelude::*, skip,
    supported_name_entry_encoding, testfont, FileTypeConvert, Metadata, PlatformSelector,
};
use serde_json::json;
use skrifa::raw::types::NameId;

#[check(
    id = "monotype/name/style_in_family_name",
    proposal = "https://github.com/Monotype/fontspector/issues/47",
    rationale = "
        Reserved style keywords must not break family / subfamily style linking in MS Office.

        Rules for name ID 1 (family) vs name ID 2 (subfamily), per platform tuple:

        - **Regular** — must not appear in name ID 1 → `FAIL`.
        - **Bold**, **Italic** — may appear in name ID 1 when style linking is disabled → `PASS`
          unless the same keyword also appears in name ID 2 → `FAIL`.
        - **Book**, **Ultra**, **Normal**, **Roman** — legacy only; in name ID 1 alone → `WARN`,
          if repeated in name ID 2 → `FAIL`.
    ",
    title = "Checking that name ID 1 does not contain reserved style names."
)]
fn style_in_family_name(t: &Testable, _context: &Context) -> CheckFnResult {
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
        let family_name = if let Some(name_string) =
            get_name_entry_string(&font.font(), selector.clone(), NameId::FAMILY_NAME)
        {
            name_string.to_string()
        } else {
            continue;
        };
        let subfamily_name = if let Some(name_string) =
            get_name_entry_string(&font.font(), selector, NameId::SUBFAMILY_NAME)
        {
            name_string.to_string()
        } else {
            continue;
        };

        if family_name.contains("Regular") {
            push_problem(
                &mut problems,
                &family_name,
                &platform_tuple,
                "Regular",
                Status::fail(
                    "style-in-family-name",
                    &family_message(&platform_tuple, "Regular"),
                ),
            );
        }

        for keyword in ["Bold", "Italic"] {
            if family_name.contains(keyword) && subfamily_name.contains(keyword) {
                push_problem(
                    &mut problems,
                    &family_name,
                    &platform_tuple,
                    keyword,
                    Status::fail(
                        "style-in-family-name-and-subfamily",
                        &family_message(&platform_tuple, keyword),
                    ),
                );
            }
        }

        for keyword in ["Book", "Ultra", "Normal", "Roman"] {
            if family_name.contains(keyword) && subfamily_name.contains(keyword) {
                push_problem(
                    &mut problems,
                    &family_name,
                    &platform_tuple,
                    keyword,
                    Status::fail(
                        "style-in-family-name-and-subfamily",
                        &family_message(&platform_tuple, keyword),
                    ),
                );
            } else if family_name.contains(keyword) {
                push_problem(
                    &mut problems,
                    &family_name,
                    &platform_tuple,
                    keyword,
                    Status::warn(
                        "style-in-family-name",
                        &family_message(&platform_tuple, keyword),
                    ),
                );
            }
        }
    }

    return_result(problems)
}

fn family_message(platform_tuple: &(u16, u16, u16), keyword: &str) -> String {
    format!(
        "Name ID 1 (Family Name, {platform_tuple:?}) should not contain '{keyword}'. This breaks Style-linking and fonts may not work properly in MS applications."
    )
}

fn push_problem(
    problems: &mut Vec<Status>,
    family_name: &str,
    platform_tuple: &(u16, u16, u16),
    keyword: &str,
    mut status: Status,
) {
    let message = family_message(platform_tuple, keyword);
    status.add_metadata(Metadata::TableProblem {
        table_tag: "name".to_string(),
        field_name: Some("nameID 1".to_string()),
        actual: Some(json!(family_name)),
        expected: Some(json!(family_name.replace(keyword, ""))),
        message: message.clone(),
    });
    problems.push(status);
}

#[allow(clippy::unwrap_used)]
#[cfg(test)]
mod tests {
    use super::*;
    use fontspector_checkapi::{
        codetesting::{assert_results_contain, run_check},
        StatusCode, Testable,
    };
    use skrifa::Tag;
    use std::collections::HashMap;
    use write_fonts::{
        tables::{
            maxp::Maxp,
            name::{Name, NameRecord},
        },
        types::NameId,
        FontBuilder,
    };

    #[test]
    fn test_style_in_family_name() {
        let test_examples = [
            (
                "Family-Bold.ttf".to_string(),
                HashMap::from([
                    (NameId::FAMILY_NAME, "Family Bold"),
                    (NameId::SUBFAMILY_NAME, "Bold"),
                ]),
                StatusCode::Fail,
                Some("style-in-family-name-and-subfamily".to_string()),
            ),
            (
                "Family-Italic.ttf".to_string(),
                HashMap::from([
                    (NameId::FAMILY_NAME, "Family Italic"),
                    (NameId::SUBFAMILY_NAME, "Italic"),
                ]),
                StatusCode::Fail,
                Some("style-in-family-name-and-subfamily".to_string()),
            ),
            (
                "Family-Italic.ttf".to_string(),
                HashMap::from([
                    (NameId::FAMILY_NAME, "Family Italic"),
                    (NameId::SUBFAMILY_NAME, "Regular"),
                ]),
                StatusCode::Pass,
                None,
            ),
            (
                "Family-Bold-only.ttf".to_string(),
                HashMap::from([
                    (NameId::FAMILY_NAME, "Family Bold"),
                    (NameId::SUBFAMILY_NAME, "Regular"),
                ]),
                StatusCode::Pass,
                None,
            ),
            (
                "Family-Italic.ttf".to_string(),
                HashMap::from([
                    (NameId::FAMILY_NAME, "Family"),
                    (NameId::SUBFAMILY_NAME, "Italic"),
                ]),
                StatusCode::Pass,
                None,
            ),
            (
                "Family-Italic.ttf".to_string(),
                HashMap::from([
                    (NameId::FAMILY_NAME, "Family"),
                    (NameId::SUBFAMILY_NAME, "Bold Italic"),
                ]),
                StatusCode::Pass,
                None,
            ),
            (
                "Family-Italic.ttf".to_string(),
                HashMap::from([
                    (NameId::FAMILY_NAME, "Family Bold"),
                    (NameId::SUBFAMILY_NAME, "Bold Italic"),
                ]),
                StatusCode::Fail,
                Some("style-in-family-name-and-subfamily".to_string()),
            ),
            (
                "Family-Regular.ttf".to_string(),
                HashMap::from([
                    (NameId::FAMILY_NAME, "Family Regular"),
                    (NameId::SUBFAMILY_NAME, "Regular"),
                ]),
                StatusCode::Fail,
                Some("style-in-family-name".to_string()),
            ),
            (
                "Family-Regular-family-only.ttf".to_string(),
                HashMap::from([
                    (NameId::FAMILY_NAME, "Family Regular"),
                    (NameId::SUBFAMILY_NAME, "Book"),
                ]),
                StatusCode::Fail,
                Some("style-in-family-name".to_string()),
            ),
            (
                "Family-Book.ttf".to_string(),
                HashMap::from([
                    (NameId::FAMILY_NAME, "Family Book"),
                    (NameId::SUBFAMILY_NAME, "Roman"),
                ]),
                StatusCode::Warn,
                Some("style-in-family-name".to_string()),
            ),
            (
                "Family-Book-dup.ttf".to_string(),
                HashMap::from([
                    (NameId::FAMILY_NAME, "Family Book"),
                    (NameId::SUBFAMILY_NAME, "Book"),
                ]),
                StatusCode::Fail,
                Some("style-in-family-name-and-subfamily".to_string()),
            ),
        ];
        for (filename, name_ids, expected_severity, expected_code) in test_examples {
            let mut builder = FontBuilder::new();
            builder.add_table(&Maxp::default()).unwrap();

            let mut name_table = Name::default();
            let mut new_records = Vec::new();

            for (nid, s) in name_ids.iter() {
                let name_rec = NameRecord::new(3, 1, 1033, *nid, (*s).to_string().into());
                new_records.push(name_rec);
            }

            new_records.sort();
            name_table.name_record = new_records;
            builder.add_table(&name_table).unwrap();

            let testable = Testable::new_with_contents(filename, builder.build().clone());

            let result = run_check(style_in_family_name, testable);
            assert_results_contain(&result, expected_severity, expected_code);
        }
    }

    fn utf16_be_bytes(text: &str) -> Vec<u8> {
        text.encode_utf16()
            .flat_map(|unit| unit.to_be_bytes())
            .collect()
    }

    fn encode_name_table_v0(records: &[(u16, u16, u16, u16, Vec<u8>)]) -> Vec<u8> {
        let storage_offset = (6 + records.len() * 12) as u16;
        let mut table = Vec::new();
        table.extend_from_slice(&0u16.to_be_bytes());
        table.extend_from_slice(&(records.len() as u16).to_be_bytes());
        table.extend_from_slice(&storage_offset.to_be_bytes());

        let mut storage = Vec::new();
        for (platform_id, encoding_id, language_id, name_id, string_bytes) in records {
            let offset = storage.len() as u16;
            let length = string_bytes.len() as u16;
            table.extend_from_slice(&platform_id.to_be_bytes());
            table.extend_from_slice(&encoding_id.to_be_bytes());
            table.extend_from_slice(&language_id.to_be_bytes());
            table.extend_from_slice(&name_id.to_be_bytes());
            table.extend_from_slice(&length.to_be_bytes());
            table.extend_from_slice(&offset.to_be_bytes());
            storage.extend_from_slice(string_bytes);
        }
        table.extend_from_slice(&storage);
        table
    }

    #[test]
    fn skips_unsupported_name_entry_encodings() {
        assert!(
            !supported_name_entry_encoding(1, 1),
            "test relies on platform 1 / encoding 1 being unsupported"
        );
        let records = vec![
            (
                1,
                1,
                0,
                NameId::FAMILY_NAME.to_u16(),
                utf16_be_bytes("Family Regular"),
            ),
            (
                1,
                1,
                0,
                NameId::SUBFAMILY_NAME.to_u16(),
                utf16_be_bytes("Regular"),
            ),
        ];
        let mut builder = FontBuilder::new();
        builder.add_table(&Maxp::default()).unwrap();
        builder.add_raw(Tag::new(b"name"), encode_name_table_v0(&records));
        let testable =
            Testable::new_with_contents("unsupported-encoding.ttf".to_string(), builder.build());
        let result = run_check(style_in_family_name, testable);
        assert_results_contain(&result, StatusCode::Pass, None);
    }
}
