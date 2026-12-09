//
// layout_feature_dependencies.rs
//
// Copyright © 2026 Monotype Imaging, Inc. All rights reserved
//
//! OpenType layout feature dependencies (clearance ID 204).
//! Mirrors `fonttoolkit/cli/FontSniffer.py` (`check_OTFeatures`): subs requires sinf in GSUB.

use fontspector_checkapi::{prelude::*, skip, testfont, FileTypeConvert};
use skrifa::raw::TableProvider;

fn gsub_has_feature_with_prefix(font: &fontspector_checkapi::TestFont<'_>, prefix: &str) -> bool {
    font.feature_records(true)
        .any(|(record, _)| record.feature_tag().to_string().starts_with(prefix))
}

fn subs_without_sinf_status(font: &fontspector_checkapi::TestFont<'_>) -> Option<Status> {
    if !gsub_has_feature_with_prefix(font, "subs") {
        return None;
    }
    if gsub_has_feature_with_prefix(font, "sinf") {
        return None;
    }
    Some(Status::warn(
        "subs-without-sinf",
        "GSUB has a 'subs' feature but no 'sinf' feature.",
    ))
}

#[check(
    id = "monotype/layout_feature_dependencies",
    rationale = "
        When a font implements the subscript ('subs') feature, InDesign also expects the
        scientific inferiors ('sinf') feature to be present in GSUB. If 'sinf' is missing,
        InDesign can treat related features as broken.
    ",
    proposal = "https://github.com/Monotype/fontspector/issues/93",
    title = "Are dependent OpenType features present?"
)]
fn layout_feature_dependencies(t: &Testable, _context: &Context) -> CheckFnResult {
    let font = testfont!(t);
    if font.font().gsub().is_err() {
        skip!("no-gsub", "No GSUB table");
    }
    return_result(
        subs_without_sinf_status(&font)
            .into_iter()
            .collect::<Vec<_>>(),
    )
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use fontspector_checkapi::{
        codetesting::{assert_pass, assert_results_contain, run_check, test_able},
        FileTypeConvert, StatusCode, Testable, TTF,
    };
    use skrifa::raw::TableProvider;
    use write_fonts::{
        from_obj::ToOwnedTable,
        tables::{
            gsub::Gsub,
            layout::{Feature, FeatureList, FeatureRecord},
        },
        types::Tag,
    };

    use super::layout_feature_dependencies;

    fn set_gsub_features(t: &mut Testable, tags: &[&[u8; 4]]) {
        let f = TTF.from_testable(t).unwrap();
        let mut gsub: Gsub = f.font().gsub().unwrap().to_owned_table();
        let feature_list = FeatureList::new(
            tags.iter()
                .map(|tag| FeatureRecord::new(Tag::new(tag), Feature::new(None, vec![])))
                .collect(),
        );
        gsub.feature_list = feature_list.into();
        t.contents = f.rebuild_with_new_table(&gsub).unwrap();
    }

    #[test]
    fn pass_when_no_subs_feature() {
        assert_pass(&run_check(
            layout_feature_dependencies,
            test_able("mada/Mada-Regular.ttf"),
        ));
    }

    #[test]
    fn pass_when_subs_and_sinf_present() {
        let mut testable = test_able("mada/Mada-Regular.ttf");
        set_gsub_features(&mut testable, &[b"sinf", b"subs"]);
        assert_pass(&run_check(layout_feature_dependencies, testable));
    }

    #[test]
    fn warn_when_subs_without_sinf() {
        let mut testable = test_able("mada/Mada-Regular.ttf");
        set_gsub_features(&mut testable, &[b"subs"]);
        assert_results_contain(
            &run_check(layout_feature_dependencies, testable),
            StatusCode::Warn,
            Some("subs-without-sinf".to_string()),
        );
    }
}
