#![allow(non_snake_case)]

pub mod OS2;
pub mod STAT;
pub mod cmap;
pub mod name;

mod filename;
mod layout_feature_dependencies;
mod layout_stylistic_set_names;
mod legacy_kern_table;
mod table_alignment;
mod unnecessary_tables;
mod vertical_metrics_sane;
mod wrong_table_tags;

pub use cmap::{bmp_has_cmap_format4_subtable, recordings_and_subtables};
pub use filename::filename;
pub use layout_feature_dependencies::layout_feature_dependencies;
pub use layout_stylistic_set_names::layout_stylistic_set_names;
pub use legacy_kern_table::legacy_kern_table;
pub use name::style_in_family_name;
pub use table_alignment::table_alignment;
pub use unnecessary_tables::unnecessary_tables;
pub use vertical_metrics_sane::vertical_metrics_sane;
pub use wrong_table_tags::wrong_table_tags;
pub use OS2::{fsselection_subfamily, fstype, weightclass, widthclass};
pub use STAT::{axis_value_names, elided_fallback_name, fvar_axis_names};
