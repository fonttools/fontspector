import pytest
from conftest import check_id
from fontbakery.codetesting import (
    TEST_FILE,
    assert_PASS,
    assert_results_contain,
    assert_SKIP,
)
from fontbakery.status import FAIL, SKIP
from fontTools.ttLib import TTFont


@pytest.mark.skip(reason="Check not yet implemented")
@check_id("caps_vertically_centered")
def test_check_caps_vertically_centered(check):
    """Check if uppercase glyphs are vertically centered."""

    ttFont = TTFont(TEST_FILE("shantell/ShantellSans[BNCE,INFM,SPAC,wght].ttf"))
    assert_PASS(check(ttFont))

    ttFont = TTFont(TEST_FILE("cjk/SourceHanSans-Regular.otf"))
    assert_SKIP(check(ttFont))

    # FIXME: review this test-case
    # ttFont = TTFont(TEST_FILE("cairo/CairoPlay-Italic.leftslanted.ttf"))
    # assert_results_contain(check(ttFont), WARN, "vertical-metrics-not-centered")


@pytest.mark.skip(reason="Check not yet implemented")
@check_id("gsub/smallcaps_before_ligatures")
def test_check_gsub_smallcaps_before_ligatures(check):
    """Ensure 'smcp' lookups are defined before 'liga' lookups in the 'GSUB' table."""
    from fontTools.ttLib.tables.otTables import Feature, FeatureRecord

    ttFont = TTFont(TEST_FILE("mada/Mada-Regular.ttf"))

    smcp_feature = Feature()
    smcp_feature.LookupListIndex = [0]
    liga_feature = Feature()
    liga_feature.LookupListIndex = [1]

    smcp_record = FeatureRecord()
    smcp_record.FeatureTag = "smcp"
    smcp_record.Feature = smcp_feature

    liga_record = FeatureRecord()
    liga_record.FeatureTag = "liga"
    liga_record.Feature = liga_feature

    # Test both 'smcp' and 'liga' lookups are present
    ttFont["GSUB"].table.FeatureList.FeatureRecord = [smcp_record, liga_record]
    assert_PASS(check(ttFont))

    # Test 'liga' lookup before 'smcp' lookup
    smcp_feature.LookupListIndex = [1]
    liga_feature.LookupListIndex = [0]
    assert_results_contain(check(ttFont), FAIL, "feature-ordering")


@pytest.mark.skip("Check not ported yet.")
@check_id("varfont/bold_wght_coord")
def test_check_varfont_bold_wght_coord(check):
    """The variable font 'wght' (Weight) axis coordinate
    must be 700 on the 'Bold' instance."""

    # Our reference varfont CabinVFBeta.ttf
    # has a good Bold:wght coordinate
    ttFont = TTFont("data/test/cabinvfbeta/CabinVFBeta.ttf")
    assert_PASS(check(ttFont), "with a good Bold:wght coordinate...")

    # We then change the value to ensure the problem is properly detected by the check:
    ttFont["fvar"].instances[3].coordinates["wght"] = 600
    assert_results_contain(
        check(ttFont), FAIL, "wght-not-700", "with a bad Bold:wght coordinage (600)..."
    )

    # Check we skip when we don't have a 700 weight.
    ttFont = TTFont("data/test/cabinvfbeta/CabinVFBeta.ttf")
    del ttFont["fvar"].instances[3]
    ttFont["fvar"].axes[0].maxValue = 600
    assert_results_contain(check(ttFont), SKIP, "no-bold-weight")


@pytest.mark.skip("Check not ported yet.")
@check_id("varfont/duplicate_instance_names")
def test_check_varfont_duplicate_instance_names(check, vf_ttFont):
    assert_PASS(
        check(vf_ttFont), "with a variable font which has unique instance names."
    )

    from copy import copy

    vf_ttFont2 = copy(vf_ttFont)
    duplicate_instance_name = (
        vf_ttFont2["name"]
        .getName(
            vf_ttFont2["fvar"].instances[0].subfamilyNameID,
            PlatformID.WINDOWS,
            WindowsEncodingID.UNICODE_BMP,
            WindowsLanguageID.ENGLISH_USA,
        )
        .toUnicode()
    )
    vf_ttFont2["name"].setName(
        string=duplicate_instance_name,
        nameID=vf_ttFont2["fvar"].instances[1].subfamilyNameID,
        platformID=PlatformID.WINDOWS,
        platEncID=WindowsEncodingID.UNICODE_BMP,
        langID=WindowsLanguageID.ENGLISH_USA,
    )
    assert_results_contain(check(vf_ttFont2), FAIL, "duplicate-instance-names")

    # Change the nameID of the 3rd named instance to 456,
    # and don't create a name record with that nameID.
    name_id = 456
    vf_ttFont2["fvar"].instances[2].subfamilyNameID = name_id
    msg = assert_results_contain(check(vf_ttFont2), FAIL, "name-record-not-found")
    assert f" and nameID {name_id} was not found." in msg
