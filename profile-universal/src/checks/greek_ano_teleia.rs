use fontspector_checkapi::{
    pens::BezGlyph, prelude::*, skip, testfont, FileTypeConvert, Metadata, TestFont,
    DEFAULT_LOCATION,
};
use kurbo::{Rect, Shape};
use serde_json::json;
use skrifa::{GlyphId, MetadataProvider};

const COLON: u32 = 0x003A;
const GREEK_ANO_TELEIA: u32 = 0x0387;
const GREEK_SMALL_LETTER_ALPHA: u32 = 0x03B1;

fn bounds(f: &TestFont, gid: GlyphId) -> Result<Option<Rect>, FontspectorError> {
    let mut pen = BezGlyph::default();
    f.draw_glyph(gid, &mut pen, DEFAULT_LOCATION)?;
    Ok(pen
        .iter()
        .map(|path| path.bounding_box())
        .reduce(|a, b| a.union(b)))
}

#[check(
    id = "greek_ano_teleia",
    title = "Check that U+0387 GREEK ANO TELEIA is at the height of the upper dot of the colon.",
    rationale = "
        The ano teleia (U+0387) is the Greek semicolon. Its name means \"upper dot\", and
        it is drawn at the height of the upper dot of the colon.

        When it sits on the baseline, readers see a full stop instead. When it is a copy of
        the Latin middle dot (U+00B7), it is usually too low next to Greek lowercase letters.

        To fix this in a font editor, give U+0387 its own glyph and move the dot up to
        align with the upper dot of the colon. U+00B7 can keep its own height, but Unicode
        normalization turns U+0387 into U+00B7, so a locl substitution from U+00B7 to the
        ano teleia for Greek is useful as well.
    ",
    proposal = "https://github.com/notofonts/latin-greek-cyrillic/issues/297"
)]
fn greek_ano_teleia(t: &Testable, context: &Context) -> CheckFnResult {
    let f = testfont!(t);
    let codepoints = f.codepoints(Some(context));
    skip!(
        !codepoints.contains(&GREEK_ANO_TELEIA)
            || !codepoints.contains(&GREEK_SMALL_LETTER_ALPHA)
            || !codepoints.contains(&COLON),
        "glyphs-missing",
        "This check will only run on fonts that have glyphs U+003A, U+0387 and U+03B1"
    );

    let charmap = f.font().charmap();
    #[allow(clippy::unwrap_used)] // We just tested for it
    let ano_teleia = charmap.map(GREEK_ANO_TELEIA).unwrap();
    #[allow(clippy::unwrap_used)] // We just tested for it
    let colon = charmap.map(COLON).unwrap();
    let (Some(dot), Some(colon)) = (bounds(&f, ano_teleia)?, bounds(&f, colon)?) else {
        skip!("no-outlines", "U+003A or U+0387 has no outline");
    };

    let distance = colon.height() - dot.height();
    skip!(
        distance <= 0.0,
        "not-a-dot",
        "U+0387 is as tall as the colon"
    );

    // 0 is the lower dot of the colon, 1 is the upper dot
    let height = (dot.y0 - colon.y0) / distance;
    let (mut status, message) = if height < 0.1 {
        let message = "The ano teleia (U+0387) is on the baseline and looks like a full stop. It should be at the height of the upper dot of the colon.";
        (Status::fail("baseline", message), message)
    } else if height < 0.85 {
        let message = "The ano teleia (U+0387) is lower than the upper dot of the colon.";
        (Status::warn("too-low", message), message)
    } else {
        return Ok(Status::just_one_pass());
    };
    status.add_metadata(Metadata::GlyphProblem {
        glyph_name: f.glyph_name_for_id_synthesise(ano_teleia),
        glyph_id: ano_teleia.to_u32(),
        userspace_location: None,
        position: None,
        actual: Some(json!({ "y_min": dot.y0, "y_max": dot.y1 })),
        expected: Some(json!({ "y_max": colon.y1 })),
        message: message.to_string(),
    });
    return_result(vec![status])
}

#[cfg(test)]
mod tests {
    use super::*;

    use fontspector_checkapi::codetesting::{
        assert_pass, assert_results_contain, assert_skip, remap_glyph, run_check, test_able,
    };
    use fontspector_checkapi::StatusCode;

    #[allow(clippy::expect_used)]
    #[test]
    fn test_greek_ano_teleia() {
        let mut testable = test_able("notosans/static/NotoSans-Regular.ttf");
        assert_pass(&run_check(greek_ano_teleia, testable.clone()));

        remap_glyph(&mut testable, GREEK_ANO_TELEIA, "period").expect("remap failed");
        assert_results_contain(
            &run_check(greek_ano_teleia, testable),
            StatusCode::Fail,
            Some("baseline".to_string()),
        );

        // Here it is a copy of the middle dot
        let testable = test_able("varfont/OpenSans[wdth,wght].ttf");
        assert_results_contain(
            &run_check(greek_ano_teleia, testable),
            StatusCode::Warn,
            Some("too-low".to_string()),
        );

        // No Greek
        let testable = test_able("nunito/Nunito-Regular.ttf");
        assert_skip(&run_check(greek_ano_teleia, testable));
    }
}
