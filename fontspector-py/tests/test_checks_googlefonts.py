import pytest
from conftest import check_id
from fontbakery.codetesting import (
    TEST_FILE,
    MockFont,
    assert_PASS,
    assert_results_contain,
)
from fontbakery.status import DEBUG, ERROR, FAIL, INFO, PASS, SKIP, WARN
from fontbakery.testable import Font
from fontTools.ttLib import TTFont

check_statuses = (ERROR, FAIL, SKIP, PASS, WARN, INFO, DEBUG)

OVERRIDE_SUFFIX = ""


cabin_fonts = [
    TEST_FILE("cabin/Cabin-BoldItalic.ttf"),
    TEST_FILE("cabin/Cabin-Bold.ttf"),
    TEST_FILE("cabin/Cabin-Italic.ttf"),
    TEST_FILE("cabin/Cabin-MediumItalic.ttf"),
    TEST_FILE("cabin/Cabin-Medium.ttf"),
    TEST_FILE("cabin/Cabin-Regular.ttf"),
    TEST_FILE("cabin/Cabin-SemiBoldItalic.ttf"),
    TEST_FILE("cabin/Cabin-SemiBold.ttf"),
]


@pytest.fixture
def cabin_ttFonts():
    return [TTFont(path) for path in cabin_fonts]


@pytest.fixture
def vf_ttFont():
    path = TEST_FILE("varfont/Oswald-VF.ttf")
    return TTFont(path)


@check_id("googlefonts/description/broken_links")
def test_check_description_broken_links(check, tmp_path):
    """Does DESCRIPTION file contain broken links ?"""

    font = TEST_FILE("cabin/DESCRIPTION.en_us.html")
    assert_PASS(check(font), "with description file that has no links...")

    p = tmp_path / "DESCRIPTION.en_us.html"

    good_desc = open(font).read()
    good_desc += (
        "<a href='http://example.com'>Good Link</a>"
        "<a href='http://fonts.google.com'>Another Good One</a>"
    )
    p.write_text(good_desc, encoding="utf-8")

    assert_PASS(
        check(str(p)),
        "with description file that has good links...",
    )

    bad_desc = (
        good_desc + "<a href='mailto:juca@members.fsf.org'>An example mailto link</a>"
    )
    p.write_text(bad_desc, encoding="utf-8")

    assert_results_contain(
        check(str(p)),
        FAIL,
        "email",
        'with a description file containing "mailto" links...',
    )

    bad_desc = (
        good_desc
        + "<a href='http://thisisanexampleofabrokenurl.com/'>This is a Bad Link</a>"
    )
    p.write_text(bad_desc, encoding="utf-8")

    assert_results_contain(
        check(str(p)),
        FAIL,
        "broken-links",
        "with a description file containing a known-bad URL...",
    )

    # Sadly we can't currently mock a timeout

    # bad_desc = (
    #     good_desc
    #     + "<a href='http://timeout.example.invalid/'>This is a link that times out</a>"
    # )
    # p.write_text(bad_desc, encoding="utf-8")

    # assert_results_contain(
    #     check(str(p)),
    #     WARN,
    #     "timeout",
    #     "with a description file containing a URL that times out...",
    # )


@pytest.mark.skip("Check not ported yet.")
@check_id("googlefonts/metadata/designer_values")
def test_check_metadata_designer_values(check):
    """Multiple values in font designer field in
    METADATA.pb must be separated by commas."""

    font = TEST_FILE("merriweather/Merriweather-Regular.ttf")
    assert_PASS(check(font), "with a good METADATA.pb file...")

    md = Font(font).family_metadata
    md.designer = "Pentagram, MCKL"
    assert_PASS(
        check(MockFont(file=font, family_metadata=md)),
        "with a good multiple-designers string...",
    )

    md.designer = "Pentagram / MCKL"  # This actually happened on an
    # early version of the Red Hat Text family
    assert_results_contain(
        check(MockFont(file=font, family_metadata=md)),
        FAIL,
        "slash",
        "with a bad multiple-designers string (names separated by a slash char)...",
    )


# note: The copyright checks do not actually verify that the project name is correct.
#       They only focus on the string format.


# FIXME!
# GFonts hosted Cabin files seem to have changed in ways
# that break some of the assumptions in the code-test below.
# More info at https://github.com/fonttools/fontbakery/issues/2581
@pytest.mark.xfail(strict=True)
@pytest.mark.skip("Check not ported yet.")
@check_id("googlefonts/production_encoded_glyphs")
def test_check_production_encoded_glyphs(check, cabin_ttFonts):
    """Check glyphs are not missing when compared to version on fonts.google.com"""

    for font in cabin_fonts:
        # Cabin font hosted on fonts.google.com contains
        # all the glyphs for the font in data/test/cabin
        assert_PASS(check(font), f"with '{font}'")

        ttFont = TTFont(font)
        # Take A glyph out of font
        ttFont["cmap"].getcmap(3, 1).cmap.pop(ord("A"))
        ttFont["glyf"].glyphs.pop("A")
        assert_results_contain(check(ttFont), FAIL, "lost-glyphs")


    # This can't happen in a font binary, since they're unsigned values.

    # # winascent is negative -> FAIL
    # reset_metrics()
    # ttFont["OS/2"].usWinAscent = -900
    # assert_results_contain(
    #     check(MockFont(file=font, listed_on_gfonts_api=False, ttFont=ttFont)),
    #     FAIL,
    #     "win-ascent",
    #     "OS/2.usWinAscent is negative",
    # )

    # # windescent is negative -> FAIL
    # reset_metrics()
    # ttFont["OS/2"].usWinDescent = -300
    # assert_results_contain(
    #     check(MockFont(file=font, listed_on_gfonts_api=False, ttFont=ttFont)),
    #     FAIL,
    #     "win-descent",
    #     "OS/2.usWinDescent is negative",
    # )


@check_id("googlefonts/vertical_metrics_regressions")
def test_check_vertical_metrics_regressions(check):
    # Cabin test family should match by default
    assert_PASS(check([TEST_FILE("cabin/Cabin-Regular.ttf")]), "with a good family...")

    # FAIL with changed vertical metric values
    local_regular = TTFont(TEST_FILE("cabin/Cabin-Regular.ttf"))
    local_regular["OS/2"].sTypoAscender = 0
    assert_results_contain(
        check([local_regular]),
        FAIL,
        "bad-typo-ascender",
        "with a family which has an incorrect typoAscender...",
    )

    local_regular["OS/2"].sTypoDescender = 0
    assert_results_contain(
        check([local_regular]),
        FAIL,
        "bad-typo-descender",
        "with a family which has an incorrect typoDescender...",
    )

    local_regular["hhea"].ascent = 0
    assert_results_contain(
        check([local_regular]),
        FAIL,
        "bad-hhea-ascender",
        "with a family which has an incorrect hhea ascender...",
    )

    local_regular["hhea"].descent = 0
    assert_results_contain(
        check([local_regular]),
        FAIL,
        "bad-hhea-descender",
        "with a family which has an incorrect hhea descender...",
    )


@check_id("googlefonts/cjk_vertical_metrics_regressions")
def test_check_cjk_vertical_metrics_regressions(check):
    # TODO: try to remove deepcopy usage
    from copy import deepcopy

    ttFont = TTFont(TEST_FILE("cjk/YujiBoku-Regular.ttf"))
    assert_PASS(
        check(TEST_FILE("cjk/YujiBoku-Regular.ttf")),
        "for Yuji Boku",
    )

    # Change a single metric
    ttFont2 = deepcopy(ttFont)
    ttFont2["hhea"].ascent = 0
    assert_results_contain(
        check(ttFont2),
        FAIL,
        "cjk-metric-regression",
        "hhea ascent is 0 when it should be 880",
    )

    # Change upm of font being checked
    ttFont3 = deepcopy(ttFont)
    ttFont3["head"].unitsPerEm = 2000
    assert_results_contain(
        check(ttFont3),
        FAIL,
        "cjk-metric-regression",
        "upm is 2000 and vert metrics values are not updated",
    )

    # Change upm of checked font and update vert metrics
    ttFont4 = deepcopy(ttFont)
    ttFont4["head"].unitsPerEm = 2000
    for tbl, attrib in [
        ("OS/2", "sTypoAscender"),
        ("OS/2", "sTypoDescender"),
        ("OS/2", "sTypoLineGap"),
        ("OS/2", "usWinAscent"),
        ("OS/2", "usWinDescent"),
        ("hhea", "ascent"),
        ("hhea", "descent"),
        ("hhea", "lineGap"),
    ]:
        current_val = getattr(ttFont4[tbl], attrib)
        setattr(ttFont4[tbl], attrib, current_val * 2)
    assert_PASS(
        check(ttFont4),
        "for Yuji Boku with doubled upm and doubled vert metrics",
    )


@pytest.mark.skip("This check is ported, but we can't mock the requests.")
@check_id("googlefonts/metadata/designer_profiles")
def test_check_metadata_designer_profiles(check, requests_mock):
    """METADATA.pb: Designer is listed with the correct name on
    the Google Fonts catalog of designers?"""

    requests_mock.get(
        "https://raw.githubusercontent.com/google/fonts/master/"
        "catalog/designers/delvewithrington/info.pb",
        status_code=404,
    )
    sorkintype_info = """
        designer: "Sorkin Type"
        link: ""
        avatar {
          file_name: "sorkin_type.png"
        }
        """
    requests_mock.get(
        "https://raw.githubusercontent.com/google/fonts/master/"
        "catalog/designers/sorkintype/info.pb",
        text=sorkintype_info,
    )
    requests_mock.get(
        "https://raw.githubusercontent.com/google/fonts/master/"
        "catalog/designers/sorkintype/sorkin_type.png",
        content=b"\x89PNG\x0d\x0a\x1a\x0a",
    )

    # Delve Withrington is still not listed on the designers catalog.
    font = TEST_FILE("overpassmono/OverpassMono-Regular.ttf")
    assert_results_contain(check(font), WARN, "profile-not-found")

    # Cousine lists designers: "Multiple Designers"
    font = TEST_FILE("cousine/Cousine-Regular.ttf")
    assert_results_contain(check(font), FAIL, "multiple-designers")

    # This reference Merriweather font family lists "Sorkin Type" in its METADATA.pb
    # file. And this foundry has a good profile on the catalog.
    font = TEST_FILE("merriweather/Merriweather-Regular.ttf")
    assert_PASS(check(font))

    # TODO: FAIL, "mismatch"
    # TODO: FAIL, "link-field"
    # TODO: FAIL, "missing-avatar"
    # TODO: FAIL, "bad-avatar-filename"


@pytest.mark.skip("Check not ported yet.")
@check_id("googlefonts/description/family_update")
def test_check_description_family_update(check, requests_mock):
    """On a family update, the DESCRIPTION.en_us.html
    file should ideally also be updated."""

    font = TEST_FILE("abeezee/ABeeZee-Regular.ttf")
    ABEEZEE_DESC = (
        "https://github.com/google/fonts/raw/main/ofl/abeezee/DESCRIPTION.en_us.html"
    )

    desc = "<html>My fake description.</html>"
    requests_mock.get(ABEEZEE_DESC, text=desc)

    assert_results_contain(
        check(MockFont(file=font, description=desc)), WARN, "description-not-updated"
    )

    assert_PASS(check(MockFont(file=font, description=desc + "\nSomething else...")))


@pytest.mark.skip("Check not ported yet.")
@check_id("googlefonts/repo/sample_image")
def test_check_repo_sample_image(check):
    """Check README.md has a sample image."""

    # That's what we'd like to see:
    # README.md including a sample image and highlighting it in the
    # upper portion of the document (no more than 10 lines from the top).
    readme = TEST_FILE("issue_2898/good/README.md")
    assert_PASS(check(readme))

    # This one is still good, but places the sample image too late in the page:
    readme = TEST_FILE("issue_2898/not-ideal-placement/README.md")
    assert_results_contain(check(readme), WARN, "not-ideal-placement")

    # Here's a README.md in a project completely lacking such sample image.
    # This will likely become a FAIL in the future:
    readme = TEST_FILE("issue_2898/no-sample/README.md")
    assert_results_contain(check(readme), WARN, "no-sample")  # FIXME: Make this a FAIL!

    # This is really broken, as it references an image that is not available:
    readme = TEST_FILE("issue_2898/image-missing/README.md")
    assert_results_contain(check(readme), FAIL, "image-missing")

    # An here a README.md that does not include any sample image,
    # while an image file can be found within the project's directory tree.
    # This image could potentially be a font sample, so we let the user know
    # that it might be the case:
    readme = TEST_FILE("issue_2898/image-not-displayed/README.md")
    assert_results_contain(check(readme), WARN, "image-not-displayed")


    # TODO: expand the check to also validate rendering of
    #       text provided explicitely on the sample_text field of METADATA.pb


@pytest.mark.skip("Check not ported yet.")
@check_id("googlefonts/metadata/unsupported_subsets")
def test_check_metadata_unsupported_subsets(check):
    """Check for METADATA subsets with zero support."""

    font = TEST_FILE("librecaslontext/LibreCaslonText[wght].ttf")
    assert_PASS(check(font))

    md = Font(font).family_metadata
    md.subsets.extend(["foo"])
    assert_results_contain(
        check(MockFont(file=font, family_metadata=md)), FAIL, "unknown-subset"
    )

    del md.subsets[:]
    md.subsets.extend(["cyrillic"])
    assert_results_contain(
        check(MockFont(file=font, family_metadata=md)), FAIL, "unsupported-subset"
    )


@pytest.mark.parametrize(
    """fp,mod,result,code""",
    [
        (TEST_FILE("cabinvf/Cabin[wdth,wght].ttf"), [], PASS, None),
        # Drop weight has so this should fail since gf version has it
        (
            TEST_FILE("cabinvf/Cabin[wdth,wght].ttf"),
            ["wght", None, None],
            FAIL,
            "missing-axes",
        ),
        # Change ranges of weight axis to 500-600, this should fail since gf version has 400-700
        (
            TEST_FILE("cabinvf/Cabin[wdth,wght].ttf"),
            ["wght", 500, None],
            FAIL,
            "axis-min-out-of-range",
        ),
        (
            TEST_FILE("cabinvf/Cabin[wdth,wght].ttf"),
            ["wght", None, 600],
            FAIL,
            "axis-max-out-of-range",
        ),
    ],
)
@check_id("googlefonts/axes_match")
def test_check_axes_match(check, fp, mod, result, code):
    """Check if the axes match between the font and the Google Fonts version."""

    ttFont = TTFont(fp)
    mdpb = TEST_FILE("cabinvf/METADATA.pb")
    if mod:
        name, min_val, max_val = mod
        if not min_val and not max_val:
            ttFont["fvar"].axes = [a for a in ttFont["fvar"].axes if a.axisTag != name]
        else:
            axis = next(a for a in ttFont["fvar"].axes if a.axisTag == name)
            axis.minValue = min_val or axis.minValue
            axis.maxValue = max_val or axis.maxValue

    if result == PASS:
        assert_PASS(check([ttFont, mdpb]), "with a good font")
    elif result == FAIL:
        assert_results_contain(
            check([ttFont, mdpb]),
            FAIL,
            code,
            "with a bad font",
        )
