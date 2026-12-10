//
// space_widths.rs
//
// Copyright © 2026 Monotype Imaging, Inc. All rights reserved
//
//! Unicode space character widths (IDs 111–120).
//! Parity: space-width block in FontSniffer (hmtx checks with `closeEnough` / CE deltas).

use fontspector_checkapi::{prelude::*, skip, testfont, FileTypeConvert};
use skrifa::{raw::TableProvider, MetadataProvider};

use super::close_enough;

const UPM_TOLERANCE: i32 = 5;
const THIN_SPACE_TARGET_RATIO: f32 = 0.6;
const THIN_SPACE_DELTA: i32 = 10;
const HAIR_SPACE_TARGET_RATIO: f32 = 0.3;
const HAIR_SPACE_DELTA: i32 = 5;
const PUNCT_SPACE_DELTA: i32 = 5;

fn advance_for_cp(font: &fontspector_checkapi::TestFont<'_>, cp: u32) -> Option<i32> {
    let gid = font.font().charmap().map(cp)?;
    font.font().hmtx().ok()?.advance(gid).map(i32::from)
}

#[check(
    id = "monotype/hmtx/space_widths",
    rationale = "
        Monotype expects standard Unicode spaces (thin, hair, em, en, etc.) to
        match conventional proportions relative to space and UPM.
    ",
    proposal = "https://github.com/Monotype/fontspector/issues/86",
    title = "Do the Unicode space characters have the expected widths?"
)]
fn space_widths(t: &Testable, _context: &Context) -> CheckFnResult {
    let font = testfont!(t);
    skip!(font.font().hmtx().is_err(), "no-hmtx", "No hmtx table");
    let upem = i32::from(font.font().head().map(|h| h.units_per_em()).unwrap_or(0));
    skip!(upem <= 0, "no-head", "Cannot read unitsPerEm");
    skip!(
        advance_for_cp(&font, 0x0020).is_none(),
        "no-space",
        "No U+0020 space glyph in cmap"
    );
    let space_w = advance_for_cp(&font, 0x0020).unwrap_or(0);

    let mut problems = vec![];

    if let Some(nbsp) = advance_for_cp(&font, 0x00A0) {
        if nbsp != space_w {
            problems.push(Status::fail(
                "nbsp-width-mismatch",
                &format!(
                    "U+00A0 NO-BREAK SPACE advance {nbsp} does not match U+0020 space ({space_w})."
                ),
            ));
        }
    }

    if let Some(thin) = advance_for_cp(&font, 0x2009) {
        if thin >= space_w {
            problems.push(Status::fail(
                "thin-space-not-narrower",
                &format!(
                    "U+2009 thin space advance {thin} is not narrower than U+0020 space ({space_w})."
                ),
            ));
        } else {
            let target = (space_w as f32 * THIN_SPACE_TARGET_RATIO).round() as i32;
            if !close_enough(thin, target, THIN_SPACE_DELTA) {
                let pct = (thin as f32 / space_w as f32 * 100.0).round() as i32;
                problems.push(Status::warn(
                    "thin-space-width-off",
                    &format!(
                        "U+2009 THIN SPACE width is {thin} ({pct}% of space); expected about 60%."
                    ),
                ));
            }
        }
    }

    if let Some(hair) = advance_for_cp(&font, 0x200A) {
        if hair >= space_w {
            problems.push(Status::fail(
                "hair-space-not-narrower",
                &format!(
                    "U+200A hair space advance {hair} is not narrower than U+0020 space ({space_w})."
                ),
            ));
        } else {
            let target = (space_w as f32 * HAIR_SPACE_TARGET_RATIO).round() as i32;
            if !close_enough(hair, target, HAIR_SPACE_DELTA) {
                let pct = (hair as f32 / space_w as f32 * 100.0).round() as i32;
                problems.push(Status::warn(
                    "hair-space-width-off",
                    &format!(
                        "U+200A HAIR SPACE width is {hair} ({pct}% of space); expected about 30%."
                    ),
                ));
            }
        }
    }

    let em_fractions: &[(u32, &str, i32, &str)] = &[
        (
            0x2004,
            "three-per-em-width-off",
            upem / 3,
            "THREE-PER-EM SPACE",
        ),
        (
            0x2005,
            "four-per-em-width-off",
            upem / 4,
            "FOUR-PER-EM SPACE",
        ),
        (0x2006, "six-per-em-width-off", upem / 6, "SIX-PER-EM SPACE"),
        (0x2002, "en-space-width-off", upem / 2, "EN SPACE"),
        (0x2003, "em-space-width-off", upem, "EM SPACE"),
    ];
    for &(cp, code, expected, label) in em_fractions {
        if let Some(w) = advance_for_cp(&font, cp) {
            if !close_enough(w, expected, UPM_TOLERANCE) {
                problems.push(Status::fail(
                    code,
                    &format!("U+{cp:04X} {label} advance {w} does not match expected {expected} (±{UPM_TOLERANCE})."),
                ));
            }
        }
    }

    if let (Some(punct), Some(period)) =
        (advance_for_cp(&font, 0x2008), advance_for_cp(&font, 0x002E))
    {
        if !close_enough(punct, period, PUNCT_SPACE_DELTA) {
            problems.push(Status::fail(
                "punctuation-space-width-off",
                &format!(
                    "U+2008 PUNCTUATION SPACE advance {punct} does not match period U+002E advance {period} (±{PUNCT_SPACE_DELTA})."
                ),
            ));
        }
    }

    return_result(problems)
}
