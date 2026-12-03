use fontspector_checkapi::{prelude::*, skip, testfont, FileTypeConvert, Metadata};
use serde_json::{json, Value};

#[derive(Debug, Clone)]
enum TablePattern {
    Tag([u8; 4]),
    Prefix(String),
}

fn parse_table_patterns(config: &Value, key: &str) -> Result<Vec<TablePattern>, Status> {
    let Some(arr) = config.get(key).and_then(|v| v.as_array()) else {
        return Err(Status::fail(
            "invalid-config",
            &format!("Missing or non-array config key '{key}' for monotype/unnecessary_tables."),
        ));
    };
    let mut patterns = Vec::with_capacity(arr.len());
    for entry in arr {
        let Some(s) = entry.as_str() else {
            return Err(Status::fail(
                "invalid-config",
                &format!("Config key '{key}' must contain only strings."),
            ));
        };
        if !s.is_ascii() {
            return Err(Status::fail(
                "invalid-config",
                &format!("Invalid entry '{s}' in '{key}': must be ASCII."),
            ));
        }
        match s.len() {
            4 => {
                let bytes = s.as_bytes();
                #[allow(clippy::indexing_slicing)]
                patterns.push(TablePattern::Tag([bytes[0], bytes[1], bytes[2], bytes[3]]));
            }
            1..=3 => patterns.push(TablePattern::Prefix(s.to_string())),
            _ => {
                return Err(Status::fail(
                    "invalid-config",
                    &format!(
                        "Invalid entry '{s}' in '{key}': must be 4 characters (tag) or 1–3 (prefix)."
                    ),
                ));
            }
        }
    }
    Ok(patterns)
}

fn font_table_names(f: &fontspector_checkapi::TestFont<'_>) -> Vec<String> {
    f.font()
        .table_directory
        .table_records()
        .iter()
        .map(|record| record.tag().to_string())
        .collect()
}

fn matching_tables(
    f: &fontspector_checkapi::TestFont<'_>,
    patterns: &[TablePattern],
    font_tables: &[String],
) -> Result<Vec<String>, FontspectorError> {
    let mut found = Vec::new();
    for pattern in patterns {
        match pattern {
            TablePattern::Tag(tag) => {
                if f.has_table(tag) {
                    let name = String::from_utf8(tag.to_vec()).map_err(|_| {
                        FontspectorError::General(format!(
                            "Font tag '{:?}' wasn't UTF8?",
                            tag.to_vec()
                        ))
                    })?;
                    if !found.contains(&name) {
                        found.push(name);
                    }
                }
            }
            TablePattern::Prefix(prefix) => {
                for table in font_tables {
                    if table.starts_with(prefix) && !found.contains(table) {
                        found.push(table.clone());
                    }
                }
            }
        }
    }
    Ok(found)
}

fn fail_for_tables(code: &str, tables: &[String]) -> Status {
    let message = format!(
        "This font contains the following unnecessary tables:\n\n    {}",
        tables.join("\n    ")
    );
    let mut status = Status::fail(code, &message);
    status.add_metadata(Metadata::FontProblem {
        message: message.clone(),
        context: Some(json!({ "unnecessary_tables": tables, "code": code })),
    });
    status
}

#[check(
    id = "monotype/unnecessary_tables",
    title = "Font contains unnecessary tables?",
    rationale = "
        Unnecessary tables (private tables and embedded bitmap tables).

        Configuration uses one string list per status code. Each entry is either an exact
        4-character OpenType table tag or a 1–3 character prefix matched with `starts_with`.
        Example:

        ```
        [\"monotype/unnecessary_tables\"]
        unnecessary_tables = [ \"LINO\", \"FFTM\", \"MT\", \"ASC\" ]
        unnecessary_cff_tables = [ \"gasp\", \"cvt \" ]
        unnecessary_ttf_tables = [ \"VORG\" ]
        unnecessary_varfont_tables = [ \"kern\" ]
        ```
    ",
    proposal = "https://github.com/Monotype/fontspector/issues/44"
)]
fn unnecessary_tables(t: &Testable, context: &Context) -> CheckFnResult {
    let f = testfont!(t);
    let config = context.local_config("monotype/unnecessary_tables");

    let base_patterns = match parse_table_patterns(&config, "unnecessary_tables") {
        Ok(v) => v,
        Err(status) => return return_result(vec![status]),
    };
    let cff_patterns = match parse_table_patterns(&config, "unnecessary_cff_tables") {
        Ok(v) => v,
        Err(status) => return return_result(vec![status]),
    };
    let ttf_patterns = match parse_table_patterns(&config, "unnecessary_ttf_tables") {
        Ok(v) => v,
        Err(status) => return return_result(vec![status]),
    };
    let varfont_patterns = match parse_table_patterns(&config, "unnecessary_varfont_tables") {
        Ok(v) => v,
        Err(status) => return return_result(vec![status]),
    };

    let version = f.font().table_directory.sfnt_version();
    if version != 0x4F54544F && version != 0x00010000 {
        skip!("unknown-sfnt-version", "Unknown sfnt version encountered");
    }

    let font_tables = font_table_names(&f);
    let mut problems: Vec<Status> = vec![];

    let base_matches = matching_tables(&f, &base_patterns, &font_tables)?;
    if !base_matches.is_empty() {
        problems.push(fail_for_tables("unnecessary-tables", &base_matches));
    }

    if f.is_variable_font() {
        let var_matches = matching_tables(&f, &varfont_patterns, &font_tables)?;
        if !var_matches.is_empty() {
            problems.push(fail_for_tables("unnecessary-varfont-tables", &var_matches));
        }
    }

    if version == 0x4F54544F {
        let cff_matches = matching_tables(&f, &cff_patterns, &font_tables)?;
        if !cff_matches.is_empty() {
            problems.push(fail_for_tables("unnecessary-cff-tables", &cff_matches));
        }
    } else {
        let ttf_matches = matching_tables(&f, &ttf_patterns, &font_tables)?;
        if !ttf_matches.is_empty() {
            problems.push(fail_for_tables("unnecessary-ttf-tables", &ttf_matches));
        }
    }

    return_result(problems)
}

#[allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]
#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::unnecessary_tables;
    use fontspector_checkapi::{
        codetesting::{
            add_table, assert_messages_contain, assert_pass, assert_results_contain, remove_table,
            run_check_with_config, test_able,
        },
        StatusCode, TestableType,
    };
    use serde_json::json;

    fn default_unnecessary_tables_config() -> HashMap<String, serde_json::Value> {
        HashMap::from([(
            "monotype/unnecessary_tables".to_string(),
            json!({
                "unnecessary_tables": [
                    "LINO", "SLST", "FFTM", "PfEd", "TeX ", "BDF ", "bdat", "bloc", "ADFH", "SPRK",
                    "TSI", "MT", "ASC", "edt", "ABA"
                ],
                "unnecessary_cff_tables": ["gasp", "cvt ", "fpgm", "glyf", "loca", "prep"],
                "unnecessary_ttf_tables": ["VORG"],
                "unnecessary_varfont_tables": ["kern"],
            }),
        )])
    }

    fn tags_from_strs(tags: &[&str]) -> Vec<[u8; 4]> {
        tags.iter()
            .map(|s| {
                let b = s.as_bytes();
                [b[0], b[1], b[2], b[3]]
            })
            .collect()
    }

    fn base_tag_list() -> Vec<&'static str> {
        vec![
            "LINO", "SLST", "FFTM", "PfEd", "TeX ", "BDF ", "bdat", "bloc", "ADFH", "SPRK",
        ]
    }

    fn prefix_tag_list() -> Vec<[u8; 4]> {
        tags_from_strs(&["MT01", "TSI0", "ASC0", "edt0", "ABA0"])
    }

    #[test]
    fn test_invalid_tag_length_fails_config() {
        let testable = test_able("mada/Mada-Regular.ttf");
        let config = HashMap::from([(
            "monotype/unnecessary_tables".to_string(),
            json!({
                "unnecessary_tables": ["TOOLONG"],
                "unnecessary_cff_tables": [],
                "unnecessary_ttf_tables": [],
                "unnecessary_varfont_tables": [],
            }),
        )]);
        let results =
            run_check_with_config(unnecessary_tables, TestableType::Single(&testable), config);
        assert_results_contain(
            &results,
            StatusCode::Fail,
            Some("invalid-config".to_string()),
        );
    }

    #[test]
    fn test_non_ascii_tag_fails_config() {
        let testable = test_able("mada/Mada-Regular.ttf");
        let config = HashMap::from([(
            "monotype/unnecessary_tables".to_string(),
            json!({
                "unnecessary_tables": ["Täg "],
                "unnecessary_cff_tables": [],
                "unnecessary_ttf_tables": [],
                "unnecessary_varfont_tables": [],
            }),
        )]);
        let results =
            run_check_with_config(unnecessary_tables, TestableType::Single(&testable), config);
        assert_results_contain(
            &results,
            StatusCode::Fail,
            Some("invalid-config".to_string()),
        );
    }

    #[test]
    fn test_missing_config_key_fails() {
        let testable = test_able("mada/Mada-Regular.ttf");
        let config = HashMap::from([(
            "monotype/unnecessary_tables".to_string(),
            json!({
                "unnecessary_tables": ["LINO"],
            }),
        )]);
        let results =
            run_check_with_config(unnecessary_tables, TestableType::Single(&testable), config);
        assert_results_contain(
            &results,
            StatusCode::Fail,
            Some("invalid-config".to_string()),
        );
    }

    #[test]
    fn test_empty_entry_fails_config() {
        let testable = test_able("mada/Mada-Regular.ttf");
        let config = HashMap::from([(
            "monotype/unnecessary_tables".to_string(),
            json!({
                "unnecessary_tables": [""],
                "unnecessary_cff_tables": [],
                "unnecessary_ttf_tables": [],
                "unnecessary_varfont_tables": [],
            }),
        )]);
        let results =
            run_check_with_config(unnecessary_tables, TestableType::Single(&testable), config);
        assert_results_contain(
            &results,
            StatusCode::Fail,
            Some("invalid-config".to_string()),
        );
    }

    #[test]
    fn test_ttf_font_pass() {
        let testable = test_able("mada/Mada-Regular.ttf");
        let results = run_check_with_config(
            unnecessary_tables,
            TestableType::Single(&testable),
            default_unnecessary_tables_config(),
        );
        assert_pass(&results);
    }

    #[test]
    fn test_ttf_variable_font_pass() {
        let testable = test_able("varfont/inter/Inter[slnt,wght].ttf");
        let results = run_check_with_config(
            unnecessary_tables,
            TestableType::Single(&testable),
            default_unnecessary_tables_config(),
        );
        assert_pass(&results);
    }

    #[test]
    fn test_cff_font_pass() {
        let testable = test_able("source-sans-pro/OTF/SourceSansPro-Black.otf");
        let results = run_check_with_config(
            unnecessary_tables,
            TestableType::Single(&testable),
            default_unnecessary_tables_config(),
        );
        assert_pass(&results);
    }

    #[test]
    fn test_cff2_font_pass() {
        let testable = test_able("source-sans-pro/VAR/SourceSansVariable-Italic.otf");
        let results = run_check_with_config(
            unnecessary_tables,
            TestableType::Single(&testable),
            default_unnecessary_tables_config(),
        );
        assert_pass(&results);
    }

    #[test]
    fn test_unnecessary_tables_ttf_base_and_prefixes() {
        let mut testable = test_able("mada/Mada-Regular.ttf");
        let mut tags = tags_from_strs(&base_tag_list());
        tags.extend(prefix_tag_list());

        for optional in tags.iter() {
            remove_table(&mut testable, optional);
        }

        for optional in tags.iter() {
            let mut test_font = testable.clone();
            add_table(&mut test_font, optional);
            let results = run_check_with_config(
                unnecessary_tables,
                TestableType::Single(&test_font),
                default_unnecessary_tables_config(),
            );
            assert_results_contain(
                &results,
                StatusCode::Fail,
                Some("unnecessary-tables".to_string()),
            );
            let tag_str = std::str::from_utf8(optional.as_slice()).unwrap();
            assert_messages_contain(&results, tag_str);
        }
    }

    #[test]
    fn test_unnecessary_tables_ttf_outline_tables() {
        let mut testable = test_able("mada/Mada-Regular.ttf");
        let vorg = tags_from_strs(&["VORG"]);
        for optional in &vorg {
            remove_table(&mut testable, optional);
        }
        for optional in &vorg {
            let mut test_font = testable.clone();
            add_table(&mut test_font, optional);
            let results = run_check_with_config(
                unnecessary_tables,
                TestableType::Single(&test_font),
                default_unnecessary_tables_config(),
            );
            assert_results_contain(
                &results,
                StatusCode::Fail,
                Some("unnecessary-ttf-tables".to_string()),
            );
            assert_messages_contain(&results, "VORG");
        }
    }

    #[test]
    fn test_unnecessary_tables_varfont_kern() {
        let mut testable = test_able("varfont/inter/Inter[slnt,wght].ttf");
        remove_table(&mut testable, b"kern");
        add_table(&mut testable, b"kern");
        let results = run_check_with_config(
            unnecessary_tables,
            TestableType::Single(&testable),
            default_unnecessary_tables_config(),
        );
        assert_results_contain(
            &results,
            StatusCode::Fail,
            Some("unnecessary-varfont-tables".to_string()),
        );
        assert_messages_contain(&results, "kern");
    }

    #[test]
    fn test_custom_prefix_override() {
        let mut testable = test_able("mada/Mada-Regular.ttf");
        for tag in [b"MT01", b"TSI0", b"ASC0", b"edt0", b"ABA0"] {
            remove_table(&mut testable, tag);
        }
        add_table(&mut testable, b"ZZZ0");

        let mut config = default_unnecessary_tables_config();
        config.insert(
            "monotype/unnecessary_tables".to_string(),
            json!({
                "unnecessary_tables": ["ZZZ"],
                "unnecessary_cff_tables": [],
                "unnecessary_ttf_tables": [],
                "unnecessary_varfont_tables": [],
            }),
        );

        let results =
            run_check_with_config(unnecessary_tables, TestableType::Single(&testable), config);
        assert_results_contain(
            &results,
            StatusCode::Fail,
            Some("unnecessary-tables".to_string()),
        );
        assert_messages_contain(&results, "ZZZ0");
    }

    #[test]
    fn test_unnecessary_tables_cff() {
        let mut testable = test_able("source-sans-pro/OTF/SourceSansPro-Black.otf");
        let base_tags = tags_from_strs(&base_tag_list());
        let cff_only = tags_from_strs(&["gasp", "cvt ", "fpgm", "glyf", "loca", "prep"]);

        for optional in base_tags.iter().chain(cff_only.iter()) {
            remove_table(&mut testable, optional);
        }

        for optional in base_tags.iter() {
            let mut test_font = testable.clone();
            add_table(&mut test_font, optional);
            let results = run_check_with_config(
                unnecessary_tables,
                TestableType::Single(&test_font),
                default_unnecessary_tables_config(),
            );
            assert_results_contain(
                &results,
                StatusCode::Fail,
                Some("unnecessary-tables".to_string()),
            );
            let tag_str = std::str::from_utf8(optional.as_slice()).unwrap();
            assert_messages_contain(&results, tag_str);
        }

        for optional in cff_only.iter() {
            let mut test_font = testable.clone();
            add_table(&mut test_font, optional);
            let results = run_check_with_config(
                unnecessary_tables,
                TestableType::Single(&test_font),
                default_unnecessary_tables_config(),
            );
            assert_results_contain(
                &results,
                StatusCode::Fail,
                Some("unnecessary-cff-tables".to_string()),
            );
            let tag_str = std::str::from_utf8(optional.as_slice()).unwrap();
            assert_messages_contain(&results, tag_str);
        }
    }
}
