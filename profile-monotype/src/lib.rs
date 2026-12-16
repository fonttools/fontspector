#![deny(clippy::unwrap_used, clippy::expect_used)]
mod checks;
use serde_json::json;
use std::collections::HashMap;

use fontspector_checkapi::{FontspectorError, Override, ProfileBuilder, Registry, StatusCode};
use profile_fontwerk::checks as fw_checks;
use profile_googlefonts::checks as gf_checks;
use profile_microsoft::checks as ms_checks;

pub struct Monotype;
impl fontspector_checkapi::ProfileProvider for Monotype {
    fn register(&self, cr: &mut Registry) -> Result<(), FontspectorError> {
        let builder = ProfileBuilder::new()
            .add_section("Selected Outline Checks")
            .add_and_register_check(gf_checks::outline::direction)
            .add_and_register_check(gf_checks::outline::jaggy_segments)
            .add_and_register_check(gf_checks::outline::colinear_vectors)
            .add_and_register_check(gf_checks::outline::short_segments)
            .add_and_register_check(gf_checks::outline::semi_vertical)
            .add_and_register_check(gf_checks::outline::alignment_miss)
            .add_and_register_check(gf_checks::outline::overlapping_path_segments)
            .add_section("Selected Family Checks")
            .add_and_register_check(gf_checks::googlefonts::family::tnum_horizontal_metrics)
            .add_and_register_check(gf_checks::googlefonts::family::equal_codepoint_coverage)
            .add_section("Selected Other Checks")
            .add_and_register_check(ms_checks::microsoft::office_ribz_req)
            .add_and_register_check(ms_checks::microsoft::STAT_table_eliding_bit)
            .add_and_register_check(ms_checks::microsoft::fvar_STAT_axis_ranges)
            .add_and_register_check(ms_checks::microsoft::vertical_metrics)
            .add_and_register_check(gf_checks::googlefonts::gasp)
            .add_and_register_check(gf_checks::googlefonts::name::line_breaks)
            .include_profile("opentype")
            .with_configuration_defaults(
                "opentype/family/unique_names",
                HashMap::from([
                    ("unique_name_ids".to_string(), json!([3, 4, 6, 25])),
                    (
                        "unique_name_id_pairs".to_string(),
                        json!([[1, 2], [16, 17], [21, 22]]),
                    ),
                ]),
            )
            .add_section("Monotype Checks")
            .add_and_register_check(checks::monotype::filename)
            .add_and_register_check(checks::monotype::table_alignment)
            .add_and_register_check(checks::monotype::legacy_kern_table)
            .add_and_register_check(checks::monotype::fstype)
            .with_configuration_defaults(
                "monotype/OS2/fstype",
                HashMap::from([
                    ("fstype_value".to_string(), json!(4))
                ]),
            )
            .add_and_register_check(checks::monotype::style_in_family_name)
            .add_and_register_check(checks::monotype::mac_windows_match)
            .add_and_register_check(checks::monotype::recordings_and_subtables)
            .add_and_register_check(checks::monotype::bmp_has_cmap_format4_subtable)
            .add_and_register_check(checks::monotype::required_codepoints)
            .add_and_register_check(checks::monotype::fvar_axis_names)
            .add_and_register_check(checks::monotype::axis_value_names)
            .add_and_register_check(checks::monotype::wrong_table_tags)
            .add_and_register_check(checks::monotype::unnecessary_tables)
            .add_and_register_check(checks::monotype::DSIG)
            .add_and_register_check(checks::monotype::gasp)
            .add_and_register_check(checks::monotype::fsselection_subfamily)
            .with_configuration_defaults(
                "monotype/unnecessary_tables",
                HashMap::from([
                    (
                        "unnecessary_tables".to_string(),
                        json!([
                            "TSI", "FFTM", "PfEd", "TeX ", "LINO", "POEM", "SPRK", "ADFH", "MT",
                            "ASC", "SOPG", "BUSG", "ESAB", "ONIL", "VIST", "FEDG", "SLST", "BDF ",
                            "bdat", "bloc", "edt", "ABA"
                        ]),
                    ),
                    (
                        "unnecessary_cff_tables".to_string(),
                        json!(["gasp", "cvt ", "kern"]),
                    ),
                    (
                        "unnecessary_ttf_tables".to_string(),
                        json!(["VORG"]),
                    ),
                    (
                        "unnecessary_varfont_tables".to_string(),
                        json!(["kern"]),
                    ),
                ]),
            )
            // TODO: implement more Monotype-specific checks
            .add_and_register_check(checks::monotype::widthclass)
            .add_and_register_check(checks::monotype::weightclass)
            .add_and_register_check(checks::monotype::vertical_metrics_sane)
            .add_and_register_check(checks::monotype::elided_fallback_name)
            .add_and_register_check(checks::monotype::feature_dependencies)
            .add_and_register_check(checks::monotype::stylistic_set_names)
            .add_and_register_check(checks::monotype::advance_widths)
            .with_configuration_defaults(
                "monotype/hmtx/advance_widths",
                HashMap::from([("tolerance".to_string(), json!(3))]),
            )
            .add_and_register_check(checks::monotype::space_widths)
            .add_and_register_check(checks::monotype::composite_advance_widths)
            .with_configuration_defaults(
                "monotype/hmtx/composite_advance_widths",
                HashMap::from([("tolerance".to_string(), json!(3))]),
            )
            .add_and_register_check(checks::monotype::underline_metrics)
            .include_profile("universal")
            .exclude_check("soft_hyphen")
            .exclude_check("dsig")
            .exclude_check("os2_metrics_match_hhea")
            .with_overrides(
                "no_mac_entries",
                vec![Override::new(
                    "mac-names",
                    StatusCode::Warn,
                    "For Monotype, Mac name records are discouraged but not rejected; their values are validated by monotype/name/mac_windows_match.",
                )],
            )
            .with_configuration_defaults(
                "universal/required_name_ids",
                HashMap::from([
                    ("required_name_ids".to_string(), json!([0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 16, 17, 25])),
                ]),
            )
            .with_configuration_defaults(
                "opentype/vendor_id",
                HashMap::from([
                    ("vendor_id".to_string(), json!("MONO"))
                ]),
            )
            .with_configuration_defaults(
                "valid_glyphnames",
                HashMap::from([
                    ("ALLOWED_SPECIAL_CHARS".to_string(), json!([".", "_", "-"]))
                ]),
            )
            .add_section("Selected Name Table Checks") 
            .add_and_register_check(fw_checks::fontwerk::name_entries)
            .add_and_register_check(fw_checks::fontwerk::name_consistency)
            .with_configuration_defaults(
                "fontwerk/name_entries",
                HashMap::from([
                    ("COPYRIGHT_NOTICE".to_string(), json!(r"regex:Copyright \(c\) (\d{4}(-\d{4})?, )*\d{4}(-\d{4})? Monotype Imaging Inc\. All rights reserved\.")),
                    ("MANUFACTURER".to_string(), json!("Monotype")),
                    ("VENDOR_URL".to_string(), json!("https://monotype.com")),
                    ("LICENSE_DESCRIPTION".to_string(), json!("This font software is the property of Monotype Imaging Inc., or one of its affiliated entities (collectively, Monotype) and its use by you is covered under the terms of a license agreement. You have obtained this font software either directly from Monotype or together with software distributed by one of the licensees of Monotype. This software is a valuable asset of Monotype. Unless you have entered into a specific license agreement granting you additional rights, your use of this software is limited by the terms of the actual license agreement you have entered into with Monotype. You may not copy or distribute this software. If you have any questions concerning your rights you should review the license agreement you received with the software. You can learn more about Monotype by clicking here: www.monotype.com.")),
                    ("LICENSE_URL".to_string(), json!("https://monotype.com")),
                    ]),
            );
        builder.build("monotype", cr)
    }
}
