#![allow(non_snake_case)]

pub mod CFF;
pub mod GSUB;
pub mod OS2;
pub mod STAT;
pub mod cmap;
pub mod glyphs;
pub mod name;

mod DSIG;
mod filename;
mod gasp;
mod legacy_kern_table;
mod table_alignment;
mod unnecessary_tables;
mod vertical_metrics_sane;
mod wrong_table_tags;

pub use cmap::{bmp_has_cmap_format4_subtable, recordings_and_subtables, required_codepoints};
pub use filename::filename;
pub use gasp::gasp;
pub use glyphs::{contour_integrity, empty_glyphs, expected_composites, first_glyphs};
pub use legacy_kern_table::legacy_kern_table;
pub use name::{mac_windows_match, style_in_family_name};
pub use table_alignment::table_alignment;
pub use unnecessary_tables::unnecessary_tables;
pub use vertical_metrics_sane::vertical_metrics_sane;
pub use wrong_table_tags::wrong_table_tags;
pub use CFF::{blue_zones, DEFAULT_BLUE_ZONE_TOLERANCE};
pub use DSIG::DSIG;
pub use GSUB::{feature_dependencies, stylistic_set_names};
pub use OS2::{fsselection_subfamily, fstype, weightclass, widthclass};
pub use STAT::{axis_value_names, elided_fallback_name, fvar_axis_names};
