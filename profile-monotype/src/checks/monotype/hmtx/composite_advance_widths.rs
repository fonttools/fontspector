//
// composite_advance_widths.rs
//
// Copyright © 2026 Monotype Imaging, Inc. All rights reserved
//
//! Composite / accented glyph advance widths (IDs 122–123).
//! Parity: FontSniffer `check_baseGlyphWidth` (tolerance |Δ| < 3; exception glyph list).

use std::collections::{HashMap, HashSet};

use fontspector_checkapi::{constants::OutlineType, prelude::*, skip, testfont, FileTypeConvert};
use skrifa::raw::{tables::glyf::Glyph, TableProvider};
use skrifa::GlyphId;

use super::{close_enough, tolerance_from_config};

/// Glyphs Sniffer logs as Info instead of Warning when widths differ (`exceptionList`).
static EXCEPTION_GLYPHS: &[&str] = &[
    "IJ",
    "ij",
    "f_i",
    "fi",
    "f_l",
    "fl",
    "napostrophe",
    "quotedblleft",
    "quotedblright",
    "guillemotleft",
    "guillemotright",
    "quotedbl",
    "percent",
    "perthousand",
    "onehalf",
    "onequarter",
    "threequarters",
    "oneeighth",
    "threeeighths",
    "fiveeighths",
    "seveneighths",
    "three.tf",
    "five.tf",
    "eight.tf",
    "uni2189",
    "uni2153",
    "uni2154",
    "uni2155",
    "uni2156",
    "uni2157",
    "uni2158",
    "uni2159",
    "uni215A",
    "uni2150",
    "uni2151",
    "uni2152",
    "uni215B",
    "uni215C",
    "uni215D",
    "uni215E",
    "Igrave",
    "ldot",
    "Iacute",
    "iacute",
    "Icircumflex",
    "Itilde",
    "Idieresis",
    "Imacron",
    "Iogonek",
    "lslash",
    "Hbar",
    "Lslash",
    "hbar",
    "Dcroat",
    "dcroat",
    "dcaron",
    "oslash",
    "Oslash",
    "lcaron",
    "oslashacute",
    "ibreve",
    "icircumflex",
    "idieresis",
    "igrave",
    "imacron",
    "itilde",
    "gravecomb",
    "tildecomb",
    "acute",
    "breve",
    "caron",
    "cedilla",
    "circumflex",
    "dieresis",
    "dotaccent",
    "grave",
    "hungarumlaut",
    "macron",
    "ogonek",
    "ring",
    "tilde",
    "scedilla",
    "uni02C9",
    "ellipsis",
];

/// Accent substrings stripped in order (FontSniffer `accentNames` iteration order).
static ACCENT_STRIP_ORDER: &[&str] = &[
    "acute",
    "acutecomb",
    "bar",
    "breve",
    "caron",
    "cedilla",
    "comb",
    "circumflex",
    "croat",
    "dieresis",
    "dot",
    "dotaccent",
    "grave",
    "gravecomb",
    "hook",
    "hookabove",
    "hookabovecomb",
    "hungarumlaut",
    "macron",
    "ogonek",
    "ring",
    "ringacute",
    "slash",
    "slashacute",
    "tilde",
    "tildecomb",
    "uni0302",
    "uni0313",
    "umlaut",
    "croat",
    "caron",
    "gravecomb",
    "ildecomb",
];

fn hmtx_advance(font: &fontspector_checkapi::TestFont<'_>, gid: GlyphId) -> Option<i32> {
    font.font().hmtx().ok()?.advance(gid).map(i32::from)
}

fn warn_width_mismatch(
    problems: &mut Vec<Status>,
    code: &str,
    glyph: &str,
    advance: i32,
    base_glyph: &str,
    base_advance: i32,
) {
    problems.push(Status::warn(
        code,
        &format!(
            "Glyph '{glyph}' has advance {advance} but its base glyph '{base_glyph}' has {base_advance}."
        ),
    ));
}

/// Mirrors Sniffer accent-name stripping (`re.sub` each fragment unless name is the fragment).
fn derive_accent_base_name(name: &str, known: &HashSet<&str>) -> Option<String> {
    let mut base_name = name.to_string();
    for sub_name in ACCENT_STRIP_ORDER {
        if base_name == *sub_name {
            break;
        }
        base_name = base_name.replace(sub_name, "");
    }
    if base_name == name {
        return None;
    }
    if base_name.ends_with('.') {
        base_name.pop();
    }
    known.contains(base_name.as_str()).then_some(base_name)
}

#[check(
    id = "monotype/hmtx/composite_advance_widths",
    rationale = "
        Composite TrueType glyphs should keep the same horizontal advance as their
        base component; accented glyph names should match the advance of the base
        letter glyph (Monotype / FontSniffer rules; configurable `tolerance`, default 3).
    ",
    proposal = "https://github.com/Monotype/fontspector/issues/87",
    title = "Do composite and accented glyphs have the advance width of their base glyph?"
)]
fn composite_advance_widths(t: &Testable, context: &Context) -> CheckFnResult {
    let width_tolerance =
        match tolerance_from_config(context, "monotype/hmtx/composite_advance_widths") {
            Ok(t) => t,
            Err(status) => return return_result(vec![status]),
        };
    let font = testfont!(t);
    skip!(font.font().hmtx().is_err(), "no-hmtx", "No hmtx table");

    let mut problems = vec![];

    if font.outline_type() == OutlineType::TrueType {
        let loca = font.font().loca(None)?;
        let glyf = font.font().glyf()?;
        for gid in font.all_glyphs() {
            let Some(glyph) = loca.get_glyf(gid, &glyf)? else {
                continue;
            };
            let Glyph::Composite(composite) = glyph else {
                continue;
            };
            let Some(first) = composite.components().next() else {
                continue;
            };
            let base_gid = first.glyph;
            let (Some(adv), Some(base_adv)) =
                (hmtx_advance(&font, gid), hmtx_advance(&font, base_gid))
            else {
                continue;
            };
            if close_enough(adv, base_adv, width_tolerance) {
                continue;
            }
            let name = font.glyph_name_for_id_synthesise(gid);
            if EXCEPTION_GLYPHS.iter().any(|ex| *ex == name) {
                continue;
            }
            let base_name = font.glyph_name_for_id_synthesise(base_gid);
            warn_width_mismatch(
                &mut problems,
                "composite-advance-differs-from-base",
                &name,
                adv,
                &base_name,
                base_adv,
            );
        }
    }

    let mut name_to_gid: HashMap<String, GlyphId> = HashMap::new();
    for gid in font.all_glyphs() {
        let name = font.glyph_name_for_id_synthesise(gid);
        name_to_gid.insert(name, gid);
    }
    let name_set: HashSet<&str> = name_to_gid.keys().map(String::as_str).collect();

    for (glyph_name, gid) in &name_to_gid {
        if EXCEPTION_GLYPHS.iter().any(|ex| *ex == glyph_name.as_str()) {
            continue;
        }
        let Some(base_name) = derive_accent_base_name(glyph_name, &name_set) else {
            continue;
        };
        let Some(base_gid) = name_to_gid.get(&base_name) else {
            continue;
        };
        let (Some(adv), Some(base_adv)) =
            (hmtx_advance(&font, *gid), hmtx_advance(&font, *base_gid))
        else {
            continue;
        };
        if close_enough(adv, base_adv, width_tolerance) {
            continue;
        }
        warn_width_mismatch(
            &mut problems,
            "accented-advance-differs-from-base",
            glyph_name,
            adv,
            &base_name,
            base_adv,
        );
    }

    return_result(problems)
}
