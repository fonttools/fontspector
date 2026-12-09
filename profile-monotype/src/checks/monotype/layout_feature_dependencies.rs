//
// layout_feature_dependencies.rs
//
// Copyright © 2026 Monotype Imaging, Inc. All rights reserved
//
//! OpenType layout feature dependencies (clearance IDs 204, 204b).
//! Sniffer originally enforced subs → sinf; clearance 204b adds the reverse pairing.

use fontspector_checkapi::{prelude::*, skip, testfont, FileTypeConvert};
use skrifa::raw::TableProvider;

fn gsub_has_feature_with_prefix(font: &fontspector_checkapi::TestFont<'_>, prefix: &str) -> bool {
    font.feature_records(true)
        .any(|(record, _)| record.feature_tag().to_string().starts_with(prefix))
}

fn layout_feature_dependency_statuses(font: &fontspector_checkapi::TestFont<'_>) -> Vec<Status> {
    let has_subs = gsub_has_feature_with_prefix(font, "subs");
    let has_sinf = gsub_has_feature_with_prefix(font, "sinf");
    let mut out = Vec::new();
    if has_subs && !has_sinf {
        out.push(Status::warn(
            "subs-without-sinf",
            "GSUB has a 'subs' feature but no 'sinf' feature.",
        ));
    }
    if has_sinf && !has_subs {
        out.push(Status::warn(
            "sinf-without-subs",
            "GSUB has a 'sinf' feature but no 'subs' feature.",
        ));
    }
    out
}

#[check(
    id = "monotype/layout_feature_dependencies",
    rationale = "
        Subscript ('subs') and scientific inferiors ('sinf') are paired in Monotype clearance.
        If either feature is present in GSUB, the other should be present too. InDesign can
        treat an unpaired feature as missing or broken.
    ",
    proposal = "https://github.com/Monotype/fontspector/issues/93",
    title = "Are dependent OpenType features present?"
)]
fn layout_feature_dependencies(t: &Testable, _context: &Context) -> CheckFnResult {
    let font = testfont!(t);
    if font.font().gsub().is_err() {
        skip!("no-gsub", "No GSUB table");
    }
    return_result(layout_feature_dependency_statuses(&font))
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

    #[test]
    fn warn_when_sinf_without_subs() {
        let mut testable = test_able("mada/Mada-Regular.ttf");
        set_gsub_features(&mut testable, &[b"sinf"]);
        assert_results_contain(
            &run_check(layout_feature_dependencies, testable),
            StatusCode::Warn,
            Some("sinf-without-subs".to_string()),
        );
    }
}
