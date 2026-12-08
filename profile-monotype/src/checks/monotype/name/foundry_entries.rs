use fontspector_checkapi::{
    get_name_entry_string, get_name_platform_tuples, prelude::*, skip,
    supported_name_entry_encoding, testfont, FileTypeConvert, PlatformSelector,
};
use regex::Regex;
use skrifa::raw::types::NameId;

const CHECK_ID: &str = "monotype/name/foundry_entries";

#[check(
    id = "monotype/name/foundry_entries",
    rationale = "
        Foundry name table fields must match one row of Monotype Manufacturing
        Settings (rules in configuration). Each rule binds name IDs 0, 7, 8, 11,
        13, and 14 together; fields are not mixed across rules.
    ",
    proposal = "https://github.com/Monotype/fontspector/issues/57",
    title = "Do the trademark, manufacturer, URL and license entries match the Monotype-group foundry?"
)]
fn foundry_entries(t: &Testable, context: &Context) -> CheckFnResult {
    let font = testfont!(t);
    skip!(!font.has_table(b"name"), "no-name", "No name table.");

    let config = context.local_config(CHECK_ID);
    let Some(rules) = config
        .get("rules")
        .and_then(|value| value.as_array())
        .filter(|array| !array.is_empty())
    else {
        return Ok(Status::just_one_skip(
            "no-context",
            "No rules configuration found for monotype/name/foundry_entries.",
        ));
    };

    if rules
        .iter()
        .any(|rule| rule_matches(&font, rule.as_object().unwrap_or(&serde_json::Map::new())))
    {
        return Ok(Status::just_one_pass());
    }

    let (code, message) = diagnose_no_matching_rule(&font, rules);
    Ok(Status::just_one_fail(code, &message))
}

fn parse_name_id_from_config_key(key: &str) -> Option<NameId> {
    let suffix = key.rsplit_once("_nid_")?.1;
    let id: u16 = suffix.parse().ok()?;
    Some(NameId::new(id))
}

fn fail_code_for_config_key(key: &str) -> &'static str {
    if key.starts_with("copyright_nid_") {
        "bad-copyright-format"
    } else if key.starts_with("trademark_nid_") {
        "unknown-trademark-owner" // override to trademark-phrase-missing when phrase absent
    } else if key.starts_with("manufacturer_nid_") {
        "unknown-manufacturer"
    } else if key.starts_with("url_vendor_nid_") {
        "vendor-url-mismatch"
    } else if key.starts_with("license_description_nid_") {
        "license-text-mismatch"
    } else if key.starts_with("url_license_nid_") {
        "license-url-mismatch"
    } else {
        "foundry-entry-mismatch"
    }
}

fn decodable_name_strings(font: &fontspector_checkapi::TestFont, name_id: NameId) -> Vec<String> {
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
        if let Some(name_string) = get_name_entry_string(&font.font(), selector, name_id) {
            strings.push(name_string.to_string());
        }
    }
    strings
}

fn value_matches(entry: &str, expected: &str) -> Result<bool, String> {
    if let Some(pattern) = expected.strip_prefix("regex:") {
        let re = Regex::new(pattern).map_err(|e| format!("Invalid regex '{pattern}': {e}"))?;
        Ok(re.is_match(entry))
    } else {
        Ok(entry == expected)
    }
}

fn field_matches(
    font: &fontspector_checkapi::TestFont,
    key: &str,
    expected: &str,
) -> Result<bool, String> {
    let Some(name_id) = parse_name_id_from_config_key(key) else {
        return Err(format!("Unknown configuration field '{key}'."));
    };
    let entries = decodable_name_strings(font, name_id);
    if entries.is_empty() {
        return Ok(false);
    }
    for entry in &entries {
        if !value_matches(entry, expected)? {
            return Ok(false);
        }
    }
    Ok(true)
}

fn rule_matches(
    font: &fontspector_checkapi::TestFont,
    rule: &serde_json::Map<String, serde_json::Value>,
) -> bool {
    if rule.is_empty() {
        return false;
    }
    rule.iter().all(|(key, value)| {
        let Some(expected) = value.as_str() else {
            return false;
        };
        field_matches(font, key, expected).unwrap_or(false)
    })
}

const TRADEMARK_PHRASE: &str = "is a trademark of";

fn trademark_phrase_missing(font: &fontspector_checkapi::TestFont) -> bool {
    let entries = decodable_name_strings(font, NameId::new(7));
    entries.is_empty()
        || entries
            .iter()
            .all(|e| !e.to_ascii_lowercase().contains(TRADEMARK_PHRASE))
}

fn manufacturer_strings(font: &fontspector_checkapi::TestFont) -> Vec<String> {
    decodable_name_strings(font, NameId::new(8))
}

fn diagnose_no_matching_rule(
    font: &fontspector_checkapi::TestFont,
    rules: &[serde_json::Value],
) -> (&'static str, String) {
    let manufacturers = manufacturer_strings(font);
    let candidate = rules.iter().find_map(|rule| {
        let map = rule.as_object()?;
        let expected = map.get("manufacturer_nid_8")?.as_str()?;
        manufacturers.iter().any(|m| m == expected).then_some(map)
    });

    if let Some(rule_map) = candidate {
        return first_rule_mismatch(font, &serde_json::Value::Object(rule_map.clone()));
    }

    if let Some(manufacturer) = manufacturers.first() {
        return (
            "unknown-manufacturer",
            format!(
                "Manufacturer '{manufacturer}' is not recognized in Manufacturing Settings rules."
            ),
        );
    }

    if let Some(rule) = rules.iter().find(|rule| {
        rule.as_object()
            .is_some_and(|map| !map.contains_key("manufacturer_nid_8"))
    }) {
        return first_rule_mismatch(font, rule);
    }

    (
        "unknown-manufacturer",
        "No decodable manufacturer (name ID 8) entry found.".to_string(),
    )
}

fn fail_code_for_field(font: &fontspector_checkapi::TestFont, key: &str) -> &'static str {
    if key.starts_with("trademark_nid_") && trademark_phrase_missing(font) {
        "trademark-phrase-missing"
    } else {
        fail_code_for_config_key(key)
    }
}

fn first_rule_mismatch(
    font: &fontspector_checkapi::TestFont,
    rule: &serde_json::Value,
) -> (&'static str, String) {
    let Some(rule_map) = rule.as_object() else {
        return (
            "invalid-config",
            "Each foundry rule must be a JSON object.".to_string(),
        );
    };
    for (key, value) in rule_map {
        let Some(expected) = value.as_str() else {
            return (
                "invalid-config",
                format!("Value for '{key}' must be a string."),
            );
        };
        match field_matches(font, key, expected) {
            Ok(true) => {}
            Ok(false) => {
                return (
                    fail_code_for_field(font, key),
                    format!("No decodable name record matches the configured value for '{key}'."),
                );
            }
            Err(message) => return ("invalid-config", message),
        }
    }
    (
        "foundry-entry-mismatch",
        "No foundry configuration rule matched this font.".to_string(),
    )
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::foundry_entries;
    use fontspector_checkapi::codetesting::{
        assert_pass, assert_results_contain, assert_skip, run_check_with_config, test_able,
    };
    use fontspector_checkapi::{StatusCode, TestableType};
    use serde_json::json;
    use skrifa::raw::types::NameId;
    use std::collections::HashMap;

    fn config_with_rules(rules: serde_json::Value) -> HashMap<String, serde_json::Value> {
        HashMap::from([(super::CHECK_ID.to_string(), json!({ "rules": rules }))])
    }

    const MADA_LICENSE_URL: &str = "https://openfontlicense.org";

    #[test]
    fn test_skip_when_no_rules_in_config() {
        let testable = test_able("mada/Mada-Regular.ttf");
        let results = run_check_with_config(
            foundry_entries,
            TestableType::Single(&testable),
            HashMap::new(),
        );
        assert_skip(&results);
    }

    #[test]
    fn test_fails_when_no_rule_matches() {
        let mut testable = test_able("mada/Mada-Regular.ttf");
        use fontspector_checkapi::codetesting::set_name_entry;
        set_name_entry(
            &mut testable,
            3,
            1,
            0x0409,
            NameId::new(8),
            "Example Foundry".to_string(),
        );
        let config = config_with_rules(json!([{
            "manufacturer_nid_8": "Example Foundry",
            "url_license_nid_14": "https://example.com/not-the-font-license",
        }]));
        let results =
            run_check_with_config(foundry_entries, TestableType::Single(&testable), config);
        assert_results_contain(
            &results,
            StatusCode::Fail,
            Some("license-url-mismatch".to_string()),
        );
    }

    #[test]
    fn test_passes_when_font_matches_one_rule() {
        let testable = test_able("mada/Mada-Regular.ttf");
        let config = config_with_rules(json!([{
            "url_license_nid_14": MADA_LICENSE_URL,
        }]));
        let results =
            run_check_with_config(foundry_entries, TestableType::Single(&testable), config);
        assert_pass(&results);
    }

    #[test]
    fn test_skip_when_rules_array_is_empty() {
        let testable = test_able("mada/Mada-Regular.ttf");
        let config = config_with_rules(json!([]));
        let results =
            run_check_with_config(foundry_entries, TestableType::Single(&testable), config);
        assert_skip(&results);
    }

    #[test]
    fn test_passes_when_any_rule_matches() {
        let testable = test_able("mada/Mada-Regular.ttf");
        let config = config_with_rules(json!([
            { "manufacturer_nid_8": "Not In This Font" },
            { "url_license_nid_14": MADA_LICENSE_URL },
        ]));
        let results =
            run_check_with_config(foundry_entries, TestableType::Single(&testable), config);
        assert_pass(&results);
    }

    #[test]
    fn test_fails_unknown_manufacturer_when_no_matching_nid_8() {
        let testable = test_able("mada/Mada-Regular.ttf");
        let config = config_with_rules(json!([{
            "manufacturer_nid_8": "Monotype Imaging Inc.",
        }]));
        let results =
            run_check_with_config(foundry_entries, TestableType::Single(&testable), config);
        assert_results_contain(
            &results,
            StatusCode::Fail,
            Some("unknown-manufacturer".to_string()),
        );
    }

    #[test]
    fn test_regex_copyright_field_matches() {
        let testable = test_able("mada/Mada-Regular.ttf");
        let config = config_with_rules(json!([{
            "copyright_nid_0": r"regex:Copyright © 2015-2016 The Mada Project",
        }]));
        let results =
            run_check_with_config(foundry_entries, TestableType::Single(&testable), config);
        assert_pass(&results);
    }
}
