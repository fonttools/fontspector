use fontspector_checkapi::{
    pens::BezGlyph, prelude::*, testfont, FileTypeConvert, TestFont, DEFAULT_LOCATION,
};
use kurbo::{BezPath, PathEl};
use linesweeper::{BinaryOp, FillRule};
use skrifa::GlyphId;

use super::glyph_problem;

/// A glyph outline is self-intersecting or has crossing overlaps when NonZero and
/// EvenOdd union differ. Same approach as profile-universal `overlaps_bit::has_overlaps`.
fn fill_rule_ambiguous(path: &BezPath) -> Result<bool, linesweeper::Error> {
    let empty = BezPath::new();
    let non_zero = linesweeper::binary_op(path, &empty, FillRule::NonZero, BinaryOp::Union)?;
    let even_odd = linesweeper::binary_op(path, &empty, FillRule::EvenOdd, BinaryOp::Union)?;
    Ok(non_zero != even_odd)
}

fn contours_overlap_in_area(a: &BezPath, b: &BezPath) -> Result<bool, linesweeper::Error> {
    Ok(!linesweeper::binary_op(a, b, FillRule::EvenOdd, BinaryOp::Intersection)?.is_empty())
}

/// A single closed subpath that crosses itself produces multiple outer regions when
/// linesweeper unions it, or different results under NonZero vs EvenOdd fill.
fn path_self_intersects(path: &BezPath) -> Result<bool, linesweeper::Error> {
    if fill_rule_ambiguous(path)? {
        return Ok(true);
    }
    let union = linesweeper::binary_op(path, &BezPath::new(), FillRule::EvenOdd, BinaryOp::Union)?;
    Ok(union.grouped().len() > 1)
}

fn unify_contours(contours: &[BezPath]) -> BezPath {
    let mut path = BezPath::new();
    for contour in contours {
        path.extend(contour);
    }
    path
}

fn closed_subpaths(path: &BezPath) -> Vec<BezPath> {
    path.subpaths()
        .map(|elements| {
            let mut sub = BezPath::new();
            for element in elements {
                sub.push(*element);
            }
            sub
        })
        .filter(|sub| {
            sub.elements()
                .iter()
                .any(|el| matches!(el, PathEl::ClosePath))
        })
        .collect()
}

#[check(
    id = "monotype/glyphs/contour_integrity",
    rationale = "
        A contour that crosses itself renders unpredictably: depending on the
        fill rule, parts of the glyph can drop out or be filled twice, and
        hinting and stem detection become unreliable. Self-intersections should
        always be removed.

        Overlapping contours (separate contours that cross each other) are
        common in variable fonts and are reported for information only, and
        only for static fonts, where overlaps are normally removed in production.

        Detection uses linesweeper boolean ops on kurbo outlines (the same
        primitives as universal/overlaps_bit).

        Contour orientation is verified by universal/outline_direction.
    ",
    proposal = "https://github.com/Monotype/fontspector/issues/99",
    title = "Are contours free of self-intersections and overlaps?"
)]
fn contour_integrity(t: &Testable, context: &Context) -> CheckFnResult {
    let f = testfont!(t);
    let report_overlaps = !f.is_variable_font();
    let mut self_intersecting = vec![];
    let mut overlapping = vec![];
    for gid in f.all_glyphs() {
        let mut pen = BezGlyph::default();
        f.draw_glyph(gid, &mut pen, DEFAULT_LOCATION)?;
        let subpaths: Vec<BezPath> = pen
            .0
            .iter()
            .flat_map(closed_subpaths)
            .collect();
        if subpaths.is_empty() {
            continue;
        }

        let mut per_subpath_ambiguous = false;
        for subpath in &subpaths {
            if path_self_intersects(subpath).unwrap_or(false) {
                per_subpath_ambiguous = true;
                break;
            }
        }
        if per_subpath_ambiguous {
            self_intersecting.push(gid);
            continue;
        }

        if report_overlaps && subpaths.len() > 1 {
            let mut cross_contours =
                fill_rule_ambiguous(&unify_contours(&subpaths)).unwrap_or(false);
            if !cross_contours {
                'pairs: for i in 0..subpaths.len() {
                    for j in (i + 1)..subpaths.len() {
                        let (Some(a), Some(b)) = (subpaths.get(i), subpaths.get(j)) else {
                            continue;
                        };
                        if contours_overlap_in_area(a, b).unwrap_or(false) {
                            cross_contours = true;
                            break 'pairs;
                        }
                    }
                }
            }
            if cross_contours {
                overlapping.push(gid);
            }
        }
    }

    let mut problems = vec![];
    if !self_intersecting.is_empty() {
        let mut status = Status::warn(
            "self-intersecting-contour",
            &format!(
                "The following glyphs have a self-intersecting contour:\n\n{}",
                glyph_list(&f, context, &self_intersecting)
            ),
        );
        for gid in self_intersecting {
            status.add_metadata(glyph_problem(
                &f,
                gid,
                None,
                None,
                None,
                "Glyph has a self-intersecting contour",
            ));
        }
        problems.push(status);
    }
    if !overlapping.is_empty() {
        let mut status = Status::info(
            "overlapping-contours",
            &format!(
                "The following glyphs have overlapping contours:\n\n{}",
                glyph_list(&f, context, &overlapping)
            ),
        );
        for gid in overlapping {
            status.add_metadata(glyph_problem(
                &f,
                gid,
                None,
                None,
                None,
                "Glyph has overlapping contours",
            ));
        }
        problems.push(status);
    }
    return_result(problems)
}

fn glyph_list(f: &TestFont, context: &Context, gids: &[GlyphId]) -> String {
    bullet_list(
        context,
        gids.iter().map(|gid| f.glyph_name_for_id_synthesise(*gid)),
    )
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::checks::monotype::glyphs::testing::{
        build_ttf, glyph, square, standard_first_four, Shape,
    };
    use fontspector_checkapi::{
        codetesting::{assert_pass, assert_results_contain, run_check},
        StatusCode,
    };
    use kurbo::BezPath;

    fn bowtie() -> BezPath {
        let mut path = BezPath::new();
        path.move_to((0.0, 0.0));
        path.line_to((400.0, 400.0));
        path.line_to((400.0, 0.0));
        path.line_to((0.0, 400.0));
        path.close_path();
        path
    }

    fn font_with(name: &'static str, path: BezPath) -> fontspector_checkapi::Testable {
        let mut glyphs = standard_first_four();
        glyphs.push(glyph(name, Shape::Path(path), 500, Some('a')));
        build_ttf(&glyphs)
    }

    #[test]
    fn test_bowtie_self_intersects() {
        assert!(path_self_intersects(&bowtie()).unwrap());
    }

    #[test]
    fn test_fill_rule_ambiguous_square() {
        assert!(!fill_rule_ambiguous(&square(0.0, 0.0, 400.0)).unwrap());
    }

    #[test]
    fn test_clean_glyph_passes() {
        assert_pass(&run_check(
            contour_integrity,
            font_with("a", square(0.0, 0.0, 400.0)),
        ));
    }

    #[test]
    fn test_self_intersection_warns() {
        let results = run_check(contour_integrity, font_with("a", bowtie()));
        assert_results_contain(
            &results,
            StatusCode::Warn,
            Some("self-intersecting-contour".into()),
        );
    }

    #[test]
    fn test_overlapping_contours_info() {
        let mut path = square(0.0, 0.0, 400.0);
        path.extend(square(200.0, 200.0, 400.0));
        let results = run_check(contour_integrity, font_with("a", path));
        assert_results_contain(
            &results,
            StatusCode::Info,
            Some("overlapping-contours".into()),
        );
    }

    #[test]
    fn test_counter_is_not_overlap() {
        let mut path = square(0.0, 0.0, 400.0);
        path.extend(square(100.0, 100.0, 200.0));
        assert_pass(&run_check(contour_integrity, font_with("o", path)));
    }
}
