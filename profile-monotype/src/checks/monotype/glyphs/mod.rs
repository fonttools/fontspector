mod contour_integrity;
mod empty_glyphs;
mod expected_composites;
mod first_glyphs;

pub use contour_integrity::contour_integrity;
pub use empty_glyphs::empty_glyphs;
pub use expected_composites::expected_composites;
pub use first_glyphs::first_glyphs;

use fontspector_checkapi::{
    pens::ContourCountPen, FontspectorError, Metadata, TestFont, DEFAULT_LOCATION,
};
use skrifa::GlyphId;

pub(crate) const NULL_GLYPH_NAMES: [&str; 3] = [".null", "null", "NULL"];
pub(crate) const NULL_GLYPH_NAME_VARIANTS: [&str; 6] =
    ["null", ".null", "Null", "NULL", ".NULL", ".Null"];
pub(crate) const CR_GLYPH_NAMES: [&str; 2] = ["nonmarkingreturn", "CR"];

pub(crate) fn contour_count(f: &TestFont, gid: GlyphId) -> Result<usize, FontspectorError> {
    let mut pen = ContourCountPen::new();
    f.draw_glyph(gid, &mut pen, DEFAULT_LOCATION)?;
    Ok(pen.contour_count())
}

pub(crate) fn glyph_problem(
    f: &TestFont,
    gid: GlyphId,
    position: Option<(f32, f32)>,
    actual: Option<serde_json::Value>,
    expected: Option<serde_json::Value>,
    message: &str,
) -> Metadata {
    Metadata::GlyphProblem {
        glyph_name: f.glyph_name_for_id_synthesise(gid),
        glyph_id: gid.to_u32(),
        userspace_location: None,
        position,
        actual,
        expected,
        message: message.to_string(),
    }
}

#[cfg(test)]
pub(crate) mod testing {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use fontspector_checkapi::Testable;
    use kurbo::BezPath;
    use skrifa::GlyphId;
    use write_fonts::{
        tables::{
            cmap::Cmap,
            glyf::{
                Anchor, Bbox, Component, ComponentFlags, CompositeGlyph, GlyfLocaBuilder, Glyph,
                SimpleGlyph, Transform,
            },
            head::Head,
            hhea::Hhea,
            hmtx::{Hmtx, LongMetric},
            maxp::Maxp,
            post::Post,
        },
        FontBuilder,
    };

    pub enum Shape {
        Empty,
        Path(BezPath),
        Composite(Vec<u16>),
    }

    pub struct TestGlyph {
        pub name: &'static str,
        pub shape: Shape,
        pub advance: u16,
        pub codepoint: Option<char>,
    }

    pub fn glyph(
        name: &'static str,
        shape: Shape,
        advance: u16,
        codepoint: Option<char>,
    ) -> TestGlyph {
        TestGlyph {
            name,
            shape,
            advance,
            codepoint,
        }
    }

    pub fn square(x: f64, y: f64, size: f64) -> BezPath {
        let mut path = BezPath::new();
        path.move_to((x, y));
        path.line_to((x, y + size));
        path.line_to((x + size, y + size));
        path.line_to((x + size, y));
        path.close_path();
        path
    }

    pub fn build_ttf(glyphs: &[TestGlyph]) -> Testable {
        let mut glyf_builder = GlyfLocaBuilder::new();
        for g in glyphs {
            let built = match &g.shape {
                Shape::Empty => Glyph::Empty,
                Shape::Path(path) => Glyph::Simple(SimpleGlyph::from_bezpath(path).unwrap()),
                Shape::Composite(components) => {
                    let mut iter = components.iter().map(|gid| {
                        Component::new(
                            GlyphId::new(u32::from(*gid)),
                            Anchor::Offset { x: 0, y: 0 },
                            Transform::default(),
                            ComponentFlags::default(),
                        )
                    });
                    let mut composite = CompositeGlyph::new(iter.next().unwrap(), Bbox::default());
                    for component in iter {
                        composite.add_component(component, Bbox::default());
                    }
                    Glyph::Composite(composite)
                }
            };
            glyf_builder.add_glyph(&built).unwrap();
        }
        let (glyf, loca, loca_format) = glyf_builder.build();
        let num_glyphs = glyphs.len() as u16;
        let metrics = glyphs
            .iter()
            .map(|g| LongMetric::new(g.advance, 0))
            .collect::<Vec<_>>();
        let cmap = Cmap::from_mappings(
            glyphs
                .iter()
                .enumerate()
                .filter_map(|(gid, g)| g.codepoint.map(|c| (c, GlyphId::new(gid as u32)))),
        )
        .unwrap();
        let mut builder = FontBuilder::new();
        builder
            .add_table(&Head {
                units_per_em: 1000,
                index_to_loc_format: loca_format as i16,
                ..Default::default()
            })
            .unwrap()
            .add_table(&Maxp {
                num_glyphs,
                ..Default::default()
            })
            .unwrap()
            .add_table(&Hhea {
                number_of_h_metrics: num_glyphs,
                ..Default::default()
            })
            .unwrap()
            .add_table(&Hmtx::new(metrics, vec![]))
            .unwrap()
            .add_table(&Post::new_v2(glyphs.iter().map(|g| g.name)))
            .unwrap()
            .add_table(&cmap)
            .unwrap()
            .add_table(&glyf)
            .unwrap()
            .add_table(&loca)
            .unwrap();
        Testable::new_with_contents("demo.ttf", builder.build())
    }

    pub fn standard_first_four() -> Vec<TestGlyph> {
        vec![
            glyph(".notdef", Shape::Path(square(50.0, 0.0, 400.0)), 500, None),
            glyph(".null", Shape::Empty, 0, Some('\u{0}')),
            glyph("nonmarkingreturn", Shape::Empty, 250, Some('\r')),
            glyph("space", Shape::Empty, 250, Some(' ')),
        ]
    }
}
