#![allow(non_snake_case)]

pub mod OS2;
pub mod STAT;
pub mod cmap;
pub mod fvar;
pub mod name;

mod unnecessary_tables;
mod width_class_fvar;
mod vertical_metrics_sane;
mod wrong_table_tags;

pub use cmap::{bmp_has_cmap_format4_subtable, recordings_and_subtables};
pub use name::style_in_family_name;
pub use unnecessary_tables::unnecessary_tables;
pub use vertical_metrics_sane::vertical_metrics_sane;
pub use wrong_table_tags::wrong_table_tags;
pub use OS2::{fsselection_subfamily, fstype, weightclass, widthclass};
pub use STAT::{axis_value_names, elided_fallback_name, fvar_axis_names};
pub use fvar::{axis_ranges, instances};
pub use width_class_fvar::width_class_fvar;
