use std::collections::HashMap;

use fontspector_checkapi::{
    get_name_entry_string, get_name_platform_tuples, prelude::*, skip,
    supported_name_entry_encoding, testfont, FileTypeConvert, PlatformSelector, TestFont,
};
use regex::Regex;
use serde_json::{Map, Value};
use skrifa::raw::types::NameId;

const CHECK_ID: &str = "monotype/name/foundry_entries";
const TRADEMARK_KEY: &str = "trademark_nid_7";
const MARK_PATTERN: &str = r"(?:\S.*?)";
const OWNER_CAPTURE: &str = r"(?P<owner>.+?)";
const MAX_REPORTED_CHARS: usize = 80;
const TRADEMARK_PHRASES: [&str; 2] = ["trademark of", "の登録商標"];

#[check(
    id = "monotype/name/foundry_entries",
    rationale = "
        Foundry name table fields must match one row of Monotype Manufacturing
        Settings (rules in configuration). Each rule is keyed by the manufacturer
        (name ID 8) and binds the copyright (0), trademark (7), vendor URL (11),
        designer URL (12), license description (13) and license URL (14) to it;
        fields are not mixed across rules.

        Trademark entries (name ID 7) are validated as one or more sentences
        from the configured `trademark_sentences`. The mark (`{mark}`) is not
        compared. Each sentence must match a shape; the captured owner must
        appear in that rule's `trademark_owners` list.

        The check is skipped unless rules are provided in the configuration.
    ",
    proposal = "https://github.com/Monotype/fontspector/issues/57",
    title = "Do the trademark, manufacturer, URL and license entries match the Monotype-group foundry?"
)]
fn foundry_entries(t: &Testable, context: &Context) -> CheckFnResult {
    let font = testfont!(t);
    skip!(!font.has_table(b"name"), "no-name", "No name table.");

    let config = context.local_config(CHECK_ID);
    let Some(raw_rules) = config
        .get("rules")
        .and_then(Value::as_array)
        .filter(|array| !array.is_empty())
    else {
        return Ok(Status::just_one_skip(
            "no-context",
            "No rules configuration found for monotype/name/foundry_entries.",
        ));
    };

    let rules = match parse_rules(&config, raw_rules) {
        Ok(rules) => rules,
        Err(message) => return Ok(Status::just_one_fail("invalid-config", &message)),
    };

    let mut names = NameStrings::new(&font);
    let evaluations: Vec<Vec<Failure>> = rules.iter().map(|r| r.evaluate(&mut names)).collect();
    if evaluations.iter().any(Vec::is_empty) {
        return Ok(Status::just_one_pass());
    }

    return_result(diagnose(&rules, &evaluations, &mut names))
}

enum Matcher {
    Exact(String),
    Pattern(Regex),
}

impl Matcher {
    fn parse(key: &str, expected: &str) -> Result<Self, String> {
        match expected.strip_prefix("regex:") {
            Some(pattern) => Regex::new(pattern)
                .map(Matcher::Pattern)
                .map_err(|e| format!("Invalid regex for '{key}': {e}")),
            None => Ok(Matcher::Exact(expected.to_string())),
        }
    }

    fn is_match(&self, entry: &str) -> bool {
        match self {
            Matcher::Exact(expected) => entry == expected,
            Matcher::Pattern(re) => re.is_match(entry),
        }
    }
}

enum FieldCheck {
    Value(Matcher),
    Trademark(TrademarkCheck),
}

struct TrademarkCheck {
    sentences: Vec<Regex>,
    allowed_owners: Vec<String>,
}

#[derive(PartialEq, Eq)]
enum TrademarkValidation {
    Ok,
    PhraseMissing,
    UnknownOwner,
}

struct Field {
    key: String,
    name_id: NameId,
    check: FieldCheck,
    optional: bool,
}

struct Rule {
    fields: Vec<Field>,
}

struct Failure {
    code: &'static str,
    message: String,
}

fn parse_rules(config: &Value, raw_rules: &[Value]) -> Result<Vec<Rule>, String> {
    let sentences = parse_trademark_sentences(config)?;
    let sentence_regexes = if sentences.is_empty() {
        None
    } else {
        Some(compile_trademark_sentence_regexes(&sentences)?)
    };
    raw_rules
        .iter()
        .enumerate()
        .map(|(index, raw)| {
            let map = raw
                .as_object()
                .ok_or_else(|| format!("Rule {index} must be a JSON object."))?;
            parse_rule(map, sentence_regexes.as_ref()).map_err(|e| format!("Rule {index}: {e}"))
        })
        .collect()
}

fn parse_trademark_sentences(config: &Value) -> Result<Vec<String>, String> {
    let Some(raw) = config.get("trademark_sentences") else {
        return Ok(vec![]);
    };
    let map = raw
        .as_object()
        .ok_or("'trademark_sentences' must be an object of named patterns.")?;
    map.iter()
        .map(|(name, value)| {
            value
                .as_str()
                .map(str::to_string)
                .ok_or_else(|| format!("Trademark sentence '{name}' must be a string."))
        })
        .collect()
}

fn string_list(map: &Map<String, Value>, key: &str) -> Result<Vec<String>, String> {
    let Some(raw) = map.get(key) else {
        return Ok(vec![]);
    };
    raw.as_array()
        .and_then(|items| {
            items
                .iter()
                .map(|item| item.as_str().map(str::to_string))
                .collect::<Option<Vec<_>>>()
        })
        .ok_or_else(|| format!("'{key}' must be an array of strings."))
}

fn parse_rule(
    map: &Map<String, Value>,
    sentence_regexes: Option<&Vec<Regex>>,
) -> Result<Rule, String> {
    let optional = string_list(map, "optional")?;
    let mut fields = vec![];

    for (key, value) in map {
        if key == "optional" || key == "trademark_owners" {
            continue;
        }
        let name_id = parse_name_id_from_config_key(key)
            .ok_or_else(|| format!("Unknown configuration field '{key}'."))?;
        let expected = value
            .as_str()
            .ok_or_else(|| format!("Value for '{key}' must be a string."))?;
        fields.push(Field {
            key: key.clone(),
            name_id,
            check: FieldCheck::Value(Matcher::parse(key, expected)?),
            optional: optional.contains(key),
        });
    }

    if let Some(sentences) = sentence_regexes.filter(|_| !map.contains_key(TRADEMARK_KEY)) {
        let owners = string_list(map, "trademark_owners")?;
        if owners.is_empty() {
            return Err(
                "'trademark_owners' must be a non-empty array when trademark_sentences is set."
                    .into(),
            );
        }
        fields.push(Field {
            key: TRADEMARK_KEY.to_string(),
            name_id: NameId::new(7),
            check: FieldCheck::Trademark(TrademarkCheck {
                sentences: sentences.clone(),
                allowed_owners: owners,
            }),
            optional: optional.iter().any(|key| key == TRADEMARK_KEY),
        });
    }

    if fields.is_empty() {
        return Err("Rule has no fields.".into());
    }
    Ok(Rule { fields })
}

fn compile_trademark_sentence_regexes(sentences: &[String]) -> Result<Vec<Regex>, String> {
    sentences
        .iter()
        .enumerate()
        .map(|(index, template)| {
            let body = template
                .replace("{mark}", MARK_PATTERN)
                .replace("{owner}", OWNER_CAPTURE);
            Regex::new(&format!("^{body}$"))
                .map_err(|e| format!("Invalid trademark sentence pattern at index {index}: {e}"))
        })
        .collect()
}

fn normalize_owner(name: &str) -> String {
    name.trim().trim_end_matches('.').to_string()
}

fn owner_allowed(captured: &str, allowed: &[String]) -> bool {
    let key = normalize_owner(captured);
    allowed.iter().any(|owner| normalize_owner(owner) == key)
}

impl TrademarkCheck {
    fn validate(&self, entry: &str) -> TrademarkValidation {
        let mut rest = entry.trim();
        if rest.is_empty() || !has_trademark_phrase(rest) {
            return TrademarkValidation::PhraseMissing;
        }
        while !rest.is_empty() {
            let mut matched = false;
            for sentence in &self.sentences {
                let Some(captures) = sentence.captures(rest) else {
                    continue;
                };
                if captures.get(0).is_none_or(|m| m.start() != 0) {
                    continue;
                }
                let whole = captures.get(0).unwrap();
                let owner = captures
                    .name("owner")
                    .map(|m| m.as_str())
                    .unwrap_or_default();
                if !owner_allowed(owner, &self.allowed_owners) {
                    return TrademarkValidation::UnknownOwner;
                }
                rest = rest[whole.end()..].trim();
                if let Some(after_colon) = rest.strip_prefix(':') {
                    rest = after_colon.trim();
                }
                matched = true;
                break;
            }
            if !matched {
                return TrademarkValidation::UnknownOwner;
            }
        }
        TrademarkValidation::Ok
    }
}

fn parse_name_id_from_config_key(key: &str) -> Option<NameId> {
    let suffix = key.rsplit_once("_nid_")?.1;
    let id: u16 = suffix.parse().ok()?;
    Some(NameId::new(id))
}

fn has_trademark_phrase(entry: &str) -> bool {
    TRADEMARK_PHRASES
        .iter()
        .any(|phrase| entry.to_lowercase().contains(phrase))
}

fn fail_code_for_config_key(key: &str) -> &'static str {
    if key.starts_with("copyright_nid_") {
        "bad-copyright-format"
    } else if key.starts_with("trademark_nid_") {
        "trademark-phrase-missing"
    } else if key.starts_with("manufacturer_nid_") {
        "unknown-manufacturer"
    } else if key.starts_with("url_vendor_nid_") {
        "vendor-url-mismatch"
    } else if key.starts_with("url_designer_nid_") {
        "designer-url-mismatch"
    } else if key.starts_with("license_description_nid_") {
        "license-text-mismatch"
    } else if key.starts_with("url_license_nid_") {
        "license-url-mismatch"
    } else {
        "foundry-entry-mismatch"
    }
}

struct NameStrings<'a> {
    font: &'a TestFont<'a>,
    cache: HashMap<NameId, Vec<String>>,
}

impl<'a> NameStrings<'a> {
    fn new(font: &'a TestFont<'a>) -> Self {
        Self {
            font,
            cache: HashMap::new(),
        }
    }

    fn get(&mut self, name_id: NameId) -> &[String] {
        let font = self.font;
        self.cache
            .entry(name_id)
            .or_insert_with(|| decodable_name_strings(font, name_id))
    }
}

fn decodable_name_strings(font: &TestFont, name_id: NameId) -> Vec<String> {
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

fn shorten(text: &str) -> String {
    if text.chars().count() <= MAX_REPORTED_CHARS {
        text.to_string()
    } else {
        format!(
            "{}…",
            text.chars().take(MAX_REPORTED_CHARS).collect::<String>()
        )
    }
}

impl Field {
    fn evaluate(&self, names: &mut NameStrings) -> Option<Failure> {
        let entries = names.get(self.name_id);
        if entries.is_empty() {
            return (!self.optional).then(|| Failure {
                code: fail_code_for_config_key(&self.key),
                message: format!(
                    "Name ID {} is missing but required for '{}'.",
                    self.name_id.to_u16(),
                    self.key
                ),
            });
        }
        let entry = entries.iter().find(|entry| !self.is_match(entry))?;
        let (code, detail) = self.mismatch_detail(entry);
        Some(Failure {
            code,
            message: format!(
                "Name ID {} '{}' does not match the configured value for '{}'. {detail}",
                self.name_id.to_u16(),
                shorten(entry),
                self.key
            ),
        })
    }

    fn is_match(&self, entry: &str) -> bool {
        match &self.check {
            FieldCheck::Value(matcher) => matcher.is_match(entry),
            FieldCheck::Trademark(tm) => tm.validate(entry) == TrademarkValidation::Ok,
        }
    }

    fn mismatch_detail(&self, entry: &str) -> (&'static str, &'static str) {
        match &self.check {
            FieldCheck::Trademark(tm) => match tm.validate(entry) {
                TrademarkValidation::PhraseMissing => {
                    ("trademark-phrase-missing", "Expected standard trademark wording.")
                }
                TrademarkValidation::UnknownOwner => (
                    "unknown-trademark-owner",
                    "Trademark owner is not in this rule's trademark_owners list, or the sentence shape does not match.",
                ),
                TrademarkValidation::Ok => (fail_code_for_config_key(&self.key), ""),
            },
            FieldCheck::Value(_) => (fail_code_for_config_key(&self.key), ""),
        }
    }

    fn is_manufacturer(&self) -> bool {
        self.key.starts_with("manufacturer_nid_")
    }
}

impl Rule {
    fn evaluate(&self, names: &mut NameStrings) -> Vec<Failure> {
        self.fields
            .iter()
            .filter_map(|field| field.evaluate(names))
            .collect()
    }

    fn manufacturer(&self) -> Option<&Field> {
        self.fields.iter().find(|field| field.is_manufacturer())
    }
}

/// Report every failing field of the closest rule among those whose
/// manufacturer (name ID 8) matches the font.
fn diagnose(rules: &[Rule], evaluations: &[Vec<Failure>], names: &mut NameStrings) -> Vec<Status> {
    let keyed_by_manufacturer = rules.iter().any(|rule| rule.manufacturer().is_some());
    let best = rules
        .iter()
        .zip(evaluations)
        .filter(|(rule, failures)| {
            !keyed_by_manufacturer
                || (rule.manufacturer().is_some()
                    && !failures
                        .iter()
                        .any(|failure| failure.code == "unknown-manufacturer"))
        })
        .min_by_key(|(_, failures)| failures.len());

    let Some((_, failures)) = best else {
        let message = match names.get(NameId::new(8)).first() {
            Some(manufacturer) => format!(
                "Manufacturer '{manufacturer}' is not recognized in Manufacturing Settings rules."
            ),
            None => "No decodable manufacturer (name ID 8) entry found.".to_string(),
        };
        return vec![Status::fail("unknown-manufacturer", &message)];
    };

    failures
        .iter()
        .map(|failure| Status::fail(failure.code, &failure.message))
        .collect()
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::foundry_entries;
    use fontspector_checkapi::codetesting::{
        assert_pass, assert_results_contain, assert_skip, run_check_with_config, set_name_entry,
        test_able,
    };
    use fontspector_checkapi::{StatusCode, Testable, TestableType};
    use serde_json::json;
    use skrifa::raw::types::NameId;
    use std::collections::HashMap;

    const MADA_LICENSE_URL: &str = "https://openfontlicense.org";
    const MANUFACTURER: &str = "Monotype Imaging Inc.";
    const TRADEMARK: &str = "Mada is a trademark of Monotype Imaging Inc. registered in the U.S. Patent and Trademark Office and may be registered in certain other jurisdictions.";

    fn config(value: serde_json::Value) -> HashMap<String, serde_json::Value> {
        HashMap::from([(super::CHECK_ID.to_string(), value)])
    }

    fn config_with_rules(rules: serde_json::Value) -> HashMap<String, serde_json::Value> {
        config(json!({ "rules": rules }))
    }

    fn sentences() -> serde_json::Value {
        json!({
            "registered_us": r"{mark} is a trademark of {owner} registered in the U\.S\. Patent and Trademark Office and (?:may be registered in certain other|other certain) jurisdictions\.",
            "unregistered": r"{mark} is a trademark of {owner} and may be registered in certain jurisdictions\.",
            "registered_short": r"{mark} is a registered trademark of {owner}",
        })
    }

    fn monotype_rule() -> serde_json::Value {
        json!({
            "manufacturer_nid_8": MANUFACTURER,
            "trademark_owners": [
                "Monotype Imaging Inc.",
                "MyFonts Inc.",
            ],
            "url_vendor_nid_11": r"regex:^https?://(?:www\.)?monotype\.com/?$",
            "url_designer_nid_12": r"regex:^https?://(?:www\.)?monotype\.com/?$",
            "url_license_nid_14": MADA_LICENSE_URL,
        })
    }

    fn monotype_rule_with(key: &str, value: serde_json::Value) -> serde_json::Value {
        let mut rule = monotype_rule();
        if let Some(map) = rule.as_object_mut() {
            map.insert(key.to_string(), value);
        }
        rule
    }

    fn set_name(testable: &mut Testable, name_id: u16, value: &str) {
        set_name_entry(
            testable,
            3,
            1,
            0x0409,
            NameId::new(name_id),
            value.to_string(),
        );
    }

    fn monotype_font() -> Testable {
        let mut testable = test_able("mada/Mada-Regular.ttf");
        set_name(&mut testable, 7, TRADEMARK);
        set_name(&mut testable, 8, MANUFACTURER);
        set_name(&mut testable, 11, "https://www.monotype.com");
        set_name(&mut testable, 12, "https://www.monotype.com/");
        testable
    }

    fn run(testable: &Testable, rules: serde_json::Value) -> Vec<fontspector_checkapi::Status> {
        let config = config(json!({ "trademark_sentences": sentences(), "rules": rules }));
        run_check_with_config(foundry_entries, TestableType::Single(testable), config)
            .map(|result| result.subresults)
            .unwrap_or_default()
    }

    fn assert_fail_code(testable: &Testable, rules: serde_json::Value, code: &str) {
        let config = config(json!({ "trademark_sentences": sentences(), "rules": rules }));
        let results =
            run_check_with_config(foundry_entries, TestableType::Single(testable), config);
        assert_results_contain(&results, StatusCode::Fail, Some(code.to_string()));
    }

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
    fn test_skip_when_rules_array_is_empty() {
        let testable = test_able("mada/Mada-Regular.ttf");
        let results = run_check_with_config(
            foundry_entries,
            TestableType::Single(&testable),
            config_with_rules(json!([])),
        );
        assert_skip(&results);
    }

    #[test]
    fn test_passes_when_font_matches_one_rule() {
        let testable = test_able("mada/Mada-Regular.ttf");
        let results = run_check_with_config(
            foundry_entries,
            TestableType::Single(&testable),
            config_with_rules(json!([{ "url_license_nid_14": MADA_LICENSE_URL }])),
        );
        assert_pass(&results);
    }

    #[test]
    fn test_passes_when_any_rule_matches() {
        let testable = test_able("mada/Mada-Regular.ttf");
        let results = run_check_with_config(
            foundry_entries,
            TestableType::Single(&testable),
            config_with_rules(json!([
                { "manufacturer_nid_8": "Not In This Font" },
                { "url_license_nid_14": MADA_LICENSE_URL },
            ])),
        );
        assert_pass(&results);
    }

    #[test]
    fn test_regex_copyright_field_matches() {
        let testable = test_able("mada/Mada-Regular.ttf");
        let results = run_check_with_config(
            foundry_entries,
            TestableType::Single(&testable),
            config_with_rules(json!([{
                "copyright_nid_0": r"regex:Copyright © 2015-2016 The Mada Project",
            }])),
        );
        assert_pass(&results);
    }

    #[test]
    fn test_passes_full_monotype_rule_with_trademark_sentences() {
        let testable = monotype_font();
        let config = config(json!({
            "trademark_sentences": sentences(),
            "rules": [monotype_rule()],
        }));
        let results =
            run_check_with_config(foundry_entries, TestableType::Single(&testable), config);
        assert_pass(&results);
    }

    #[test]
    fn test_passes_multiple_trademark_sentences_and_symbol_in_mark() {
        let mut testable = monotype_font();
        set_name(
            &mut testable,
            7,
            "Mada® is a registered trademark of MyFonts Inc. Helvetica™ is a trademark of Monotype Imaging Inc and may be registered in certain jurisdictions.",
        );
        let config = config(json!({
            "trademark_sentences": sentences(),
            "rules": [monotype_rule()],
        }));
        let results =
            run_check_with_config(foundry_entries, TestableType::Single(&testable), config);
        assert_pass(&results);
    }

    #[test]
    fn test_unknown_trademark_owner_when_owner_not_in_list() {
        let mut testable = monotype_font();
        set_name(
            &mut testable,
            7,
            "Mada is a trademark of Some Other Foundry and may be registered in certain jurisdictions.",
        );
        assert_fail_code(
            &testable,
            json!([monotype_rule()]),
            "unknown-trademark-owner",
        );
    }

    #[test]
    fn test_unknown_trademark_owner_when_sentence_does_not_match() {
        let mut testable = monotype_font();
        set_name(
            &mut testable,
            7,
            "Mada is a trademark of Monotype Imaging Inc., all over the world.",
        );
        assert_fail_code(
            &testable,
            json!([monotype_rule()]),
            "unknown-trademark-owner",
        );
    }

    #[test]
    fn test_trademark_phrase_missing() {
        let mut testable = monotype_font();
        set_name(&mut testable, 7, "Mada belongs to Monotype Imaging Inc.");
        assert_fail_code(
            &testable,
            json!([monotype_rule()]),
            "trademark-phrase-missing",
        );
    }

    #[test]
    fn test_trademark_missing_unless_optional() {
        let mut testable = test_able("mada/Mada-Regular.ttf");
        set_name(&mut testable, 8, MANUFACTURER);
        set_name(&mut testable, 11, "https://monotype.com");
        set_name(&mut testable, 12, "https://monotype.com");
        assert_fail_code(
            &testable,
            json!([monotype_rule()]),
            "trademark-phrase-missing",
        );

        let rule = monotype_rule_with("optional", json!(["trademark_nid_7"]));
        assert!(run(&testable, json!([rule]))
            .iter()
            .all(|status| status.severity == StatusCode::Pass));
    }

    #[test]
    fn test_designer_url_mismatch() {
        let mut testable = monotype_font();
        set_name(&mut testable, 12, "https://designer.example.com");
        assert_fail_code(&testable, json!([monotype_rule()]), "designer-url-mismatch");
    }

    #[test]
    fn test_reports_all_failing_fields_of_matching_manufacturer() {
        let mut testable = monotype_font();
        set_name(&mut testable, 11, "https://example.com");
        set_name(&mut testable, 12, "https://example.com");
        let statuses = run(&testable, json!([monotype_rule()]));
        let codes: Vec<_> = statuses.iter().filter_map(|s| s.code.clone()).collect();
        assert!(codes.contains(&"vendor-url-mismatch".to_string()));
        assert!(codes.contains(&"designer-url-mismatch".to_string()));
        assert_eq!(codes.len(), 2);
    }

    #[test]
    fn test_fails_when_no_rule_matches() {
        let mut testable = test_able("mada/Mada-Regular.ttf");
        set_name(&mut testable, 8, "Example Foundry");
        let results = run_check_with_config(
            foundry_entries,
            TestableType::Single(&testable),
            config_with_rules(json!([{
                "manufacturer_nid_8": "Example Foundry",
                "url_license_nid_14": "https://example.com/not-the-font-license",
            }])),
        );
        assert_results_contain(
            &results,
            StatusCode::Fail,
            Some("license-url-mismatch".to_string()),
        );
    }

    #[test]
    fn test_fails_unknown_manufacturer_when_no_matching_nid_8() {
        let testable = monotype_font();
        let rule = monotype_rule_with("manufacturer_nid_8", json!("Monotype GmbH"));
        assert_fail_code(&testable, json!([rule]), "unknown-manufacturer");
    }

    #[test]
    fn test_trademark_not_checked_without_sentences() {
        let mut testable = monotype_font();
        set_name(&mut testable, 7, "Not a trademark notice");
        let results = run_check_with_config(
            foundry_entries,
            TestableType::Single(&testable),
            config_with_rules(json!([monotype_rule()])),
        );
        assert_pass(&results);
    }

    #[test]
    fn test_invalid_config_missing_trademark_owners() {
        let testable = monotype_font();
        let results = run_check_with_config(
            foundry_entries,
            TestableType::Single(&testable),
            config(json!({
                "trademark_sentences": sentences(),
                "rules": [{
                    "manufacturer_nid_8": MANUFACTURER,
                    "url_license_nid_14": MADA_LICENSE_URL,
                }],
            })),
        );
        assert_results_contain(
            &results,
            StatusCode::Fail,
            Some("invalid-config".to_string()),
        );
    }

    #[test]
    fn test_invalid_config_bad_regex() {
        let testable = monotype_font();
        let results = run_check_with_config(
            foundry_entries,
            TestableType::Single(&testable),
            config_with_rules(json!([{ "copyright_nid_0": "regex:(" }])),
        );
        assert_results_contain(
            &results,
            StatusCode::Fail,
            Some("invalid-config".to_string()),
        );
    }
}
