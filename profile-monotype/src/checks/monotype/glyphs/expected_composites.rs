use fontspector_checkapi::{prelude::*, skip, testfont, FileTypeConvert};
use skrifa::{raw::tables::glyf::Glyph, MetadataProvider};

use super::glyph_problem;

#[rustfmt::skip]
const EXPECTED_COMPOSITES: &[u32] = &[
    // Latin
    0x00C1, 0x0102, 0x00C2, 0x00C4, 0x00C0, 0x0100, 0x00C5, 0x01FA, 0x00C3, 0x01FC, 0x0106, 0x010C,
    0x0108, 0x010A, 0x010E, 0x0110, 0x00C9, 0x0114, 0x011A, 0x00CA, 0x00CB, 0x0116, 0x00C8, 0x0112,
    0x011E, 0x011C, 0x0122, 0x0120, 0x0124, 0x0132, 0x00CD, 0x012C, 0x00CE, 0x00CF, 0x0130, 0x00CC,
    0x012A, 0x0128, 0x0134, 0x0136, 0x0139, 0x013D, 0x013B, 0x013F, 0x0143, 0x0147, 0x0145, 0x00D1,
    0x00D3, 0x014E, 0x00D4, 0x00D6, 0x00D2, 0x0150, 0x014C, 0x01FE, 0x00D5, 0x0154, 0x0158, 0x0156,
    0x0160, 0x015C, 0x0218, 0x0164, 0x021A, 0x00DA, 0x016C, 0x00DB, 0x00DC, 0x00D9, 0x0170, 0x016A,
    0x016E, 0x0168, 0x1E82, 0x0174, 0x1E84, 0x1E80, 0x00DD, 0x0176, 0x0178, 0x1EF2, 0x0179, 0x017D,
    0x017B, 0x00E1, 0x0103, 0x00E2, 0x00E4, 0x00E0, 0x0101, 0x00E5, 0x01FB, 0x00E3, 0x01FD, 0x0107,
    0x010D, 0x0109, 0x010B, 0x010F, 0x00E9, 0x0115, 0x011B, 0x00EA, 0x00EB, 0x0117, 0x00E8, 0x0113,
    0x011F, 0x011D, 0x0123, 0x0121, 0x0125, 0x00ED, 0x012D, 0x00EE, 0x00EF, 0x00EC, 0x0133, 0x012B,
    0x0129, 0x0135, 0x0137, 0x013A, 0x013E, 0x013C, 0x0140, 0x0144, 0x0149, 0x0148, 0x0146, 0x00F1,
    0x00F3, 0x014F, 0x00F4, 0x00F6, 0x00F2, 0x0151, 0x014D, 0x01FF, 0x00F5, 0x0155, 0x0159, 0x0157,
    0x015B, 0x0161, 0x015D, 0x0219, 0x0165, 0x021B, 0x00FA, 0x016D, 0x00FB, 0x00FC, 0x00F9, 0x0171,
    0x016B, 0x016F, 0x0169, 0x1E83, 0x0175, 0x1E85, 0x1E81, 0x00FD, 0x0177, 0x00FF, 0x1EF3, 0x017A,
    0x017E, 0x017C, 0xFB00, 0xFB03, 0xFB04, 0xFB01, 0xFB02,
    // Cyrillic
    0x040E, 0x04E2, 0x04EE, 0x0450, 0x0439, 0x045D, 0x04E3, 0x04EF,
    // Greek
    0x0386, 0x0388, 0x0389, 0x038A, 0x038C, 0x038E, 0x038F, 0x03AA, 0x03AB, 0x03AC, 0x03AF, 0x03CA,
    0x0390, 0x03CD, 0x03CB, 0x03B0, 0x03CC, 0x03CE, 0x03AD, 0x03AE,
    // Fractions
    0x00BD, 0x00BC, 0x00BE, 0x215B, 0x215C, 0x215D, 0x215E,
    // Other
    0x00AD, 0x2011,
    // Vietnamese
    0x1EAE, 0x1EB6, 0x1EB0, 0x1EB2, 0x1EB4, 0x1EA4, 0x1EAC, 0x1EA6, 0x1EA8, 0x1EAA, 0x1EA0, 0x1EA2,
    0x1EBE, 0x1EC6, 0x1EC0, 0x1EC2, 0x1EC4, 0x1EB8, 0x1EBA, 0x1EBC, 0x1ECA, 0x1EC8, 0x1ED0, 0x1ED8,
    0x1ED2, 0x1ED4, 0x1ED6, 0x1ECC, 0x1ECE, 0x1EDA, 0x1EE2, 0x1EDC, 0x1EDE, 0x1EE0, 0x1EE4, 0x1EE6,
    0x1EE8, 0x1EF0, 0x1EEA, 0x1EEC, 0x1EEE, 0x1EF4, 0x1EF6, 0x1EF8, 0x1EAF, 0x1EB7, 0x1EB1, 0x1EB3,
    0x1EB5, 0x1EA5, 0x1EAD, 0x1EA7, 0x1EA9, 0x1EAB, 0x1EA1, 0x1EA3, 0x1EBF, 0x1EC7, 0x1EC1, 0x1EC3,
    0x1EC5, 0x1EB9, 0x1EBB, 0x1EBD, 0x1ECB, 0x1EC9, 0x1ED1, 0x1ED9, 0x1ED3, 0x1ED5, 0x1ED7, 0x1ECD,
    0x1ECF, 0x1EDB, 0x1EE3, 0x1EDD, 0x1EDF, 0x1EE1, 0x1EE5, 0x1EE7, 0x1EE9, 0x1EF1, 0x1EEB, 0x1EED,
    0x1EEF, 0x1EF5, 0x1EF7, 0x1EF9,
];

#[check(
    id = "monotype/glyphs/expected_composites",
    rationale = "
        Accented Latin, Cyrillic, Greek and Vietnamese letters, precomposed
        fractions, the f-ligatures and hyphen variants are conventionally built
        from components in TrueType fonts. Building them from contours instead
        increases file size and makes the base letters and marks drift apart
        when outlines are edited. Glyphs reported here should be reviewed and
        approved if the contour construction is intentional.
    ",
    proposal = "https://github.com/Monotype/fontspector/issues/97",
    title = "Are conventionally composite glyphs built as composites?"
)]
fn expected_composites(t: &Testable, context: &Context) -> CheckFnResult {
    let f = testfont!(t);
    skip!(
        !f.has_table(b"glyf"),
        "not-ttf",
        "Composite glyphs are only checked in TrueType fonts."
    );
    let charmap = f.font().charmap();
    let mut contour_glyphs = vec![];
    for &codepoint in EXPECTED_COMPOSITES {
        let Some(gid) = charmap.map(codepoint) else {
            continue;
        };
        if let Some(Glyph::Simple(_)) = f.get_glyf_glyph(gid)? {
            contour_glyphs.push((gid, codepoint));
        }
    }
    if contour_glyphs.is_empty() {
        return Ok(Status::just_one_pass());
    }
    let mut status = Status::warn(
        "glyph-not-composite",
        &format!(
            "The following glyphs are conventionally composites but are built from contours:\n\n{}",
            bullet_list(
                context,
                contour_glyphs.iter().map(|(gid, codepoint)| format!(
                    "{} (U+{codepoint:04X})",
                    f.glyph_name_for_id_synthesise(*gid)
                ))
            )
        ),
    );
    for (gid, _codepoint) in contour_glyphs {
        status.add_metadata(glyph_problem(
            &f,
            gid,
            None,
            None,
            None,
            "Glyph is conventionally a composite but is built from contours",
        ));
    }
    return_result(vec![status])
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::expected_composites;
    use crate::checks::monotype::glyphs::testing::{
        build_ttf, glyph, square, standard_first_four, Shape,
    };
    use fontspector_checkapi::{
        codetesting::{assert_pass, assert_results_contain, assert_skip, run_check, test_able},
        StatusCode,
    };

    fn font_with_aacute(shape: Shape) -> fontspector_checkapi::Testable {
        let mut glyphs = standard_first_four();
        glyphs.push(glyph(
            "a",
            Shape::Path(square(0.0, 0.0, 400.0)),
            500,
            Some('a'),
        ));
        glyphs.push(glyph(
            "acutecomb",
            Shape::Path(square(100.0, 500.0, 100.0)),
            0,
            None,
        ));
        glyphs.push(glyph("aacute", shape, 500, Some('\u{E1}')));
        build_ttf(&glyphs)
    }

    #[test]
    fn test_composite_passes() {
        let results = run_check(
            expected_composites,
            font_with_aacute(Shape::Composite(vec![4, 5])),
        );
        assert_pass(&results);
    }

    #[test]
    fn test_contour_glyph_warns() {
        let results = run_check(
            expected_composites,
            font_with_aacute(Shape::Path(square(0.0, 0.0, 600.0))),
        );
        assert_results_contain(
            &results,
            StatusCode::Warn,
            Some("glyph-not-composite".into()),
        );
    }

    #[test]
    fn test_skip_cff() {
        let results = run_check(
            expected_composites,
            test_able("source-sans-pro/OTF/SourceSansPro-Regular.otf"),
        );
        assert_skip(&results);
    }
}
