//
// underline_metrics.rs
//
// Copyright © 2026 Monotype Imaging, Inc. All rights reserved
//
//! post underline metrics (clearance IDs 178–179).
//! Parity: FontSniffer `check_post` (underlinePosition / underlineThickness).

use fontspector_checkapi::{prelude::*, skip, testfont, FileTypeConvert};
use skrifa::raw::TableProvider;

#[check(
    id = "monotype/underline_metrics",
    rationale = "
        Monotype expects post.underlinePosition below the baseline (negative) and
        a positive underlineThickness so clients can draw a visible underline.
    ",
    proposal = "https://github.com/Monotype/fontspector/issues/90",
    title = "Are the post underline position and thickness sane?"
)]
fn underline_metrics(t: &Testable, _context: &Context) -> CheckFnResult {
    let font = testfont!(t);
    skip!(font.font().post().is_err(), "no-post", "No post table");
    let post = font.font().post().expect("post present after skip");
    let position = post.underline_position().to_i16();
    let thickness = post.underline_thickness().to_i16();
    let mut problems = vec![];
    if position >= 0 {
        problems.push(Status::fail(
            "underline-position-not-negative",
            &format!("post.underlinePosition is {position}; it should be a negative value."),
        ));
    }
    if thickness <= 0 {
        problems.push(Status::fail(
            "underline-thickness-not-positive",
            &format!("post.underlineThickness is {thickness}; it should be greater than zero."),
        ));
    }
    return_result(problems)
}

#[cfg(test)]
mod tests {
    use fontspector_checkapi::codetesting::{assert_pass, run_check, test_able};

    use super::underline_metrics;

    #[test]
    fn integration_pass_on_mada() {
        let testable = test_able("mada/Mada-Regular.ttf");
        assert_pass(&run_check(underline_metrics, testable));
    }
}
