use fontspector_checkapi::prelude::*;

#[check(
    id = "googlefonts/family/italics_have_roman_counterparts",
    rationale = "
        
        For each font family on Google Fonts, every Italic style must have
        a Roman sibling.

        This kind of problem was first observed at [1] where the Bold style was
        missing but BoldItalic was included.

        [1] https://github.com/google/fonts/pull/1482
    
    ",
    proposal = "https://github.com/fonttools/fontbakery/issues/1733",
    title = "Ensure Italic styles have Roman counterparts.",
    implementation = "all"
)]
fn italics_have_roman_counterparts(c: &TestableCollection, context: &Context) -> CheckFnResult {
    let filenames: Vec<String> = c
        .testables
        .iter()
        .map(|t| t.filename.to_string_lossy().to_string())
        .filter(|x| x.ends_with(".ttf"))
        .collect();
    let italics: Vec<&String> = filenames
        .iter()
        .filter(|x| x.contains("Italic") && x.find("-") < x.find("Italic"))
        .collect();
    let mut missing_roman = vec![];
    let mut problems = vec![];
    for italic in italics {
        if !italic.contains("-") {
            problems.push(Status::warn(
                "bad-filename",
                &format!("Filename seems to be incorrect: '{italic}'"),
            ));
            continue;
        }
        #[allow(clippy::unwrap_used)] // We just tested for one
        let after_hyphen = italic.split("-").last().unwrap();
        let Some(style_from_filename) = after_hyphen.split(".").next() else {
            problems.push(Status::warn(
                "bad-filename",
                &format!("Filename seems to be incorrect: '{italic}'"),
            ));
            continue;
        };
        let is_varfont = style_from_filename.contains("[");
        let roman_counterpart = if style_from_filename == "Italic" {
            if is_varfont {
                italic.replace("-Italic", "")
            } else {
                italic.replace("Italic", "Regular")
            }
        } else {
            italic.replace("-Italic", "")
        };
        if !filenames.contains(&roman_counterpart) {
            missing_roman.push(italic);
        }
    }
    if !missing_roman.is_empty() {
        problems.push(Status::fail(
            "missing-roman",
            &format!(
                "Italics missing a Roman counterpart:\n\n{}",
                bullet_list(context, missing_roman)
            ),
        ));
    }
    return_result(problems)
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::italics_have_roman_counterparts;
    use fontspector_checkapi::{
        codetesting::{assert_pass, assert_results_contain, run_check_with_config, test_able},
        CheckResult, StatusCode, Testable, TestableCollection, TestableType,
    };

    fn run(fonts: Vec<Testable>) -> Option<CheckResult> {
        let collection = TestableCollection::from_testables(fonts, None);
        run_check_with_config(
            italics_have_roman_counterparts,
            TestableType::Collection(&collection),
            HashMap::new(),
        )
    }

    fn merriweather_family() -> Vec<Testable> {
        [
            "Merriweather-BlackItalic.ttf",
            "Merriweather-Black.ttf",
            "Merriweather-BoldItalic.ttf",
            "Merriweather-Bold.ttf",
            "Merriweather-Italic.ttf",
            "Merriweather-LightItalic.ttf",
            "Merriweather-Light.ttf",
            "Merriweather-Regular.ttf",
        ]
        .into_iter()
        .map(|name| test_able(format!("merriweather/{name}")))
        .collect()
    }

    #[test]
    fn test_italics_have_roman_counterparts() {
        assert_pass(&run(merriweather_family()));

        // Drop the Regular: the Italic no longer has a Roman counterpart.
        let mut missing_regular = merriweather_family();
        missing_regular.pop();
        let results = run(missing_regular);
        assert_results_contain(&results, StatusCode::Fail, Some("missing-roman".into()));

        // A non-canonical italic filename should warn.
        let italic = test_able("merriweather/Merriweather-Italic.ttf");
        let badly_named =
            Testable::new_with_contents("MerriweatherItalic.ttf", italic.contents.clone());
        let mut with_bad_filename = merriweather_family();
        with_bad_filename.push(badly_named);
        let results = run(with_bad_filename);
        assert_results_contain(&results, StatusCode::Warn, Some("bad-filename".into()));

        let variable_family = vec![
            test_able("cabinvf/Cabin-Italic[wdth,wght].ttf"),
            test_able("cabinvf/Cabin[wdth,wght].ttf"),
        ];
        assert_pass(&run(variable_family));

        let italic_only = vec![test_able("cabinvf/Cabin-Italic[wdth,wght].ttf")];
        let results = run(italic_only);
        assert_results_contain(&results, StatusCode::Fail, Some("missing-roman".into()));
    }
}
