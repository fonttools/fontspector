//
// advance_widths.rs
//
// Copyright © 2026 Monotype Imaging, Inc. All rights reserved
//
//! Advance width rules (IDs 106, 107, 121).
//! Parity: FontSniffer `check_advance_width`, `check_advance_width_hmtx_cff`.

use std::collections::HashMap;

use fontspector_checkapi::{constants::OutlineType, prelude::*, skip, testfont, FileTypeConvert};
use skrifa::{
    instance::{LocationRef, Size},
    outline::{pen::NullPen, DrawSettings},
    raw::TableProvider,
    GlyphId, MetadataProvider,
};
use unicode_properties::{GeneralCategory, UnicodeGeneralCategory};

use super::{close_enough, tolerance_from_config};

fn hmtx_advance_i32(font: &fontspector_checkapi::TestFont<'_>, gid: GlyphId) -> Option<i32> {
    font.font().hmtx().ok()?.advance(gid).map(|w| i32::from(w))
}

/// CFF charstring width (font units), matching fonttoolkit `cffAdvance`.
fn cff_charstring_advance(font: &fontspector_checkapi::TestFont<'_>, gid: GlyphId) -> Option<i32> {
    let outlines = font.font().outline_glyphs();
    let outline = outlines.get(gid)?;
    let drawn = outline
        .draw(
            DrawSettings::unhinted(Size::unscaled(), LocationRef::default()),
            &mut NullPen,
        )
        .ok()?;
    drawn.advance_width.map(|w| w.round() as i32)
}

#[check(
    id = "monotype/hmtx/advance_widths",
    rationale = "
        Negative advances break layout. Combining/enclosing marks (Unicode Mn/Me)
        should have zero advance width. For CFF outlines, hmtx must agree with the
        charstring width (configurable `tolerance`, default 3 font units).
    ",
    proposal = "https://github.com/Monotype/fontspector/issues/85",
    title = "Are advance widths non-negative, zero for marks and consistent with CFF?"
)]
fn advance_widths(t: &Testable, context: &Context) -> CheckFnResult {
    let cff_hmtx_tolerance = match tolerance_from_config(context, "monotype/hmtx/advance_widths") {
        Ok(t) => t,
        Err(status) => return return_result(vec![status]),
    };
    let font = testfont!(t);
    skip!(font.font().hmtx().is_err(), "no-hmtx", "No hmtx table");
    let hmtx = font.font().hmtx().expect("hmtx present after skip");
    let charmap = font.font().charmap();
    let reverse: HashMap<GlyphId, u32> = charmap.mappings().map(|(cp, gid)| (gid, cp)).collect();

    let mut problems = vec![];
    for (gid_index, metric) in hmtx.h_metrics().iter().enumerate() {
        let gid = GlyphId::new(gid_index as u32);
        let advance = i32::from(metric.advance());
        if advance < 0 {
            let name = font.glyph_name_for_id_synthesise(gid);
            problems.push(Status::fail(
                "negative-advance-width",
                &format!("Glyph '{name}' has negative advance width {advance}."),
            ));
        } else if advance > 0 {
            if let Some(cp) = reverse.get(&gid).and_then(|u| char::from_u32(*u)) {
                let cat = cp.general_category();
                if cat == GeneralCategory::NonspacingMark || cat == GeneralCategory::EnclosingMark {
                    let name = font.glyph_name_for_id_synthesise(gid);
                    problems.push(Status::fail(
                        "mark-has-advance-width",
                        &format!(
                            "Combining mark glyph '{name}' (U+{:04X}) has advance width {advance}; expected 0.",
                            u32::from(cp)
                        ),
                    ));
                }
            }
        }
    }

    if font.outline_type() == OutlineType::CFF && font.has_table(b"CFF ") {
        for gid_index in 0..font.glyph_count {
            let gid = GlyphId::new(gid_index as u32);
            let Some(hmtx_w) = hmtx_advance_i32(&font, gid) else {
                continue;
            };
            let Some(cff_w) = cff_charstring_advance(&font, gid) else {
                continue;
            };
            if !close_enough(hmtx_w, cff_w, cff_hmtx_tolerance) {
                let name = font.glyph_name_for_id_synthesise(gid);
                problems.push(Status::fail(
                    "hmtx-cff-advance-mismatch",
                    &format!(
                        "Glyph '{name}': hmtx advance {hmtx_w} does not match CFF charstring width {cff_w} (tolerance {cff_hmtx_tolerance})."
                    ),
                ));
            }
        }
    }

    return_result(problems)
}
