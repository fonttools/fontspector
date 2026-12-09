#![allow(non_snake_case)]

pub mod OS2;
pub mod STAT;
pub mod cmap;
pub mod name;

mod unnecessary_tables;
mod vertical_metrics_sane;
mod wrong_table_tags;

pub use cmap::{bmp_has_cmap_format4_subtable, recordings_and_subtables};
pub use name::style_in_family_name;
pub use unnecessary_tables::unnecessary_tables;
pub use vertical_metrics_sane::vertical_metrics_sane;
pub use wrong_table_tags::wrong_table_tags;
pub use OS2::{fsselection_subfamily, fstype, weightclass, widthclass};
pub use STAT::{
    axis_names_registered, axis_order, axis_value_formats, axis_value_names, axis_value_ranges,
    elided_fallback_name, flags, fvar_axis_names, version,
};
