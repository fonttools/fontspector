use fontspector_checkapi::{prelude::*, skip, testfont, FileTypeConvert};
use serde_json::json;
use skrifa::{raw::TableProvider, GlyphId, GlyphNames};

use super::{
    contour_count, glyph_problem, CR_GLYPH_NAMES, NULL_GLYPH_NAMES, NULL_GLYPH_NAME_VARIANTS,
};

#[check(
    id = "monotype/glyphs/first_glyphs",
    rationale = "
        Monotype fonts reserve the first glyph slots for the standard control
        glyphs: glyph 1 is the NULL glyph (.null, null or NULL) with no contours
        and zero advance, glyph 2 is the carriage return (nonmarkingreturn or CR)
        with no contours and the same advance as the space, and glyph 3 is an
        empty space glyph. The font must contain exactly one NULL glyph.

        Glyph 0 (.notdef) is covered by universal/mandatory_glyphs.
    ",
    proposal = "https://github.com/Monotype/fontspector/issues/96",
    title = "Are the first glyphs (.null, CR, space) set up as expected?"
)]
fn first_glyphs(t: &Testable, context: &Context) -> CheckFnResult {
    let f = testfont!(t);
    let font = f.font();
    let glyph_names = GlyphNames::new(&font);
    let real_name = |gid: u32| {
        glyph_names
            .get(GlyphId::new(gid))
            .filter(|name| !name.is_synthesized())
            .map(|name| name.as_str().to_string())
    };
    skip!(
        (1..f.glyph_count.min(4) as u32).any(|gid| real_name(gid).is_none()),
        "no-glyph-names",
        "Glyph names are not available (e.g. post table format 3); cannot identify the first glyphs."
    );
    let hmtx = font.hmtx()?;
    let advance = |gid: u32| hmtx.advance(GlyphId::new(gid)).unwrap_or(0);
    let fail = |code: &str, gid: u32, message: String, actual, expected| {
        let mut status = Status::fail(code, &message);
        status.add_metadata(glyph_problem(
            &f,
            GlyphId::new(gid),
            None,
            Some(actual),
            Some(expected),
            &message,
        ));
        status
    };
    let mut problems = vec![];

    let null_glyphs = glyph_names
        .iter()
        .filter(|(_, name)| {
            !name.is_synthesized() && NULL_GLYPH_NAME_VARIANTS.contains(&name.as_str())
        })
        .map(|(gid, name)| (gid, name.as_str().to_string()))
        .collect::<Vec<_>>();
    if null_glyphs.len() > 1 {
        let message = format!(
            "The font has {} NULL glyphs, but should have exactly one:\n\n{}",
            null_glyphs.len(),
            bullet_list(context, null_glyphs.iter().map(|(_, name)| name))
        );
        let mut status = Status::fail("multiple-null-glyphs", &message);
        for (gid, _) in &null_glyphs {
            status.add_metadata(glyph_problem(
                &f,
                *gid,
                None,
                Some(json!({ "null_glyph_count": null_glyphs.len() })),
                Some(json!({ "null_glyph_count": 1 })),
                "Duplicate NULL glyph",
            ));
        }
        problems.push(status);
    }

    match real_name(1).as_deref() {
        Some(name) if NULL_GLYPH_NAMES.contains(&name) => {
            let contours = contour_count(&f, GlyphId::new(1))?;
            if contours > 0 {
                problems.push(fail(
                    "null-glyph-has-contours",
                    1,
                    format!("Glyph 1 '{name}' should have no contours, but has {contours}."),
                    json!({ "contours": contours }),
                    json!({ "contours": 0 }),
                ));
            }
            if advance(1) != 0 {
                problems.push(fail(
                    "null-glyph-has-advance",
                    1,
                    format!(
                        "Glyph 1 '{name}' should have an advance width of 0, but has {}.",
                        advance(1)
                    ),
                    json!({ "advance_width": advance(1) }),
                    json!({ "advance_width": 0 }),
                ));
            }
        }
        other => problems.push(fail(
            "bad-null-glyph-name",
            1,
            format!(
                "Glyph 1 is '{}'; it should be one of {}.",
                other.unwrap_or("<missing>"),
                NULL_GLYPH_NAMES.join(", ")
            ),
            json!({ "glyph_name": other }),
            json!({ "glyph_name": NULL_GLYPH_NAMES }),
        )),
    }

    let name3 = real_name(3);
    let space_ok = name3.as_deref() == Some("space");

    match real_name(2).as_deref() {
        Some(name) if CR_GLYPH_NAMES.contains(&name) => {
            let contours = contour_count(&f, GlyphId::new(2))?;
            if contours > 0 {
                problems.push(fail(
                    "cr-glyph-has-contours",
                    2,
                    format!("Glyph 2 '{name}' should have no contours, but has {contours}."),
                    json!({ "contours": contours }),
                    json!({ "contours": 0 }),
                ));
            }
            if space_ok && advance(2) != advance(3) {
                problems.push(fail(
                    "cr-width-differs-from-space",
                    2,
                    format!(
                        "Glyph 2 '{name}' advance width {} does not match the space width {}.",
                        advance(2),
                        advance(3)
                    ),
                    json!({ "advance_width": advance(2) }),
                    json!({ "advance_width": advance(3) }),
                ));
            }
        }
        other => problems.push(fail(
            "bad-cr-glyph-name",
            2,
            format!(
                "Glyph 2 is '{}'; it should be one of {}.",
                other.unwrap_or("<missing>"),
                CR_GLYPH_NAMES.join(", ")
            ),
            json!({ "glyph_name": other }),
            json!({ "glyph_name": CR_GLYPH_NAMES }),
        )),
    }

    if space_ok {
        let contours = contour_count(&f, GlyphId::new(3))?;
        if contours > 0 {
            problems.push(fail(
                "space-glyph-has-contours",
                3,
                format!("Glyph 3 'space' should have no contours, but has {contours}."),
                json!({ "contours": contours }),
                json!({ "contours": 0 }),
            ));
        }
    } else {
        problems.push(fail(
            "bad-space-glyph-name",
            3,
            format!(
                "Glyph 3 is '{}'; it should be 'space'.",
                name3.as_deref().unwrap_or("<missing>")
            ),
            json!({ "glyph_name": name3 }),
            json!({ "glyph_name": "space" }),
        ));
    }

    return_result(problems)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::first_glyphs;
    use crate::checks::monotype::glyphs::testing::{
        build_ttf, glyph, square, standard_first_four, Shape, TestGlyph,
    };
    use fontspector_checkapi::{
        codetesting::{assert_pass, assert_results_contain, run_check, test_able},
        StatusCode,
    };

    fn modified(gid: usize, change: impl FnOnce(&mut TestGlyph)) -> Vec<TestGlyph> {
        let mut glyphs = standard_first_four();
        change(glyphs.get_mut(gid).unwrap());
        glyphs
    }

    fn assert_fail(glyphs: Vec<TestGlyph>, code: &str) {
        let results = run_check(first_glyphs, build_ttf(&glyphs));
        assert_results_contain(&results, StatusCode::Fail, Some(code.to_string()));
    }

    #[test]
    fn test_standard_first_four_pass() {
        assert_pass(&run_check(first_glyphs, build_ttf(&standard_first_four())));
    }

    #[test]
    fn test_montserrat_pass() {
        let results = run_check(first_glyphs, test_able("montserrat/Montserrat-Regular.ttf"));
        assert_pass(&results);
    }

    #[test]
    fn test_ubuntu_mono_space_in_cr_slot() {
        let results = run_check(
            first_glyphs,
            test_able("ubuntusansmono/UbuntuMono[wght].ttf"),
        );
        assert_results_contain(&results, StatusCode::Fail, Some("bad-cr-glyph-name".into()));
        assert_results_contain(
            &results,
            StatusCode::Fail,
            Some("bad-space-glyph-name".into()),
        );
    }

    #[test]
    fn test_multiple_null_glyphs() {
        let mut glyphs = standard_first_four();
        glyphs.push(glyph("NULL", Shape::Empty, 0, None));
        assert_fail(glyphs, "multiple-null-glyphs");
    }

    #[test]
    fn test_bad_null_name() {
        assert_fail(modified(1, |g| g.name = "uni0000"), "bad-null-glyph-name");
    }

    #[test]
    fn test_null_contours_and_advance() {
        let glyphs = modified(1, |g| {
            g.shape = Shape::Path(square(0.0, 0.0, 10.0));
            g.advance = 100;
        });
        let results = run_check(first_glyphs, build_ttf(&glyphs));
        assert_results_contain(
            &results,
            StatusCode::Fail,
            Some("null-glyph-has-contours".into()),
        );
        assert_results_contain(
            &results,
            StatusCode::Fail,
            Some("null-glyph-has-advance".into()),
        );
    }

    #[test]
    fn test_cr_problems() {
        let glyphs = modified(2, |g| {
            g.shape = Shape::Path(square(0.0, 0.0, 10.0));
            g.advance = 300;
        });
        let results = run_check(first_glyphs, build_ttf(&glyphs));
        assert_results_contain(
            &results,
            StatusCode::Fail,
            Some("cr-glyph-has-contours".into()),
        );
        assert_results_contain(
            &results,
            StatusCode::Fail,
            Some("cr-width-differs-from-space".into()),
        );
    }

    #[test]
    fn test_bad_cr_name() {
        assert_fail(modified(2, |g| g.name = "uni000D"), "bad-cr-glyph-name");
    }

    #[test]
    fn test_space_problems() {
        assert_fail(
            modified(3, |g| g.shape = Shape::Path(square(0.0, 0.0, 10.0))),
            "space-glyph-has-contours",
        );
        assert_fail(modified(3, |g| g.name = "uni0020"), "bad-space-glyph-name");
    }
}
