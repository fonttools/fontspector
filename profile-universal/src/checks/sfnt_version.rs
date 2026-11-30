use std::ascii::escape_default;

use fontspector_checkapi::{prelude::*, testfont, FileTypeConvert};
use skrifa::raw::types::{CFF_SFNT_VERSION, TT_SFNT_VERSION};

fn escape_bytes<B: AsRef<[u8]>>(buf: B) -> String {
    String::from_utf8(
        buf.as_ref()
            .iter()
            .copied()
            .flat_map(escape_default)
            .collect(),
    )
    .unwrap_or("<invalid utf8>".to_string())
}

#[check(
    id = "sfnt_version",
    rationale = "
        OpenType fonts that contain TrueType outlines should use the value of 0x00010000
        for the sfntVersion. OpenType fonts containing CFF data (version 1 or 2) should
        use 0x4F54544F ('OTTO', when re-interpreted as a Tag) for sfntVersion.

        Fonts with the wrong sfntVersion value are rejected by FreeType.

        https://docs.microsoft.com/en-us/typography/opentype/spec/otff#table-directory
    ",
    proposal = "https://github.com/fonttools/fontbakery/issues/3388",
    title = "Font has the proper sfntVersion value?"
)]
fn sfnt_version(t: &Testable, _context: &Context) -> CheckFnResult {
    let f = testfont!(t);
    let font_sfnt_version = f.font().table_directory.sfnt_version();
    if f.has_table(b"glyf") && font_sfnt_version != TT_SFNT_VERSION {
        return Ok(Status::just_one_fail(
            "wrong-sfnt-version-ttf",
            &format!(
                "Font with TrueType outlines has incorrect sfntVersion value: '{:}'",
                escape_bytes(font_sfnt_version.to_be_bytes())
            ),
        ));
    }
    if (f.has_table(b"CFF ") || f.has_table(b"CFF2")) && font_sfnt_version != CFF_SFNT_VERSION {
        return Ok(Status::just_one_fail(
            "wrong-sfnt-version-cff",
            &format!(
                "Font with CFF data has incorrect sfntVersion value: '{:}'",
                escape_bytes(font_sfnt_version.to_be_bytes())
            ),
        ));
    }
    Ok(Status::just_one_pass())
}

#[cfg(test)]
mod tests {
    use super::sfnt_version;
    use fontspector_checkapi::{
        codetesting::{
            assert_messages_contain, assert_pass, assert_results_contain, run_check, test_able,
        },
        StatusCode,
    };

    #[test]
    fn test_sfnt_version_ttf_pass() {
        let testable = test_able("cabin/Cabin-Regular.ttf");
        let results = run_check(sfnt_version, testable);
        assert_pass(&results);
    }

    #[test]
    fn test_sfnt_version_cff_pass() {
        let testable = test_able("source-sans-pro/OTF/SourceSansPro-Regular.otf");
        let results = run_check(sfnt_version, testable);
        assert_pass(&results);
    }

    #[test]
    fn test_sfnt_version_truetype_cff_and_cff2() {
        // Regenerate each wrong-sfnt fixture from its corresponding original:
        // from fontTools.ttLib import TTFont
        // for source, dest, version in [
        //     ("resources/test/cabinvf/Cabin[wdth,wght].ttf",
        //      "resources/test/cabinvf/Cabin-wrong-sfnt.ttf", "OTTO"),
        //     ("resources/test/source-sans-pro/OTF/SourceSansPro-Bold.otf",
        //      "resources/test/source-sans-pro/OTF/SourceSansPro-Bold-wrong-sfnt.otf", "\x00\x01\x00\x00"),
        //     ("resources/test/source-sans-pro/VAR/SourceSansVariable-Roman.otf",
        //      "resources/test/source-sans-pro/VAR/SourceSansVariable-Roman-wrong-sfnt.otf", "\x00\x01\x00\x00"),
        // ]:
        //     font = TTFont(source)
        //     font.recalcTimestamp = False
        //     font.sfntVersion = version
        //     font.save(dest)
        for (good, bad, code, message) in [
            (
                "cabinvf/Cabin[wdth,wght].ttf",
                "cabinvf/Cabin-wrong-sfnt.ttf",
                "wrong-sfnt-version-ttf",
                "Font with TrueType outlines has incorrect sfntVersion value: 'OTTO'",
            ),
            (
                "source-sans-pro/OTF/SourceSansPro-Bold.otf",
                "source-sans-pro/OTF/SourceSansPro-Bold-wrong-sfnt.otf",
                "wrong-sfnt-version-cff",
                "Font with CFF data has incorrect sfntVersion value: '\\x00\\x01\\x00\\x00'",
            ),
            (
                "source-sans-pro/VAR/SourceSansVariable-Roman.otf",
                "source-sans-pro/VAR/SourceSansVariable-Roman-wrong-sfnt.otf",
                "wrong-sfnt-version-cff",
                "Font with CFF data has incorrect sfntVersion value: '\\x00\\x01\\x00\\x00'",
            ),
        ] {
            assert_pass(&run_check(sfnt_version, test_able(good)));
            let results = run_check(sfnt_version, test_able(bad));
            assert_results_contain(&results, StatusCode::Fail, Some(code.into()));
            assert_messages_contain(&results, message);
        }
    }
}
