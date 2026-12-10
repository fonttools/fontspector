use fontspector_checkapi::{
    prelude::*, skip, supported_name_entry_encoding, testfont, FileTypeConvert, Metadata,
};
use serde_json::json;
use skrifa::raw::{types::NameId, TableProvider};

/// Mac Roman `language_id` → Windows `language_id` (LCID).
///
/// Roman-script Mac languages (platform 1). Unlisted IDs have no Windows pair for this check.
fn windows_lcid_for_mac_language(mac_language: u16) -> Option<u16> {
    let lcid = match mac_language {
        0 => 0x0409,  // English
        1 => 0x040C,  // French
        2 => 0x0407,  // German
        3 => 0x0410,  // Italian
        4 => 0x0413,  // Dutch
        5 => 0x041D,  // Swedish
        6 => 0x040A,  // Spanish
        7 => 0x0406,  // Danish
        8 => 0x0816,  // Portuguese (Brazilian)
        9 => 0x0414,  // Norwegian
        10 => 0x040D, // Hebrew
        11 => 0x0411, // Japanese
        12 => 0x0401, // Arabic
        13 => 0x040B, // Finnish
        14 => 0x0408, // Greek
        15 => 0x040F, // Icelandic
        17 => 0x041F, // Turkish
        18 => 0x041A, // Croatian
        19 => 0x0404, // Chinese (Traditional)
        20 => 0x0420, // Urdu
        21 => 0x0439, // Hindi
        22 => 0x041E, // Thai
        23 => 0x0412, // Korean
        24 => 0x0427, // Lithuanian
        25 => 0x0415, // Polish
        26 => 0x040E, // Hungarian
        27 => 0x0425, // Estonian
        28 => 0x0426, // Latvian
        31 => 0x0429, // Farsi
        32 => 0x0419, // Russian
        33 => 0x0804, // Chinese (Simplified)
        34 => 0x0413, // Flemish → Dutch
        35 => 0x083C, // Irish
        36 => 0x041C, // Albanian
        37 => 0x0418, // Romanian
        38 => 0x0405, // Czech
        39 => 0x041B, // Slovak
        40 => 0x0424, // Slovenian
        41 => 0x043D, // Yiddish
        42 => 0x0C1A, // Serbian
        43 => 0x042F, // Macedonian
        44 => 0x0402, // Bulgarian
        45 => 0x0422, // Ukrainian
        46 => 0x0423, // Byelorussian
        47 => 0x0443, // Uzbek
        48 => 0x043F, // Kazakh
        49 => 0x042C, // Azerbaijani
        _ => return None,
    };
    Some(lcid)
}

fn windows_name_string(
    name_table: &skrifa::raw::tables::name::Name<'_>,
    name_id: NameId,
    windows_language: u16,
) -> Option<String> {
    const WINDOWS_ENCODINGS: [u16; 3] = [1, 0, 10];
    for encoding_id in WINDOWS_ENCODINGS {
        if !supported_name_entry_encoding(3, encoding_id) {
            continue;
        }
        let record = name_table.name_record().iter().find(|rec| {
            rec.platform_id() == 3
                && rec.encoding_id() == encoding_id
                && rec.language_id() == windows_language
                && rec.name_id() == name_id
        });
        if let Some(rec) = record {
            if let Ok(s) = rec.string(name_table.string_data()) {
                return Some(s.chars().collect::<String>());
            }
        }
    }
    None
}

#[check(
    id = "monotype/name/mac_windows_match",
    title = "Do Mac name records match their Windows counterparts?",
    rationale = "
        When Mac (platform 1) name table records are present, Monotype requires that
        each record that also exists on Windows (platform 3) for the same name ID and
        equivalent language carries the same string value.

        Mac-only records without a mapped Windows counterpart are not validated here.
    ",
    proposal = "https://github.com/Monotype/fontspector/issues/51"
)]
fn mac_windows_match(t: &Testable, _context: &Context) -> CheckFnResult {
    let f = testfont!(t);
    skip!(!f.has_table(b"name"), "no-name", "No name table.");

    let name_table = f.font().name()?;
    let has_mac = name_table
        .name_record()
        .iter()
        .any(|rec| rec.platform_id() == 1);
    skip!(!has_mac, "no-mac-records", "No Mac name table records.");

    let mut problems = vec![];

    for mac_rec in name_table
        .name_record()
        .iter()
        .filter(|rec| rec.platform_id() == 1)
    {
        if !supported_name_entry_encoding(mac_rec.platform_id(), mac_rec.encoding_id()) {
            continue;
        }
        let Some(windows_language) = windows_lcid_for_mac_language(mac_rec.language_id()) else {
            continue;
        };
        let Ok(mac_string) = mac_rec.string(name_table.string_data()) else {
            continue;
        };
        let mac_value: String = mac_string.chars().collect();
        let Some(win_value) = windows_name_string(&name_table, mac_rec.name_id(), windows_language)
        else {
            continue;
        };
        if mac_value == win_value {
            continue;
        }
        let language_label = format!(
            "Mac lang {} / Win {:#06x}",
            mac_rec.language_id(),
            windows_language
        );
        let message = format!(
            "Name ID {} ({}): Mac '{}' differs from Windows '{}'.",
            mac_rec.name_id(),
            language_label,
            mac_value,
            win_value
        );
        let mut status = Status::fail("mac-windows-name-mismatch", &message);
        status.add_metadata(Metadata::TableProblem {
            table_tag: "name".to_string(),
            field_name: Some(format!("nameID {}", mac_rec.name_id())),
            actual: Some(json!(mac_value)),
            expected: Some(json!(win_value)),
            message: message.clone(),
        });
        problems.push(status);
    }

    return_result(problems)
}

#[allow(clippy::unwrap_used, clippy::expect_used)]
#[cfg(test)]
mod tests {
    use super::mac_windows_match;
    use fontspector_checkapi::{
        codetesting::{assert_pass, assert_results_contain, run_check, test_able},
        FileTypeConvert, StatusCode, Testable, TTF,
    };
    use skrifa::raw::{types::NameId, TableProvider};
    use write_fonts::{
        tables::name::{Name, NameRecord},
        FontBuilder,
    };

    /// Like checkapi `set_name_entry`, but only replaces one platform/encoding/language/nameID
    /// tuple so Mac and Windows records for the same name ID can coexist in tests.
    fn set_name_entry_platform(
        font: &mut Testable,
        platform: u16,
        encoding: u16,
        language: u16,
        nameid: NameId,
        new_string: String,
    ) {
        let f = TTF.from_testable(font).unwrap();
        let name = f.font().name().unwrap();
        let new_record = NameRecord::new(platform, encoding, language, nameid, new_string.into());
        let mut new_records: Vec<NameRecord> = name
            .name_record()
            .iter()
            .filter(|record| {
                !(record.name_id() == nameid
                    && record.platform_id() == platform
                    && record.encoding_id() == encoding
                    && record.language_id() == language)
            })
            .map(|r| {
                NameRecord::new(
                    r.platform_id(),
                    r.encoding_id(),
                    r.language_id(),
                    r.name_id(),
                    r.string(name.string_data())
                        .unwrap()
                        .chars()
                        .collect::<String>()
                        .into(),
                )
            })
            .collect();
        new_records.push(new_record);
        new_records.sort_by_key(|r| (r.platform_id, r.encoding_id, r.language_id, r.name_id));
        font.contents = FontBuilder::new()
            .add_table(&Name::new(new_records))
            .unwrap()
            .copy_missing_tables(f.font())
            .build();
    }

    #[test]
    fn test_skip_when_no_mac_records() {
        let testable = test_able("source-sans-pro/OTF/SourceSansPro-Regular.otf");
        let results = run_check(mac_windows_match, testable);
        assert_results_contain(
            &results,
            StatusCode::Skip,
            Some("no-mac-records".to_string()),
        );
    }

    #[test]
    fn test_mac_windows_values_match() {
        let mut testable = test_able("mada/Mada-Regular.ttf");
        set_name_entry_platform(
            &mut testable,
            1,
            0,
            0,
            NameId::FAMILY_NAME,
            "Match Family".to_string(),
        );
        set_name_entry_platform(
            &mut testable,
            3,
            1,
            0x0409,
            NameId::FAMILY_NAME,
            "Match Family".to_string(),
        );
        let results = run_check(mac_windows_match, testable);
        assert_pass(&results);
    }

    #[test]
    fn test_mac_windows_values_mismatch() {
        let mut testable = test_able("mada/Mada-Regular.ttf");
        set_name_entry_platform(
            &mut testable,
            1,
            0,
            0,
            NameId::FAMILY_NAME,
            "Mac Only".to_string(),
        );
        set_name_entry_platform(
            &mut testable,
            3,
            1,
            0x0409,
            NameId::FAMILY_NAME,
            "Windows Only".to_string(),
        );
        let results = run_check(mac_windows_match, testable);
        assert_results_contain(
            &results,
            StatusCode::Fail,
            Some("mac-windows-name-mismatch".to_string()),
        );
    }
}
