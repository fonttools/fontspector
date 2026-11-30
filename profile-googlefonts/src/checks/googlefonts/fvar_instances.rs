use std::vec;

use fontspector_checkapi::{prelude::*, skip, testfont, FileTypeConvert, TestFont};
use google_fonts_axisregistry::build_fvar_instances;
use indexmap::{IndexMap, IndexSet};
use tabled::builder::Builder;

use crate::utils::build_expected_font;

#[check(
    id = "googlefonts/fvar_instances",
    rationale = "
        
        Check a font's fvar instance coordinates comply with our guidelines:
        https://googlefonts.github.io/gf-guide/variable.html#fvar-instances

        This check is skipped for fonts that have a Morph (MORF) axis
        since we allow users to define their own custom instances.
    
    ",
    proposal = "https://github.com/fonttools/fontbakery/pull/3800",
    title = "Check variable font instances",
    hotfix = fix_fvar_instances,
)]
fn fvar_instances(t: &Testable, _context: &Context) -> CheckFnResult {
    let f = testfont!(t);
    let mut problems = vec![];
    skip!(
        !f.is_variable_font(),
        "is-variable-font",
        "Font is not a variable font"
    );
    skip!(f.has_axis("MORF"), "has-morf", "Font has a MORF axis");
    let expected_font_data = build_expected_font(&f, &[])?;
    let expected_font = TestFont::new_from_data(&t.filename, &expected_font_data).map_err(|e| {
        FontspectorError::General(format!("Couldn't build expected font from data: {e}"))
    })?;
    let instances: IndexMap<String, _> = f.named_instances().collect();
    let expected_instances: IndexMap<String, _> = expected_font.named_instances().collect();
    let mut table = vec![];
    let mut done = IndexSet::new();
    for name in instances.keys().chain(expected_instances.keys()) {
        if done.contains(name) {
            continue;
        }
        done.insert(name);
        let mut row = IndexMap::new();
        row.insert("Name".to_string(), name.to_string());
        if let Some(font_instance) = instances.get(name) {
            row.insert(
                "current".to_string(),
                font_instance
                    .iter()
                    .map(|(k, v)| format!("{k}={v}"))
                    .collect::<Vec<_>>()
                    .join(", "),
            );
        }
        if let Some(expected_instance) = expected_instances.get(name) {
            row.insert(
                "expected".to_string(),
                expected_instance
                    .iter()
                    .map(|(k, v)| format!("{k}={v}"))
                    .collect::<Vec<_>>()
                    .join(", "),
            );
        }
        table.push(row);
    }
    table.sort_by(|a: &IndexMap<String, String>, b| a.get("expected").cmp(&b.get("expected")));
    let expected_names: IndexSet<_> = expected_instances.keys().collect();
    let current_names: IndexSet<_> = instances.keys().collect();
    let missing_names = expected_names
        .difference(&current_names)
        .collect::<Vec<_>>();
    let new_names = current_names
        .difference(&expected_names)
        .collect::<Vec<_>>();
    let same_names = current_names
        .intersection(&expected_names)
        .collect::<Vec<_>>();
    // same_names are the names that are in both current and expected instances, so these are safe to index
    #[allow(clippy::indexing_slicing)]
    let wght_wrong = expected_instances.values().all(|i| i.contains_key("wght"))
        && same_names
            .iter()
            .any(|i| instances[**i]["wght"] != expected_instances[**i]["wght"]);
    let mut md_table = Builder::from_iter(table.iter().map(|ix| {
        vec![
            ix.get("Name").map_or("Unknown", |s| s.as_ref()),
            ix.get("current").map_or("N/A", |s| s.as_ref()),
            ix.get("expected").map_or("N/A", |s| s.as_ref()),
        ]
    }));
    md_table.insert_record(0, vec!["Name", "current", "expected"]);
    #[allow(clippy::indexing_slicing)]
    if wght_wrong || !missing_names.is_empty() || !new_names.is_empty() {
        let mut hints = vec![];
        if !missing_names.is_empty() {
            hints.push("- Add missing instances");
        }
        if !new_names.is_empty() {
            hints.push("- Delete additional instances");
        }
        if wght_wrong {
            hints.push("- wght coordinates are wrong for some instances");
        }
        problems.push(Status::fail(
            "bad-fvar-instances",
            &format!(
                "fvar instances are incorrect:\n\n{}\n\n{}\n\n",
                hints.join("\n"),
                md_table.build().with(tabled::settings::Style::markdown())
            ),
        ));
    } else if same_names
        .into_iter()
        .any(|i| instances[*i] != expected_instances[*i])
    {
        problems.push(Status::warn(
            "suspicious-fvar-coords",
            &format!(
                "fvar instance coordinates for non-wght axes are not the same as the fvar defaults. This may be intentional so please check with the font author:\n\n{}\n\n",
                md_table.build().with(tabled::settings::Style::markdown())
            )
        ));
    }
    return_result(problems)
}

fn fix_fvar_instances(
    t: &mut Testable,
    _replies: Option<MoreInfoReplies>,
) -> Result<FixResult, FontspectorError> {
    let f = testfont!(t);
    if !f.is_variable_font() {
        return Ok(FixResult::Unfixable);
    }
    let new_binary = build_fvar_instances(&t.contents, None)
        .map_err(|e| FontspectorError::Fix(e.to_string()))?;
    t.set(new_binary);
    Ok(FixResult::Fixed)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::fvar_instances;
    use fontspector_checkapi::{
        codetesting::{
            assert_pass, assert_results_contain, assert_skip, modify_fvar, run_check,
            set_fvar_instance_coordinate, set_name_entry, test_able,
        },
        StatusCode,
    };
    use skrifa::raw::types::NameId;
    use write_fonts::{
        tables::fvar::{InstanceRecord, VariationAxisRecord},
        types::{Fixed, Tag},
    };

    fn add_morf_axis(testable: &mut fontspector_checkapi::Testable) {
        modify_fvar(testable, |fvar| {
            fvar.axis_instance_arrays.axes.push(VariationAxisRecord {
                axis_tag: Tag::new(b"MORF"),
                min_value: Fixed::from_f64(0.0),
                default_value: Fixed::from_f64(0.0),
                max_value: Fixed::from_f64(100.0),
                flags: 0,
                axis_name_id: NameId::new(300),
            });
            for instance in fvar.axis_instance_arrays.instances.iter_mut() {
                instance.coordinates.push(Fixed::from_f64(0.0));
            }
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn test_fvar_instances_bad_name_and_missing_instances() {
        let mut testable = test_able("cabinvf/Cabin[wdth,wght].ttf");
        assert_pass(&run_check(fvar_instances, testable.clone()));

        set_name_entry(
            &mut testable,
            3,
            1,
            0x0409,
            NameId::new(258),
            "foo".to_string(),
        );
        let results = run_check(fvar_instances, testable.clone());
        assert_results_contain(
            &results,
            StatusCode::Fail,
            Some("bad-fvar-instances".to_string()),
        );

        set_name_entry(
            &mut testable,
            3,
            1,
            0x0409,
            NameId::new(258),
            "Regular".to_string(),
        );
        assert_pass(&run_check(fvar_instances, testable.clone()));

        modify_fvar(&mut testable, |fvar| {
            fvar.axis_instance_arrays.instances.clear();
            Ok(())
        })
        .unwrap();
        let results = run_check(fvar_instances, testable);
        assert_results_contain(
            &results,
            StatusCode::Fail,
            Some("bad-fvar-instances".to_string()),
        );
    }

    #[test]
    fn test_fvar_instances_markazi_coordinates() {
        let mut testable = test_able("broken_markazitext/MarkaziText-VF.ttf");
        let results = run_check(fvar_instances, testable.clone());
        assert_results_contain(
            &results,
            StatusCode::Fail,
            Some("bad-fvar-instances".to_string()),
        );

        for (index, wght) in [400.0, 500.0, 600.0, 700.0].into_iter().enumerate() {
            set_fvar_instance_coordinate(&mut testable, index, "wght", wght).unwrap();
        }
        assert_pass(&run_check(fvar_instances, testable));
    }

    #[test]
    fn test_fvar_instances_oswald_names_and_morf() {
        let mut testable = test_able("varfont/Oswald-VF.ttf");
        assert_pass(&run_check(fvar_instances, testable.clone()));

        // Zero all instance coordinates.
        let mut zeroed = testable.clone();
        modify_fvar(&mut zeroed, |fvar| {
            for instance in fvar.axis_instance_arrays.instances.iter_mut() {
                for coordinate in instance.coordinates.iter_mut() {
                    *coordinate = Fixed::from_f64(0.0);
                }
            }
            Ok(())
        })
        .unwrap();
        let results = run_check(fvar_instances, zeroed);
        assert_results_contain(
            &results,
            StatusCode::Fail,
            Some("bad-fvar-instances".to_string()),
        );

        modify_fvar(&mut testable, |fvar| {
            for instance in fvar.axis_instance_arrays.instances.iter_mut() {
                instance.subfamily_name_id = NameId::new(300);
            }
            Ok(())
        })
        .unwrap();
        set_name_entry(
            &mut testable,
            3,
            1,
            0x0409,
            NameId::new(300),
            "ExtraBlack Condensed 300pt".to_string(),
        );
        let results = run_check(fvar_instances, testable);
        assert_results_contain(
            &results,
            StatusCode::Fail,
            Some("bad-fvar-instances".to_string()),
        );

        // Fonts with a MORF axis are allowed custom instances.
        let mut morf = test_able("varfont/Oswald-VF.ttf");
        add_morf_axis(&mut morf);
        assert_skip(&run_check(fvar_instances, morf));
    }

    #[test]
    fn test_fvar_instances_cabin_family() {
        let results = run_check(fvar_instances, test_able("cabinvfbeta/CabinVFBeta.ttf"));
        assert_results_contain(
            &results,
            StatusCode::Fail,
            Some("bad-fvar-instances".to_string()),
        );

        assert_pass(&run_check(
            fvar_instances,
            test_able("cabinvf/Cabin[wdth,wght].ttf"),
        ));
        assert_pass(&run_check(
            fvar_instances,
            test_able("cabinvf/Cabin-Italic[wdth,wght].ttf"),
        ));

        // Add an instance which is not a multiple of 100.
        let mut testable = test_able("cabinvf/Cabin[wdth,wght].ttf");
        modify_fvar(&mut testable, |fvar| {
            let axes = &fvar.axis_instance_arrays.axes;
            let mut coordinates = vec![Fixed::from_f64(0.0); axes.len()];
            for (slot, axis) in coordinates.iter_mut().zip(axes) {
                if axis.axis_tag == Tag::new(b"wght") {
                    *slot = Fixed::from_f64(450.0);
                } else if axis.axis_tag == Tag::new(b"wdth") {
                    *slot = Fixed::from_f64(100.0);
                }
            }
            fvar.axis_instance_arrays.instances.push(InstanceRecord {
                subfamily_name_id: NameId::new(300),
                flags: 0,
                coordinates,
                post_script_name_id: None,
            });
            Ok(())
        })
        .unwrap();
        set_name_entry(
            &mut testable,
            3,
            1,
            0x0409,
            NameId::new(300),
            "Book".to_string(),
        );
        let results = run_check(fvar_instances, testable);
        assert_results_contain(
            &results,
            StatusCode::Fail,
            Some("bad-fvar-instances".to_string()),
        );
    }
}
