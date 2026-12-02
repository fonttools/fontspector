use std::collections::HashSet;

use fontspector_checkapi::{prelude::*, skip, testfont, FileTypeConvert, Metadata};
use serde_json::json;
use skrifa::Tag;

#[check(
    id = "cjk_chws_feature",
    rationale = "
        The W3C recommends the addition of chws and vchw features to CJK fonts
        to enhance the spacing of glyphs in environments which do not fully support
        JLREQ layout rules.

        The chws_tool utility (https://github.com/googlefonts/chws_tool) can be used
        to add these features automatically.
    ",
    title = "Does the font contain chws and vchw features?",
    proposal = "https://github.com/fonttools/fontbakery/issues/3363"
)]
fn cjk_chws_feature(f: &Testable, context: &Context) -> CheckFnResult {
    let font = testfont!(f);
    let mut problems = vec![];
    skip!(
        !font.is_cjk_font(Some(context)),
        "not-cjk",
        "Not a CJK font."
    );
    let message = "feature not found in font. Use chws_tool (https://github.com/googlefonts/chws_tool) to add it.";
    let tags: HashSet<Tag> = font
        .feature_records(false)
        .map(|(r, _)| r.feature_tag())
        .collect();

    let mut missing_features = vec![];
    if !tags.contains(&Tag::new(b"chws")) {
        let msg = format!("chws {message}");
        let mut status = Status::warn("missing-chws-feature", &msg);
        status.add_metadata(Metadata::FontProblem {
            message: msg.clone(),
            context: Some(json!({
                "missing_feature": "chws",
                "reason": "Enhances spacing of glyphs in CJK fonts for environments which do not fully support JLREQ layout rules"
            })),
        });
        problems.push(status);
        missing_features.push("chws");
    }
    if !tags.contains(&Tag::new(b"vchw")) {
        let msg = format!("vchw {message}");
        let mut status = Status::warn("missing-vchw-feature", &msg);
        status.add_metadata(Metadata::FontProblem {
            message: msg.clone(),
            context: Some(json!({
                "missing_feature": "vchw",
                "reason": "Vertical variant of chws feature for vertical text layout"
            })),
        });
        problems.push(status);
        missing_features.push("vchw");
    }
    return_result(problems)
}

#[cfg(test)]
mod tests {
    use super::cjk_chws_feature;
    use fontspector_checkapi::{
        codetesting::{assert_pass, assert_results_contain, assert_skip, run_check, test_able},
        StatusCode,
    };

    #[test]
    fn test_cjk_chws_feature_skip_not_cjk() {
        let testable = test_able("cabin/Cabin-Regular.ttf");
        let results = run_check(cjk_chws_feature, testable);
        assert_skip(&results);
    }

    #[test]
    fn test_cjk_chws_features_missing_and_present() {
        // Regenerate the fixtures from the workspace root:
        // from fontTools import subset
        // from fontTools.ttLib import TTFont
        // from fontTools.ttLib.tables.otTables import Feature, FeatureRecord
        // font = TTFont("fontspector-py/data/test/cjk/YujiBoku-Regular.ttf")
        // font.recalcTimestamp = False
        // cps = sorted(cp for cp in font.getBestCmap() if 0x4e00 <= cp <= 0x9fff)[:200]
        // options = subset.Options()
        // options.layout_features = ["*"]
        // subsetter = subset.Subsetter(options)
        // subsetter.populate(unicodes=cps)
        // subsetter.subset(font)
        // font.save("resources/test/cjk/YujiBoku-chws-missing.ttf")
        // for tag in ("chws", "vchw"):
        //     record = FeatureRecord()
        //     record.FeatureTag = tag
        //     record.Feature = Feature()
        //     record.Feature.FeatureParams = None
        //     record.Feature.LookupListIndex = []
        //     record.Feature.LookupCount = 0
        //     font["GSUB"].table.FeatureList.FeatureRecord.append(record)
        // font["GSUB"].table.FeatureList.FeatureRecord.sort(key=lambda r: r.FeatureTag)
        // font.save("resources/test/cjk/YujiBoku-chws-present.ttf")
        let missing = test_able("cjk/YujiBoku-chws-missing.ttf");
        let results = run_check(cjk_chws_feature, missing);
        assert_results_contain(
            &results,
            StatusCode::Warn,
            Some("missing-chws-feature".into()),
        );
        assert_results_contain(
            &results,
            StatusCode::Warn,
            Some("missing-vchw-feature".into()),
        );

        let present = test_able("cjk/YujiBoku-chws-present.ttf");
        assert_pass(&run_check(cjk_chws_feature, present));
    }
}
