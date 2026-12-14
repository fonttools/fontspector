use std::collections::HashSet;

use fontspector_checkapi::{prelude::*, testfont, FileTypeConvert};
use skrifa::MetadataProvider;

use super::{contour_count, glyph_problem, CR_GLYPH_NAMES, NULL_GLYPH_NAME_VARIANTS};

#[check(
    id = "monotype/glyphs/empty_glyphs",
    rationale = "
        A glyph that is not mapped to a Unicode codepoint can only be reached
        through OpenType layout features. Such a glyph without an outline is
        usually a leftover or a construction error.

        The NULL and carriage return glyphs are exempt; their setup is verified
        by monotype/glyphs/first_glyphs.
    ",
    proposal = "https://github.com/Monotype/fontspector/issues/98",
    title = "Do unencoded glyphs have outlines?"
)]
fn empty_glyphs(t: &Testable, context: &Context) -> CheckFnResult {
    let f = testfont!(t);
    let encoded = f
        .font()
        .charmap()
        .mappings()
        .map(|(_, gid)| gid)
        .collect::<HashSet<_>>();
    let mut empties = vec![];
    for gid in f.all_glyphs().filter(|gid| !encoded.contains(gid)) {
        let name = f.glyph_name_for_id_synthesise(gid);
        if NULL_GLYPH_NAME_VARIANTS.contains(&name.as_str())
            || CR_GLYPH_NAMES.contains(&name.as_str())
        {
            continue;
        }
        if contour_count(&f, gid)? == 0 {
            empties.push((gid, name));
        }
    }
    if empties.is_empty() {
        return Ok(Status::just_one_pass());
    }
    let mut status = Status::fail(
        "unencoded-glyph-empty",
        &format!(
            "The following glyphs are not mapped to a Unicode codepoint and have no outline:\n\n{}",
            bullet_list(
                context,
                empties
                    .iter()
                    .map(|(gid, name)| format!("{name} (glyph ID {})", gid.to_u32()))
            )
        ),
    );
    for (gid, _) in empties {
        status.add_metadata(glyph_problem(
            &f,
            gid,
            None,
            None,
            None,
            "Unencoded glyph has no outline",
        ));
    }
    return_result(vec![status])
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::empty_glyphs;
    use crate::checks::monotype::glyphs::testing::{
        build_ttf, glyph, square, standard_first_four, Shape,
    };
    use fontspector_checkapi::{
        codetesting::{assert_messages_contain, assert_pass, assert_results_contain, run_check},
        Metadata, StatusCode,
    };

    #[test]
    fn test_unencoded_with_outline_passes() {
        let mut glyphs = standard_first_four();
        glyphs.push(glyph(
            "a.alt",
            Shape::Path(square(0.0, 0.0, 400.0)),
            500,
            None,
        ));
        glyphs.push(glyph("a", Shape::Composite(vec![4]), 500, Some('a')));
        assert_pass(&run_check(empty_glyphs, build_ttf(&glyphs)));
    }

    #[test]
    fn test_unencoded_null_and_cr_are_exempt() {
        let mut glyphs = standard_first_four();
        for g in glyphs.iter_mut().filter(|g| g.name != "space") {
            g.codepoint = None;
        }
        let results = run_check(empty_glyphs, build_ttf(&glyphs));
        assert_pass(&results);
    }

    #[test]
    fn test_unencoded_empty_glyph_fails() {
        let mut glyphs = standard_first_four();
        glyphs.push(glyph("space.frac", Shape::Empty, 100, None));
        let results = run_check(empty_glyphs, build_ttf(&glyphs));
        assert_results_contain(
            &results,
            StatusCode::Fail,
            Some("unencoded-glyph-empty".into()),
        );
        assert_messages_contain(&results, "space.frac");
    }

    #[test]
    fn test_one_status_with_metadata_per_glyph() {
        let mut glyphs = standard_first_four();
        glyphs.push(glyph("space.frac", Shape::Empty, 100, None));
        glyphs.push(glyph("space.tf", Shape::Empty, 100, None));
        let results = run_check(empty_glyphs, build_ttf(&glyphs)).unwrap();
        let statuses = results.subresults;
        assert_eq!(statuses.len(), 1);
        let names = statuses
            .first()
            .unwrap()
            .metadata
            .iter()
            .map(|m| match m {
                Metadata::GlyphProblem { glyph_name, .. } => glyph_name.clone(),
                _ => panic!("unexpected metadata"),
            })
            .collect::<Vec<_>>();
        assert_eq!(names, vec!["space.frac", "space.tf"]);
    }
}
