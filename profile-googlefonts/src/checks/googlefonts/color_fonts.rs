use fontspector_checkapi::{prelude::*, testfont, FileTypeConvert};
use skrifa::raw::TableProvider;

const NANOEMOJI_ADVICE : &str = "You can do it by using the maximum_color tool provided by the nanoemoji project:\nhttps://github.com/googlefonts/nanoemoji";

#[check(
    id = "googlefonts/color_fonts",
    rationale = "
        COLR v0 fonts are widely supported in most browsers so they do not require
        an SVG color table. However, some environments (e.g. Safari, Adobe apps)
        do not currently support COLR v1 so we need to add an SVG table to these fonts,
        except in the case of variable fonts, since SVG does not support
        OpenType Variations.

        To automatically generate compatible SVG/COLR tables,
        run the maximum_color tool in nanoemoji:
        https://github.com/googlefonts/nanoemoji
    ",
    proposal = "https://googlefonts.github.io/gf-guide/color.html",
    proposal = "https://github.com/fonttools/fontbakery/issues/3886",
    proposal = "https://github.com/fonttools/fontbakery/issues/3888",
    proposal = "https://github.com/fonttools/fontbakery/pull/3889",
    proposal = "https://github.com/fonttools/fontbakery/issues/4131",
    title = "Ensure font has the expected color font tables."
)]
fn color_fonts(t: &Testable, _context: &Context) -> CheckFnResult {
    let f = testfont!(t);
    let mut problems = vec![];
    if f.has_table(b"COLR") {
        if f.font().colr()?.version() == 0 && f.has_table(b"SVG ") {
            problems.push(Status::fail("drop-svg", "Font has a COLR v0 table, which is already widely supported, so the SVG table isn't needed."));
        } else if f.font().colr()?.version() == 1 && !f.has_table(b"SVG ") && !f.is_variable_font()
        {
            problems.push(Status::fail("add-svg", 
                &format!(
            "Font has COLRv1 but no SVG table; for CORLv1, we require that an SVG table is present to support environments where the former is not supported yet.\n{NANOEMOJI_ADVICE}")));
        }
    }

    if f.has_table(b"SVG ") {
        if f.is_variable_font() {
            problems.push(Status::fail("variable-svg",
                "This is a variable font and SVG does not support OpenType Variations.\nPlease remove the SVG table from this font.",));
        }
        if !f.has_table(b"COLR") {
            problems.push(Status::fail(
                "add-colr",
                &format!(
                    "Font only has an SVG table. Please add a COLR table as well.\n{NANOEMOJI_ADVICE}",
                ),
            ));
        }
    }
    return_result(problems)
}

#[cfg(test)]
mod tests {
    use super::color_fonts;
    use fontspector_checkapi::{
        codetesting::{
            add_table, assert_pass, assert_results_contain, remove_table, run_check, test_able,
        },
        StatusCode,
    };

    #[test]
    fn test_color_fonts_colrv1_no_svg_static() {
        let testable = test_able("color_fonts/noto-glyf_colr_1.ttf");
        let results = run_check(color_fonts, testable);
        assert_results_contain(&results, StatusCode::Fail, Some("add-svg".to_string()));
    }

    #[test]
    fn test_color_fonts_colrv1_variable_no_svg_pass() {
        let mut testable = test_able("color_fonts/noto-glyf_colr_1.ttf");
        add_table(&mut testable, b"fvar");
        let results = run_check(color_fonts, testable);
        assert_pass(&results);
    }

    #[test]
    fn test_color_fonts_colrv1_variable_with_svg_fail() {
        let mut testable = test_able("color_fonts/noto-glyf_colr_1.ttf");
        add_table(&mut testable, b"fvar");
        add_table(&mut testable, b"SVG ");
        let results = run_check(color_fonts, testable);
        assert_results_contain(&results, StatusCode::Fail, Some("variable-svg".to_string()));
    }

    #[test]
    fn test_color_fonts_colrv1_static_with_svg_pass() {
        let mut testable = test_able("color_fonts/noto-glyf_colr_1.ttf");
        add_table(&mut testable, b"SVG ");
        let results = run_check(color_fonts, testable);
        assert_pass(&results);
    }

    #[test]
    fn test_color_fonts_colrv0_with_svg_fail() {
        let mut testable = test_able("color_fonts/AmiriQuranColored.ttf");
        add_table(&mut testable, b"SVG ");
        let results = run_check(color_fonts, testable);
        assert_results_contain(&results, StatusCode::Fail, Some("drop-svg".to_string()));
    }

    #[test]
    fn test_color_fonts_no_color_tables_pass() {
        let testable = test_able("cabin/Cabin-Regular.ttf");
        let results = run_check(color_fonts, testable);
        assert_pass(&results);
    }

    #[test]
    fn test_color_fonts_svg_only_fail() {
        let mut testable = test_able("cabin/Cabin-Regular.ttf");
        add_table(&mut testable, b"SVG ");
        let results = run_check(color_fonts, testable);
        assert_results_contain(&results, StatusCode::Fail, Some("add-colr".to_string()));
    }

    #[test]
    fn test_color_fonts_remove_colr_and_svg() {
        let mut testable = test_able("color_fonts/noto-glyf_colr_1.ttf");
        remove_table(&mut testable, b"COLR");
        add_table(&mut testable, b"SVG ");
        let results = run_check(color_fonts, testable.clone());
        assert_results_contain(&results, StatusCode::Fail, Some("add-colr".to_string()));

        remove_table(&mut testable, b"SVG ");
        let results = run_check(color_fonts, testable);
        assert_pass(&results);
    }
}
