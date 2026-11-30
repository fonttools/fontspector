use std::collections::HashMap;

use fontspector_checkapi::{prelude::*, FileTypeConvert};
use skrifa::raw::types::NameId;

#[check(
    id = "opentype/family/max_4_fonts_per_family_name",
    rationale = "
        Per the OpenType spec:

        'The Font Family name [...] should be shared among at most four fonts that
        differ only in weight or style [...]'
    ",
    proposal = "https://github.com/fonttools/fontbakery/pull/2372",
    title = "Verify that each group of fonts with the same nameID 1 has maximum of 4 fonts.",
    implementation = "all"
)]
fn max_4_fonts_per_family_name(t: &TestableCollection, _context: &Context) -> CheckFnResult {
    let fonts = TTF.from_collection(t);
    let mut counter = HashMap::new();
    let mut problems = vec![];
    for font in fonts {
        let family_name = font
            .get_name_entry_strings(NameId::FAMILY_NAME)
            .next()
            .ok_or_else(|| {
                FontspectorError::General(format!(
                    "Font {} is missing a Family Name entry",
                    font.filename.to_string_lossy()
                ))
            })?;
        *counter.entry(family_name).or_insert(0) += 1;
    }
    for (family_name, count) in counter {
        if count > 4 {
            problems.push(Status::fail(
                "too-many",
                &format!(
                    "Family name '{family_name}' has {count} fonts, which is more than the maximum of 4"
                ),
            ));
        }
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
            assert_pass, assert_results_contain, run_check_with_config, set_name_entry, test_able,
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
            max_4_fonts_per_family_name,
            TestableType::Collection(&collection),
            HashMap::new(),
        )
    }

    #[test]
    fn test_max_4_fonts_per_family_name() {
        let mut fonts = source_sans_pro_fonts();
        assert_pass(&run(fonts.clone()));

        // Give the first five fonts the same family name.
        for font in fonts.iter_mut().take(5) {
            set_name_entry(
                font,
                3,
                1,
                0x0409,
                NameId::FAMILY_NAME,
                "foobar".to_string(),
            );
        }
        let results = run(fonts);
        assert_results_contain(&results, StatusCode::Fail, Some("too-many".to_string()));
    }
}
