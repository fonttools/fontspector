use fontspector_checkapi::{prelude::*, skip, FileTypeConvert, StatusCode};

#[check(
    id = "opentype/varfont/family_axis_ranges",
    title = "Check that family axis ranges are identical",
    rationale = "Between members of a family (such as Roman & Italic), the ranges of variable axes must be identical.",
    proposal = "https://github.com/fonttools/fontbakery/issues/4445",
    implementation = "all"
)]
fn family_axis_ranges(c: &TestableCollection, context: &Context) -> CheckFnResult {
    let mut fonts = TTF.from_collection(c);
    fonts.retain(|f| f.is_variable_font());
    skip!(
        fonts.len() < 2,
        "not-enough-fonts",
        "Not enough variable fonts to compare"
    );
    let values: Vec<_> = fonts
        .iter()
        .map(|f| {
            let label = f
                .filename
                .file_name()
                .map(|x| x.to_string_lossy())
                .map(|x| x.to_string())
                .unwrap_or("Unknown file".to_string());
            let comparable = f
                .axis_ranges()
                .map(|(ax, min, def, max)| format!("{ax}={min:.2}:{def:.2}:{max:.2}"))
                .collect::<Vec<String>>()
                .join(", ");
            (comparable.clone(), comparable, label)
        })
        .collect();
    assert_all_the_same(
        context,
        &values,
        "axis-range-mismatch",
        "Variable axis ranges not matching between font files",
        StatusCode::Fail,
    )
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;
    use fontspector_checkapi::{
        codetesting::{assert_pass, assert_results_contain, run_check_with_config, test_able},
        Testable, TestableCollection, TestableType,
    };

    fn run(fonts: Vec<Testable>) -> Option<fontspector_checkapi::CheckResult> {
        let collection = TestableCollection::from_testables(fonts, None);
        run_check_with_config(
            family_axis_ranges,
            TestableType::Collection(&collection),
            HashMap::new(),
        )
    }

    #[test]
    fn test_family_axis_ranges() {
        let mono = vec![
            test_able("ubuntusansmono/UbuntuMono[wght].ttf"),
            test_able("ubuntusansmono/UbuntuMono-Italic[wght].ttf"),
        ];
        let results = run(mono);
        assert_results_contain(
            &results,
            StatusCode::Fail,
            Some("axis-range-mismatch".to_string()),
        );

        let cabin = vec![
            test_able("cabinvf/Cabin[wdth,wght].ttf"),
            test_able("cabinvf/Cabin-Italic[wdth,wght].ttf"),
        ];
        assert_pass(&run(cabin));
    }
}
