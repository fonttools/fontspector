use crate::checks::googlefonts::metadata::family_proto;
use fontspector_checkapi::{prelude::*, skip, testfont, FileTypeConvert};

#[check(
    id = "googlefonts/metadata/can_render_samples",
    title = "Check samples can be rendered",
    rationale = "
        In order to prevent tofu from being seen on fonts.google.com, this check
        verifies that all samples specified by METADATA.pb can be properly
        rendered by the font.
    ",
    proposal = "https://github.com/fonttools/fontbakery/issues/3419",
    applies_to = "MDPB",
    implementation = "all"
)]
fn can_render_samples(c: &TestableCollection, context: &Context) -> CheckFnResult {
    let mdpb = c
        .get_file("METADATA.pb")
        .ok_or_else(|| FontspectorError::skip("no-mdpb", "No METADATA.pb file found"))?;
    let msg = family_proto(mdpb)?;
    let languages = msg.languages;
    if languages.is_empty() {
        skip!("no-languages", "No languages specified in METADATA.pb");
    }
    let fonts = msg
        .fonts
        .iter()
        .flat_map(|f| f.filename.as_ref())
        .flat_map(|f| c.get_file(f))
        .collect::<Vec<&Testable>>();
    if fonts.is_empty() {
        skip!("no-fonts", "No font files found in METADATA.pb");
    }
    let mut samples: Vec<(&str, String)> = vec![];
    for language in languages
        .iter()
        .flat_map(|l| google_fonts_languages::LANGUAGES.get(l.as_str()))
    {
        if let Some(st) = language.sample_text.as_ref() {
            if let Some(tester) = st.tester.as_ref() {
                let tester = tester
                    .to_string()
                    .replace("\n", " ")
                    .replace("\u{200b}", "");
                if let Some(name) = &language.name {
                    samples.push((name, tester));
                }
            }
        }
    }
    let mut problems = vec![];
    for font in fonts {
        // We could get all clever and use harfruzz here, but to honest,
        // the only way you get a .notdef is if you can't use cmap to map
        // the character to a glyph, so we'll just use that.
        let ttf = testfont!(font);
        let codepoints = ttf.codepoints(Some(context));
        for (langid, sample) in samples.iter() {
            if sample.chars().any(|c| !codepoints.contains(&(c as u32))) {
                problems.push(Status::fail(
                    "sample-text",
                    &format!(
                        "Font {} cannot render {} sample text: {}",
                        font.basename().unwrap_or_default(),
                        langid,
                        sample
                    ),
                ));
            }
        }
    }
    return_result(problems)
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::can_render_samples;
    use fontspector_checkapi::{
        codetesting::{assert_results_contain, run_check_with_config, test_able},
        CheckResult, StatusCode, Testable, TestableCollection, TestableType,
    };

    fn run(files: Vec<Testable>) -> Option<CheckResult> {
        let collection = TestableCollection::from_testables(files, None);
        run_check_with_config(
            can_render_samples,
            TestableType::Collection(&collection),
            HashMap::new(),
        )
    }

    #[test]
    fn test_can_render_samples() {
        let font = test_able("cabin/Cabin-Regular.ttf");
        let results = run(vec![font.clone(), test_able("cabin/METADATA.pb")]);
        assert_results_contain(&results, StatusCode::Skip, Some("no-languages".into()));

        // Cabin does not support Old Nordic Runic.
        let original = test_able("cabin/METADATA.pb");
        let text = String::from_utf8(original.contents.clone())
            .unwrap_or_else(|e| panic!("Invalid UTF-8 in Cabin METADATA fixture: {e}"));
        let updated = text.replacen(
            "name: \"Cabin\"\n",
            "name: \"Cabin\"\nlanguages: \"non_Runr\"\n",
            1,
        );
        let mdpb = Testable::new_with_contents("METADATA.pb", updated.into_bytes());
        let results = run(vec![font, mdpb]);
        assert_results_contain(&results, StatusCode::Fail, Some("sample-text".into()));
    }
}
