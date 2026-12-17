#![allow(non_snake_case)]

pub mod GSUB;
pub mod OS2;
pub mod STAT;
pub mod cmap;
pub mod name;

mod DSIG;
mod filename;
mod gasp;
mod legacy_kern_table;
mod table_alignment;
mod unnecessary_tables;
mod vertical_metrics_sane;
mod wrong_table_tags;

pub use cmap::{
    bmp_has_cmap_format4_subtable, character_set, recordings_and_subtables, required_codepoints,
};
pub use filename::filename;
pub use gasp::gasp;
pub use legacy_kern_table::legacy_kern_table;
pub use name::{mac_windows_match, style_in_family_name};
pub use table_alignment::table_alignment;
pub use unnecessary_tables::unnecessary_tables;
pub use vertical_metrics_sane::vertical_metrics_sane;
pub use wrong_table_tags::wrong_table_tags;
pub use DSIG::DSIG;
pub use GSUB::{feature_dependencies, stylistic_set_names};
pub use OS2::{fsselection_subfamily, fstype, weightclass, widthclass};
pub use STAT::{
    axis_names_registered, axis_order, axis_value_formats, axis_value_names, axis_value_ranges,
    elided_fallback_name, flags, fvar_axis_names, version,
};
