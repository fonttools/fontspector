use fontspector_checkapi::{prelude::*, skip, testfont, FileTypeConvert};
use skrifa::MetadataProvider;

const REGISTERED_AXIS_TAGS: [&str; 5] = ["ital", "opsz", "slnt", "wdth", "wght"];

#[check(
    id = "opentype/varfont/foundry_defined_tag_name",
    title = "Validate foundry-defined design-variation axis tag names.",
    rationale = "According to the OpenType spec's syntactic requirements for
    foundry-defined design-variation axis tags available at
    https://learn.microsoft.com/en-us/typography/opentype/spec/dvaraxisreg

    Foundry-defined tags must begin with an uppercase letter
    and must use only uppercase letters or digits.",
    proposal = "https://github.com/fonttools/fontbakery/issues/4043"
)]
fn foundry_defined_tag_name(t: &Testable, _context: &Context) -> CheckFnResult {
    let f = testfont!(t);
    skip!(!f.is_variable_font(), "not-variable", "Not a variable font");
    let mut problems = vec![];
    for axis in f.font().axes().iter() {
        let tag = axis.tag().to_string();
        if REGISTERED_AXIS_TAGS.contains(&tag.as_str()) {
            continue;
        }
        if REGISTERED_AXIS_TAGS.contains(&tag.to_lowercase().as_str()) {
            problems.push(Status::warn("foundry-defined-similar-registered-name",
                &format!("Foundry-defined axis tag {} is similar to a registered tag name {}, consider renaming. If this tag was meant to be a registered tag, please use all lowercase letters in the tag name.", tag, tag.to_lowercase())
            ));
        }
        // Axis tag must be uppercase and contain only uppercase letters or digits
        if !tag
            .chars()
            .next()
            .map(|c| c.is_ascii_uppercase())
            .unwrap_or(false)
        {
            problems.push(Status::fail(
                "invalid-foundry-defined-tag-first-letter",
                &format!("Foundry-defined axis tag {tag} must begin with an uppercase letter"),
            ))
        } else if !tag
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
        {
            problems.push(Status::fail("invalid-foundry-defined-tag-chars",
                &format!("Foundry-defined axis tag {tag} must begin with an uppercase letter and contain only uppercase letters or digits.")
            ));
        }
    }
    return_result(problems)
}

#[allow(clippy::unwrap_used, clippy::expect_used)]
#[cfg(test)]
mod tests {
    use super::*;
    use fontspector_checkapi::{
        codetesting::{assert_pass, assert_results_contain, modify_fvar, run_check, test_able},
        StatusCode,
    };
    use skrifa::Tag;

    /// Change the tag of the first axis. Coordinates are positional, so the
    /// instance records do not need to be rewritten.
    fn set_first_axis_tag(testable: &mut Testable, tag: &[u8; 4]) {
        modify_fvar(testable, |fvar| {
            fvar.axis_instance_arrays.axes.get_mut(0).unwrap().axis_tag = Tag::new(tag);
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn test_foundry_defined_tag_pass() {
        let testable = test_able("cabinvfbeta/CabinVFBeta.ttf");
        let result = run_check(foundry_defined_tag_name, testable);
        assert_pass(&result);
    }

    #[test]
    fn test_foundry_defined_tag_pass_shantell() {
        // ShantellSans has foundry-defined tags (BNCE, INFM, SPAC) - all uppercase
        let testable = test_able("shantell/ShantellSans-Italic[BNCE,INFM,SPAC,wght].ttf");
        let result = run_check(foundry_defined_tag_name, testable);
        assert_pass(&result);
    }

    #[test]
    fn test_foundry_defined_tag_names() {
        let mut testable = test_able("cabinvfbeta/CabinVFBeta.ttf");

        for good_tag in [b"GOOD", b"G009"] {
            set_first_axis_tag(&mut testable, good_tag);
            assert_pass(&run_check(foundry_defined_tag_name, testable.clone()));
        }

        set_first_axis_tag(&mut testable, b"ITAL");
        let result = run_check(foundry_defined_tag_name, testable.clone());
        assert_results_contain(
            &result,
            StatusCode::Warn,
            Some("foundry-defined-similar-registered-name".into()),
        );

        set_first_axis_tag(&mut testable, b"nope");
        let result = run_check(foundry_defined_tag_name, testable.clone());
        assert_results_contain(
            &result,
            StatusCode::Fail,
            Some("invalid-foundry-defined-tag-first-letter".into()),
        );

        set_first_axis_tag(&mut testable, b"N0pe");
        let result = run_check(foundry_defined_tag_name, testable);
        assert_results_contain(
            &result,
            StatusCode::Fail,
            Some("invalid-foundry-defined-tag-chars".into()),
        );
    }
}
