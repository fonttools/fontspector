use fontspector_checkapi::{prelude::*, skip, testfont, FileTypeConvert};
use skrifa::{
    raw::types::{F2Dot14, NameId},
    MetadataProvider,
};

#[check(
    id = "opentype/varfont/valid_default_instance_nameids",
    title = "Validates subfamilyNameID and postScriptNameID for the default instance record",
    rationale = r#"
        According to the 'fvar' documentation in OpenType spec v1.9.1
        https://docs.microsoft.com/en-us/typography/opentype/spec/fvar

        The default instance of a font is that instance for which the coordinate
        value of each axis is the defaultValue specified in the corresponding
        variation axis record. An instance record is not required for the default
        instance, though an instance record can be provided. When enumerating named
        instances, the default instance should be enumerated even if there is no
        corresponding instance record. If an instance record is included for the
        default instance (that is, an instance record has coordinates set to default
        values), then the nameID value should be set to either 2 or 17 or to a
        name ID with the same value as name ID 2 or 17. Also, if a postScriptNameID is
        included in instance records, and the postScriptNameID value should be set
        to 6 or to a name ID with the same value as name ID 6.
    "#,
    proposal = "https://github.com/fonttools/fontbakery/issues/3708"
)]
fn valid_default_instance_nameids(t: &Testable, _context: &Context) -> CheckFnResult {
    let f = testfont!(t);
    skip!(!f.is_variable_font(), "not-variable", "Not a variable font");
    let mut problems = vec![];
    let has_a_postscriptname = f
        .font()
        .named_instances()
        .iter()
        .any(|ni| ni.postscript_name_id().is_some());
    let name2 = f
        .get_name_entry_strings(NameId::new(2))
        .next()
        .unwrap_or_default();
    let name6 = f
        .get_name_entry_strings(NameId::new(6))
        .next()
        .unwrap_or_default();
    let name17 = f
        .get_name_entry_strings(NameId::new(17))
        .next()
        .unwrap_or_default();
    let font_subfamily_name = if !name17.is_empty() {
        name17.clone()
    } else {
        name2.clone()
    };
    let mut default_instance_found = false;
    let default_coords = vec![F2Dot14::from_f32(0.0); f.font().axes().len()];
    for (index, instance) in f.font().named_instances().iter().enumerate() {
        if instance.location().coords() != default_coords {
            continue;
        } else {
            default_instance_found = true;
        }
        let subfamily_name = f
            .get_name_entry_strings(instance.subfamily_name_id())
            .next()
            .unwrap_or_else(|| format!("instance {}", index + 1));
        let postscript_name = instance
            .postscript_name_id()
            .and_then(|n| f.get_name_entry_strings(n).next())
            .unwrap_or("None".to_string());
        if !name17.is_empty() && subfamily_name != font_subfamily_name {
            problems.push(Status::fail("invalid-default-instance-subfamily-name", &format!(
                "{subfamily_name} instance has the same coordinates as the default instance; its subfamily name should be {font_subfamily_name}.\n\nNote: It is alternatively possible that Name ID 17 is incorrect, and should be set to the default instance subfamily name, {font_subfamily_name}, rather than '{name17}'. If the default instance is {subfamily_name}, NameID 17 is probably the problem."
            )))
        }
        if name17.is_empty() && subfamily_name != font_subfamily_name {
            problems.push(Status::fail("invalid-default-instance-subfamily-name", &format!(
                "{subfamily_name} instance has the same coordinates as the default instance; its subfamily name should be {font_subfamily_name}.\n\nNote: If the default instance really is meant to be called {subfamily_name}, the problem may be that the font lacks NameID 17, which should probably be present and set to {subfamily_name}."
            )))
        }
        if has_a_postscriptname && postscript_name != name6 {
            problems.push(Status::fail("invalid-default-instance-postscript-name", &format!(
                "{subfamily_name} instance has the same coordinates as the default instance; its postscript name should be {name6} instead of {postscript_name}."
            )));
        }
    }

    if !default_instance_found {
        problems.push(Status::fail(
            "missing-default-instance",
            "The font does not have a default instance.",
        ));
    }

    return_result(problems)
}

#[allow(clippy::unwrap_used, clippy::expect_used)]
#[cfg(test)]
mod tests {
    use super::*;
    use fontspector_checkapi::{
        codetesting::{
            add_table, assert_messages_contain, assert_pass, assert_results_contain, modify_fvar,
            run_check, set_fvar_instance_postscript_name_id, test_able,
        },
        StatusCode,
    };

    #[test]
    fn test_valid_default_instance_nameids_pass_cabin() {
        let testable = test_able("cabinvf/Cabin[wdth,wght].ttf");
        let result = run_check(valid_default_instance_nameids, testable);
        assert_pass(&result);
    }

    #[test]
    fn test_valid_default_instance_nameids_pass_mutatorsans() {
        let testable = test_able("mutatorsans-vf/MutatorSans-VF.ttf");
        let result = run_check(valid_default_instance_nameids, testable);
        assert_pass(&result);
    }

    #[test]
    fn test_valid_default_instance_nameids_fail() {
        let mut testable = test_able("cabinvf/Cabin[wdth,wght].ttf");
        // We intentionally create an new empty 'fvar' table to trigger the check failure.
        add_table(&mut testable, b"fvar");
        let results = run_check(valid_default_instance_nameids, testable);
        assert_results_contain(
            &results,
            StatusCode::Fail,
            Some("missing-default-instance".to_string()),
        );
        assert_messages_contain(&results, "The font does not have a default instance.");
    }

    #[test]
    fn test_valid_default_instance_nameids_invalid_subfamily_name() {
        for path in [
            "cabinvf/Cabin[wdth,wght].ttf",
            "mutatorsans-vf/MutatorSans-VF.ttf",
        ] {
            let mut testable = test_able(path);
            // The default instance gets a name ID which the font does not contain.
            modify_fvar(&mut testable, |fvar| {
                // MutatorSans mixes records with and without a postScriptNameID,
                // which write-fonts will not let us recompile as-is.
                for instance in fvar.axis_instance_arrays.instances.iter_mut() {
                    if instance.post_script_name_id.is_none() {
                        instance.post_script_name_id = Some(NameId::new(0xFFFF));
                    }
                }
                fvar.axis_instance_arrays
                    .instances
                    .get_mut(0)
                    .unwrap()
                    .subfamily_name_id = NameId::new(16);
                Ok(())
            })
            .unwrap();
            let results = run_check(valid_default_instance_nameids, testable);
            assert_results_contain(
                &results,
                StatusCode::Fail,
                Some("invalid-default-instance-subfamily-name".to_string()),
            );
        }
    }

    #[test]
    fn test_valid_default_instance_nameids_invalid_postscript_name() {
        // The non-default instance is given a postScriptNameID, so the default
        // instance's missing PostScript name no longer matches nameID 6.
        let mut cabin = test_able("cabinvf/Cabin[wdth,wght].ttf");
        set_fvar_instance_postscript_name_id(&mut cabin, 1, Some(256)).unwrap();
        let results = run_check(valid_default_instance_nameids, cabin);
        assert_results_contain(
            &results,
            StatusCode::Fail,
            Some("invalid-default-instance-postscript-name".to_string()),
        );

        // The default instance's own postScriptNameID is wrong.
        let mut mutator = test_able("mutatorsans-vf/MutatorSans-VF.ttf");
        set_fvar_instance_postscript_name_id(&mut mutator, 0, Some(261)).unwrap();
        let results = run_check(valid_default_instance_nameids, mutator);
        assert_results_contain(
            &results,
            StatusCode::Fail,
            Some("invalid-default-instance-postscript-name".to_string()),
        );
    }
}
