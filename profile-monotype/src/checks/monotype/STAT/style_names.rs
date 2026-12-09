//
// style_names.rs
//
// Copyright © 2026 Monotype Imaging, Inc. All rights reserved
//
//! Monotype house weight/width name lists (aligned with OS/2 weightclass / widthclass).

use std::collections::HashSet;

fn preferred_weight_names(weight_class: u16) -> Option<&'static [&'static str]> {
    match weight_class {
        50 => Some(&["Hairline", "Hair", "Hl"]),
        100 => Some(&["Thin", "Th"]),
        200 => Some(&["ExtraLight", "XLight", "XtraLt", "XLt"]),
        300 => Some(&["Light", "Lt"]),
        350 => Some(&["SemiLight", "SmLt"]),
        400 => Some(&["Regular", "Reg"]),
        500 => Some(&["Medium", "Md", "Med"]),
        600 => Some(&["SemiBold", "SmBd"]),
        700 => Some(&["Bold", "Bd"]),
        800 => Some(&["ExtraBold", "XBold", "XtraBold", "XBd"]),
        900 => Some(&["Black", "Blk", "Bl"]),
        950 => Some(&["ExtraBlack", "XBlack", "XtraBlack", "XBlk", "XBl"]),
        _ => None,
    }
}

fn other_weight_names(weight_class: u16) -> Option<&'static [&'static str]> {
    match weight_class {
        100 => Some(&["UltraLight", "Ultra-Light", "UltraLt", "ULt"]),
        350 | 400 => Some(&["Book"]),
        900 => Some(&["Heavy", "Hv"]),
        950 => Some(&["UltraBlack", "Ultra-Black", "UltraBlk", "UBlk"]),
        _ => None,
    }
}

fn preferred_width_names(width_class: u16) -> Option<&'static [&'static str]> {
    match width_class {
        1 => Some(&["ExtraCompressed", "ExtraComp", "XComp", "XCm"]),
        2 => Some(&["Compressed", "Comp", "Cm"]),
        3 => Some(&["Condensed", "Cond", "Cn"]),
        4 => Some(&["SemiCondensed", "SemiCond", "SmCond", "SmCn"]),
        5 => Some(&["Normal"]),
        6 => Some(&["SemiExtended", "SemiExt", "SmExt"]),
        7 => Some(&["Extended", "Ext"]),
        8 => Some(&["Wide", "Wd"]),
        9 => Some(&["ExtraWide", "XWide", "XtraWd", "XWd"]),
        _ => None,
    }
}

fn other_width_names(width_class: u16) -> Option<&'static [&'static str]> {
    match width_class {
        1 => Some(&[
            "ExtraCompressed",
            "XXCond",
            "Ultra-Condensed",
            "Ultra-Cond",
            "XCm",
            "XComp",
            "ExtraComp",
        ]),
        2 => Some(&[
            "Compressed",
            "XCond",
            "Extra-Condensed",
            "Extra-Cond",
            "Cm",
            "Comp",
        ]),
        3 => Some(&["Condensed", "Cond", "Cn"]),
        4 => Some(&[
            "SemiCondensed",
            "SemiCond",
            "Semi-Cond",
            "Semi-Condensed",
            "SmCond",
            "SmCn",
            "Narrow",
            "Nar",
        ]),
        5 => Some(&["Normal"]),
        6 => Some(&[
            "SemiExtended",
            "SemiWide",
            "Semi-Wide",
            "Semi-Expanded",
            "SemiExt",
            "SmExt",
        ]),
        7 => Some(&["Extended", "Wide", "Expanded", "Ext"]),
        8 => Some(&[
            "Wide",
            "XWide",
            "Extra-Wide",
            "Extra-Expanded",
            "Wd",
            "ExtraExpanded",
            "Extra-expanded",
            "XExpanded",
            "ExtraExp",
            "XExp",
            "ExtraExtended",
            "XExtended",
            "ExtraExt",
            "XExt",
        ]),
        9 => Some(&[
            "ExtraWide",
            "XtraWd",
            "XWd",
            "XXWide",
            "Ultra-Wide",
            "Ultra-Expanded",
            "UltraExpanded",
            "Ultra-expanded",
            "UExpanded",
            "UltraExp",
            "UExp",
        ]),
        _ => None,
    }
}

pub fn monotype_weight_names() -> HashSet<String> {
    let classes = [50, 100, 200, 300, 350, 400, 500, 600, 700, 800, 900, 950];
    let mut names = HashSet::new();
    for class in classes {
        if let Some(preferred) = preferred_weight_names(class) {
            names.extend(preferred.iter().map(|s| s.to_string()));
        }
        if let Some(other) = other_weight_names(class) {
            names.extend(other.iter().map(|s| s.to_string()));
        }
    }
    names
}

pub fn monotype_width_names() -> HashSet<String> {
    let mut names = HashSet::new();
    for class in 1..=9u16 {
        if let Some(preferred) = preferred_width_names(class) {
            names.extend(preferred.iter().map(|s| s.to_string()));
        }
        if let Some(other) = other_width_names(class) {
            names.extend(other.iter().map(|s| s.to_string()));
        }
    }
    names
}

/// Maps a STAT weight style name to the expected OS/2 usWeightClass value.
pub fn weight_class_for_style_name(name: &str) -> Option<u16> {
    for class in [50, 100, 200, 300, 350, 400, 500, 600, 700, 800, 900, 950] {
        if preferred_weight_names(class).is_some_and(|names| names.contains(&name))
            || other_weight_names(class).is_some_and(|names| names.contains(&name))
        {
            return Some(class);
        }
    }
    None
}
