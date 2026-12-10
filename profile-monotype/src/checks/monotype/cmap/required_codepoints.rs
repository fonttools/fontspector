use fontspector_checkapi::{prelude::*, testfont, FileTypeConvert, Metadata};
use serde_json::json;
use skrifa::MetadataProvider;

struct RequiredCodepoint {
    codepoint: u32,
    code: &'static str,
    message: &'static str,
    warn: bool,
}

const REQUIRED_CODEPOINTS: &[RequiredCodepoint] = &[
    RequiredCodepoint {
        codepoint: 0x0000,
        code: "missing-null",
        message: "Font does not map U+0000 (NULL).",
        warn: false,
    },
    RequiredCodepoint {
        codepoint: 0x000D,
        code: "missing-cr",
        message: "Font does not map U+000D (CR).",
        warn: false,
    },
    RequiredCodepoint {
        codepoint: 0xFEFF,
        code: "missing-zwnbsp",
        message: "Font does not map U+FEFF (ZERO WIDTH NO-BREAK SPACE).",
        warn: false,
    },
    RequiredCodepoint {
        codepoint: 0x00AD,
        code: "missing-soft-hyphen",
        message: "Font does not map U+00AD (soft hyphen).",
        warn: true,
    },
];

#[check(
    id = "monotype/cmap/required_codepoints",
    title = "Does the cmap map required control and format characters?",
    rationale = "
        Monotype clearance requires the cmap to include NULL (U+0000), CR (U+000D),
        ZERO WIDTH NO-BREAK SPACE (U+FEFF), and soft hyphen (U+00AD). Each codepoint
        maps to its own status code so severities can be overridden per requirement.

        The universal profile's `soft_hyphen` check is excluded from the Monotype profile
        because it warns when U+00AD is present, which conflicts with requiring it.
    ",
    proposal = "https://github.com/Monotype/fontspector/issues/50"
)]
fn required_codepoints(t: &Testable, _context: &Context) -> CheckFnResult {
    let f = testfont!(t);
    let charmap = f.font().charmap();
    let mut problems = vec![];

    for req in REQUIRED_CODEPOINTS {
        if charmap.map(req.codepoint).is_some() {
            continue;
        }
        let mut status = if req.warn {
            Status::warn(req.code, req.message)
        } else {
            Status::fail(req.code, req.message)
        };
        status.add_metadata(Metadata::GlyphProblem {
            glyph_name: format!("uni{:04X}", req.codepoint),
            glyph_id: 0,
            userspace_location: None,
            position: None,
            actual: Some(json!(null)),
            expected: Some(json!(format!("U+{:04X}", req.codepoint))),
            message: req.message.to_string(),
        });
        problems.push(status);
    }

    return_result(problems)
}

#[allow(clippy::unwrap_used, clippy::expect_used)]
#[cfg(test)]
mod tests {
    use fontspector_checkapi::{
        codetesting::{assert_pass, assert_results_contain, deencode_glyph, run_check, test_able},
        StatusCode,
    };
    use fontspector_checkapi::{FileTypeConvert, TTF};
    use skrifa::MetadataProvider;
    use write_fonts::tables::cmap::Cmap;

    fn base_font() -> fontspector_checkapi::Testable {
        test_able("mada/Mada-Regular.ttf")
    }

    fn ensure_codepoints_mapped(font: &mut fontspector_checkapi::Testable, codepoints: &[u32]) {
        let f = TTF.from_testable(font).expect("TrueType font");
        let charmap = f.font().charmap();
        let fallback = charmap
            .map(0x0020u32)
            .or_else(|| charmap.mappings().next().map(|(_, gid)| gid))
            .expect("font has cmap mappings");
        let mut mappings: Vec<_> = charmap.mappings().collect();
        for &cp in codepoints {
            if charmap.map(cp).is_none() {
                mappings.push((cp, fallback));
            }
        }
        mappings.sort_by_key(|(cp, _)| *cp);
        let new_cmap = Cmap::from_mappings(
            mappings
                .into_iter()
                .map(|(cp, gid)| (char::from_u32(cp).expect("BMP codepoint"), gid)),
        )
        .expect("cmap mappings");
        font.set(f.rebuild_with_new_table(&new_cmap).expect("rebuild font"));
    }

    #[test]
    fn test_required_codepoints_all_present() {
        let testable = font_with_all_required();
        let results = run_check(super::required_codepoints, testable);
        assert_pass(&results);
    }

    fn font_with_all_required() -> fontspector_checkapi::Testable {
        let mut testable = base_font();
        ensure_codepoints_mapped(&mut testable, &[0x0000, 0x000D, 0xFEFF, 0x00AD]);
        testable
    }

    #[test]
    fn test_missing_null() {
        let mut testable = font_with_all_required();
        deencode_glyph(&mut testable, 0x0000).unwrap();
        let results = run_check(super::required_codepoints, testable);
        assert_results_contain(&results, StatusCode::Fail, Some("missing-null".to_string()));
    }

    #[test]
    fn test_missing_cr() {
        let mut testable = font_with_all_required();
        deencode_glyph(&mut testable, 0x000D).unwrap();
        let results = run_check(super::required_codepoints, testable);
        assert_results_contain(&results, StatusCode::Fail, Some("missing-cr".to_string()));
    }

    #[test]
    fn test_missing_zwnbsp() {
        let mut testable = font_with_all_required();
        deencode_glyph(&mut testable, 0xFEFF).unwrap();
        let results = run_check(super::required_codepoints, testable);
        assert_results_contain(
            &results,
            StatusCode::Fail,
            Some("missing-zwnbsp".to_string()),
        );
    }

    #[test]
    fn test_missing_soft_hyphen_warns() {
        let mut testable = font_with_all_required();
        deencode_glyph(&mut testable, 0x00AD).unwrap();
        let results = run_check(super::required_codepoints, testable);
        assert_results_contain(
            &results,
            StatusCode::Warn,
            Some("missing-soft-hyphen".to_string()),
        );
    }
}
