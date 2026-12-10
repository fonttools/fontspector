use std::collections::{BTreeSet, HashMap};

use fontspector_checkapi::{prelude::*, skip, testfont, FileTypeConvert, DEFAULT_LOCATION};
use serde_json::json;
use skrifa::{
    outline::OutlinePen,
    raw::{ps::cff::CffFontRef, types::Tag, TableProvider},
};

use super::super::glyphs::glyph_problem;

pub const DEFAULT_BLUE_ZONE_TOLERANCE: i64 = 4;
const CHECK_ID: &str = "monotype/CFF/blue_zones";

#[check(
    id = "monotype/CFF/blue_zones",
    rationale = "
        CFF hinting aligns horizontal extremes that fall inside a blue zone
        (BlueValues, OtherBlues, FamilyBlues, FamilyOtherBlues). An extreme
        point that misses a zone by a few units is not aligned and can jump by
        a pixel relative to its neighbours at small sizes, notably on Windows.
        Such points should be moved into the zone, or the zone widened.

        The distance from the zone that counts as \"close\" can be configured
        with the `tolerance` option (default 4 font units).
    ",
    proposal = "https://github.com/Monotype/fontspector/issues/100",
    title = "Are CFF control points positioned safely relative to the blue zones?"
)]
fn blue_zones(t: &Testable, context: &Context) -> CheckFnResult {
    let f = testfont!(t);
    skip!(
        !f.has_table(b"CFF "),
        "not-cff",
        "Blue zones are only checked in CFF-flavoured fonts."
    );
    let tolerance = match context.local_config(CHECK_ID).get("tolerance") {
        None => DEFAULT_BLUE_ZONE_TOLERANCE,
        Some(value) => match value.as_i64() {
            Some(v) if v >= 0 => v,
            _ => {
                return return_result(vec![Status::fail(
                    "invalid-config",
                    &format!("'tolerance' must be a non-negative integer, got {value}."),
                )])
            }
        },
    } as f64;

    let font = f.font();
    let Some(cff_data) = font.table_data(Tag::new(b"CFF ")) else {
        skip!("no-cff", "Could not read the CFF table.");
    };
    let upem = i32::from(font.head()?.units_per_em());
    let Ok(cff) = CffFontRef::new(cff_data.as_bytes(), 0, Some(upem)) else {
        skip!("bad-cff", "Could not parse the CFF table.");
    };

    let mut zones_by_subfont: HashMap<u16, Vec<(f64, f64)>> = HashMap::new();
    let mut findings = vec![];
    for gid in f.all_glyphs() {
        let Some(subfont) = cff.subfont_index(gid) else {
            continue;
        };
        let zones = zones_by_subfont.entry(subfont).or_insert_with(|| {
            cff.subfont_hinted(subfont, &[])
                .map(|(_, params)| {
                    [
                        params.blues,
                        params.other_blues,
                        params.family_blues,
                        params.family_other_blues,
                    ]
                    .iter()
                    .flat_map(|blues| blues.values().iter())
                    .map(|(bottom, top)| (bottom.to_f64(), top.to_f64()))
                    .collect()
                })
                .unwrap_or_default()
        });
        if zones.is_empty() {
            continue;
        }
        let mut pen = PointPen::default();
        f.draw_glyph(gid, &mut pen, DEFAULT_LOCATION)?;
        let mut reported = BTreeSet::new();
        for contour in &pen.contours {
            for (i, point) in contour.iter().enumerate() {
                if !point.on_curve || !is_extreme(contour, i) {
                    continue;
                }
                for &(bottom, top) in zones.iter() {
                    if close_to_zone(point.y, bottom, top, tolerance)
                        && reported.insert((point.y as i64, bottom as i64, top as i64))
                    {
                        findings.push((gid, *point, bottom, top));
                    }
                }
            }
        }
    }
    if findings.is_empty() {
        return Ok(Status::just_one_pass());
    }
    let mut status = Status::warn(
        "control-point-near-blue-zone",
        &format!(
            "The following glyphs have control points close to, but outside, a blue zone:\n\n{}",
            bullet_list(
                context,
                findings.iter().map(|(gid, point, bottom, top)| format!(
                    "{}: y={} close to blue zone [{bottom}, {top}]",
                    f.glyph_name_for_id_synthesise(*gid),
                    point.y
                ))
            )
        ),
    );
    for (gid, point, bottom, top) in findings {
        status.add_metadata(glyph_problem(
            &f,
            gid,
            Some((point.x as f32, point.y as f32)),
            Some(json!({ "y": point.y })),
            Some(json!({ "blue_zone": [bottom, top] })),
            "Control point is close to, but outside, a blue zone",
        ));
    }
    return_result(vec![status])
}

/// Within `tolerance` below the zone bottom or above the zone top, but not inside or on the zone.
fn close_to_zone(y: f64, bottom: f64, top: f64, tolerance: f64) -> bool {
    let (low, high) = if bottom <= top {
        (bottom, top)
    } else {
        (top, bottom)
    };
    (y >= low - tolerance && y < low) || (y > high && y <= high + tolerance)
}

/// A horizontal extreme: the neighbouring points sit at (nearly) the same height.
fn is_extreme(contour: &[Point], i: usize) -> bool {
    let n = contour.len();
    if n < 2 {
        return true;
    }
    let (Some(node), Some(before), Some(after)) = (
        contour.get(i),
        contour.get((i + n - 1) % n),
        contour.get((i + 1) % n),
    ) else {
        return false;
    };
    let near = |other: &Point| {
        let limit = if other.on_curve { 20.0 } else { 10.0 };
        (node.y - other.y).abs() <= limit
    };
    match (before.on_curve, after.on_curve) {
        (true, false) => near(after),
        (false, true) => near(before),
        _ => near(before) || near(after),
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Point {
    x: f64,
    y: f64,
    on_curve: bool,
}

#[derive(Default)]
struct PointPen {
    contours: Vec<Vec<Point>>,
}

impl PointPen {
    fn push(&mut self, x: f32, y: f32, on_curve: bool) {
        if self.contours.is_empty() {
            self.contours.push(vec![]);
        }
        if let Some(contour) = self.contours.last_mut() {
            contour.push(Point {
                x: f64::from(x),
                y: f64::from(y),
                on_curve,
            });
        }
    }
}

impl OutlinePen for PointPen {
    fn move_to(&mut self, x: f32, y: f32) {
        self.contours.push(vec![]);
        self.push(x, y, true);
    }

    fn line_to(&mut self, x: f32, y: f32) {
        self.push(x, y, true);
    }

    fn quad_to(&mut self, cx0: f32, cy0: f32, x: f32, y: f32) {
        self.push(cx0, cy0, false);
        self.push(x, y, true);
    }

    fn curve_to(&mut self, cx0: f32, cy0: f32, cx1: f32, cy1: f32, x: f32, y: f32) {
        self.push(cx0, cy0, false);
        self.push(cx1, cy1, false);
        self.push(x, y, true);
    }

    fn close(&mut self) {
        if let Some(contour) = self.contours.last_mut() {
            if contour.len() > 1 && contour.first() == contour.last() {
                contour.pop();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use fontspector_checkapi::codetesting::{
        assert_results_contain, assert_skip, run_check, run_check_with_config, test_able,
    };
    use fontspector_checkapi::{StatusCode, TestableType};
    use serde_json::json;

    fn on(y: f64) -> Point {
        Point {
            x: 0.0,
            y,
            on_curve: true,
        }
    }

    fn off(y: f64) -> Point {
        Point {
            x: 0.0,
            y,
            on_curve: false,
        }
    }

    #[test]
    fn test_close_to_zone() {
        // Zone [-12, 0]: baseline overshoot zone
        assert!(close_to_zone(-14.0, -12.0, 0.0, 4.0));
        assert!(close_to_zone(3.0, -12.0, 0.0, 4.0));
        assert!(close_to_zone(4.0, -12.0, 0.0, 4.0));
        assert!(!close_to_zone(0.0, -12.0, 0.0, 4.0));
        assert!(!close_to_zone(-12.0, -12.0, 0.0, 4.0));
        assert!(!close_to_zone(-6.0, -12.0, 0.0, 4.0));
        assert!(!close_to_zone(5.0, -12.0, 0.0, 4.0));
        assert!(!close_to_zone(-17.0, -12.0, 0.0, 4.0));
    }

    #[test]
    fn test_is_extreme() {
        // Flat top: neighbours at the same height
        let flat = vec![on(0.0), on(500.0), on(502.0), on(0.0)];
        assert!(is_extreme(&flat, 1));
        // Curve apex with horizontal handles
        let apex = vec![
            on(0.0),
            off(200.0),
            off(498.0),
            on(500.0),
            off(498.0),
            off(200.0),
        ];
        assert!(is_extreme(&apex, 3));
        // Diagonal: neighbours far away vertically
        let diagonal = vec![on(0.0), on(500.0), on(0.0)];
        assert!(!is_extreme(&diagonal, 1));
    }

    #[test]
    fn test_skip_ttf() {
        let results = run_check(blue_zones, test_able("montserrat/Montserrat-Regular.ttf"));
        assert_skip(&results);
    }

    #[test]
    fn test_source_sans_runs() {
        let results = run_check(
            blue_zones,
            test_able("source-sans-pro/OTF/SourceSansPro-Regular.otf"),
        );
        let worst = results.as_ref().unwrap().worst_status();
        assert!(worst == StatusCode::Pass || worst == StatusCode::Warn);
    }

    #[test]
    fn test_invalid_tolerance() {
        let testable = test_able("source-sans-pro/OTF/SourceSansPro-Regular.otf");
        let results = run_check_with_config(
            blue_zones,
            TestableType::Single(&testable),
            std::collections::HashMap::from([(
                CHECK_ID.to_string(),
                json!({ "tolerance": "four" }),
            )]),
        );
        assert_results_contain(&results, StatusCode::Fail, Some("invalid-config".into()));
    }
}
