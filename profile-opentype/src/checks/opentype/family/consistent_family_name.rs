use std::collections::HashMap;

use fontspector_checkapi::{prelude::*, FileTypeConvert};
use skrifa::{raw::types::NameId, MetadataProvider};

#[check(
    id = "opentype/family/consistent_family_name",
    rationale = r#"
        Per the OpenType spec:

            * "...many existing applications that use this pair of names assume that a
              Font Family name is shared by at most four fonts that form a font
              style-linking group"

            * "For extended typographic families that includes fonts other than the
              four basic styles(regular, italic, bold, bold italic), it is strongly
              recommended that name IDs 16 and 17 be used in fonts to create an
              extended, typographic grouping."

            * "If name ID 16 is absent, then name ID 1 is considered to be the
              typographic family name."

        https://learn.microsoft.com/en-us/typography/opentype/spec/name

        Fonts within a font family all must have consistent names
        in the Typographic Family name (nameID 16)
        or Font Family name (nameID 1), depending on which it uses.

        Inconsistent font/typographic family names across fonts in a family
        can result in unexpected behaviors, such as broken style linking.
    "#,
    proposal = "https://github.com/fonttools/fontbakery/issues/4112",
    title = "Verify that family names in the name table are consistent across all fonts in the family. Checks Typographic Family name (nameID 16) if present, otherwise uses Font Family name (nameID 1)",
    implementation = "all"
)]
fn consistent_family_name(c: &TestableCollection, context: &Context) -> CheckFnResult {
    let fonts = TTF.from_collection(c);
    let mut problems = vec![];
    let mut family_names = HashMap::new();
    for font in fonts {
        let family_name = font
            .font()
            .localized_strings(NameId::TYPOGRAPHIC_FAMILY_NAME)
            .english_or_first()
            .or_else(|| {
                font.font()
                    .localized_strings(NameId::FAMILY_NAME)
                    .english_or_first()
            })
            .ok_or_else(|| {
                FontspectorError::General(format!(
                    "Font {} is missing a Family Name entry",
                    font.filename.to_string_lossy()
                ))
            })?
            .chars()
            .collect::<String>();
        family_names
            .entry(family_name)
            .or_insert_with(Vec::new)
            .push(font.filename.to_string_lossy().to_string());
    }
    if family_names.len() > 1 {
        let report = bullet_list(
            context,
            family_names
                .iter()
                .map(|(name, fonts)| format!("'{}' (found in fonts {})", name, fonts.join(", "))),
        );
        problems.push(Status::fail(
            "inconsistent-family-name",
            &format!(
                "{} different family names were found:\n\n{}",
                family_names.len(),
                report
            ),
        ));
    }
    return_result(problems)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use std::collections::HashMap;

    use super::*;
    use fontspector_checkapi::{
        codetesting::{
            assert_messages_contain, assert_pass, assert_results_contain, run_check_with_config,
            set_name_entry, test_able,
        },
        CheckResult, StatusCode, Testable, TestableCollection, TestableType,
    };

    fn source_sans_pro_fonts() -> Vec<Testable> {
        [
            "SourceSansPro-Black.otf",
            "SourceSansPro-BlackItalic.otf",
            "SourceSansPro-Bold.otf",
            "SourceSansPro-BoldItalic.otf",
            "SourceSansPro-ExtraLight.otf",
            "SourceSansPro-ExtraLightItalic.otf",
            "SourceSansPro-Italic.otf",
            "SourceSansPro-Light.otf",
            "SourceSansPro-LightItalic.otf",
            "SourceSansPro-Regular.otf",
            "SourceSansPro-Semibold.otf",
            "SourceSansPro-SemiboldItalic.otf",
        ]
        .into_iter()
        .map(|name| test_able(format!("source-sans-pro/OTF/{name}")))
        .collect()
    }

    fn run(fonts: Vec<Testable>) -> Option<CheckResult> {
        let collection = TestableCollection::from_testables(fonts, None);
        run_check_with_config(
            consistent_family_name,
            TestableType::Collection(&collection),
            HashMap::new(),
        )
    }

    #[test]
    fn test_consistent_family_name() {
        let mut fonts = source_sans_pro_fonts();
        assert_pass(&run(fonts.clone()));

        // Mirror the original test: fonts 1-3 get a new nameID 1, fonts 4-5 a new
        // nameID 16. Only fonts 2 and 3 lack nameID 16, so for them nameID 1 is
        // the name the check compares; font 1's nameID 1 change is masked by its
        // nameID 16.
        fn rename(fonts: &mut [Testable], index: usize, name_id: NameId, value: &str) {
            set_name_entry(
                fonts.get_mut(index).unwrap(),
                3,
                1,
                0x0409,
                name_id,
                value.to_string(),
            );
        }
        rename(&mut fonts, 1, NameId::FAMILY_NAME, "wrong-name-0");
        rename(&mut fonts, 2, NameId::FAMILY_NAME, "wrong-name-1");
        rename(&mut fonts, 3, NameId::FAMILY_NAME, "wrong-name-0");
        rename(
            &mut fonts,
            4,
            NameId::TYPOGRAPHIC_FAMILY_NAME,
            "wrong-name-1",
        );
        rename(
            &mut fonts,
            5,
            NameId::TYPOGRAPHIC_FAMILY_NAME,
            "wrong-name-4",
        );

        let results = run(fonts);
        assert_results_contain(
            &results,
            StatusCode::Fail,
            Some("inconsistent-family-name".to_string()),
        );
        assert_messages_contain(&results, "4 different family names were found");
        assert_messages_contain(&results, "'Source Sans Pro' (found");
        assert_messages_contain(&results, "'wrong-name-1' (found");
    }
}
