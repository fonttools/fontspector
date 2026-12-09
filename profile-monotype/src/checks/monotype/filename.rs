//
// filename.rs
//
// Copyright © 2026 Monotype Imaging, Inc. All rights reserved
//
//! Monotype filename rules (clearance IDs 9–13).
//! Logic aligned with `fonttoolkit/cli/FontSniffer.py` (`check_fileName`), with
//! whitespace/brackets validated on the full basename per the usability sheet.

use fontspector_checkapi::{constants::OutlineType, prelude::*, skip, testfont, FileTypeConvert};

const BRACKETS: [char; 6] = ['(', ')', '[', ']', '{', '}'];

fn basename_str(t: &Testable) -> Option<&str> {
    t.filename.file_name()?.to_str()
}

fn is_collection_bytes(contents: &[u8]) -> bool {
    contents.len() >= 4 && contents.starts_with(b"ttcf")
}

fn outline_format_label(is_collection: bool, outline: OutlineType) -> &'static str {
    if is_collection {
        "collection"
    } else {
        match outline {
            OutlineType::CFF => "CFF",
            OutlineType::TrueType => "TrueType",
        }
    }
}

fn extension_allowed(ext: &str, is_collection: bool, outline: OutlineType) -> bool {
    if is_collection {
        ext == "otc" || ext == "ttc"
    } else {
        match outline {
            OutlineType::CFF => ext == "otf",
            OutlineType::TrueType => ext == "ttf" || ext == "otf",
        }
    }
}

fn evaluate_filename_rules(
    file_name: &str,
    is_collection: bool,
    outline: Option<OutlineType>,
) -> Vec<Status> {
    let mut problems = vec![];

    if file_name.chars().filter(|c| *c == '.').count() != 1 {
        problems.push(Status::fail(
            "multiple-periods",
            &format!(
                "Filename '{file_name}' must contain exactly one period (before the extension)."
            ),
        ));
    }

    if file_name.chars().any(char::is_whitespace) {
        problems.push(Status::fail(
            "whitespace-in-filename",
            &format!("Filename '{file_name}' must not contain whitespace."),
        ));
    }

    if file_name.chars().any(|c| BRACKETS.contains(&c)) {
        problems.push(Status::fail(
            "brackets-in-filename",
            &format!("Filename '{file_name}' must not contain bracket characters ()[]{{}}."),
        ));
    }

    if file_name.chars().count() > 31 {
        problems.push(Status::fail(
            "filename-too-long",
            &format!(
                "Filename '{file_name}' is {} characters; the maximum is 31 including the extension.",
                file_name.chars().count()
            ),
        ));
    }

    if let Some(outline) = outline {
        if file_name.contains('.') {
            let ext = file_name
                .rsplit('.')
                .next()
                .unwrap_or("")
                .to_ascii_lowercase();
            let label = outline_format_label(is_collection, outline);
            if !extension_allowed(&ext, is_collection, outline) {
                problems.push(Status::warn(
                    "extension-outline-mismatch",
                    &format!("File extension '{ext}' does not match the outline format ({label})."),
                ));
            }
        }
    }

    problems
}

#[check(
    id = "monotype/filename",
    rationale = "
        Monotype submissions use predictable filenames so legacy applications (notably
        Microsoft Word style linking on macOS) and tooling can rely on short, simple names.
        Extensions should reflect the sfnt outline kind inside the file.
    ",
    proposal = "https://github.com/Monotype/fontspector/issues/88",
    title = "Does the filename follow Monotype naming rules?"
)]
fn filename(t: &Testable, _context: &Context) -> CheckFnResult {
    let Some(name) = basename_str(t) else {
        skip!("non-utf8-filename", "Filename is not valid UTF-8");
    };

    let is_collection = is_collection_bytes(&t.contents);
    let outline = Some(testfont!(t).outline_type());

    return_result(evaluate_filename_rules(name, is_collection, outline))
}

#[cfg(test)]
mod tests {
    use super::*;
    use fontspector_checkapi::{
        codetesting::{assert_pass, assert_results_contain, run_check, test_able},
        StatusCode, Testable,
    };

    #[test]
    fn multiple_periods_fail() {
        let statuses = evaluate_filename_rules("My.Font.ttf", false, Some(OutlineType::TrueType));
        assert!(statuses
            .iter()
            .any(|s| s.code.as_deref() == Some("multiple-periods")));
    }

    #[test]
    fn whitespace_and_brackets_fail() {
        let statuses =
            evaluate_filename_rules("My Font (1).ttf", false, Some(OutlineType::TrueType));
        assert!(statuses
            .iter()
            .any(|s| s.code.as_deref() == Some("whitespace-in-filename")));
        assert!(statuses
            .iter()
            .any(|s| s.code.as_deref() == Some("brackets-in-filename")));
    }

    #[test]
    fn filename_too_long_fail() {
        let long = format!("{}.ttf", "a".repeat(29));
        let statuses = evaluate_filename_rules(&long, false, Some(OutlineType::TrueType));
        assert!(statuses
            .iter()
            .any(|s| s.code.as_deref() == Some("filename-too-long")));
    }

    #[test]
    fn extension_mismatch_warns_for_cff_with_ttf() {
        let statuses = evaluate_filename_rules("Font.ttf", false, Some(OutlineType::CFF));
        assert!(statuses.iter().any(|s| {
            s.code.as_deref() == Some("extension-outline-mismatch")
                && s.severity == StatusCode::Warn
        }));
    }

    #[test]
    fn integration_pass_mada_filename() {
        let testable = test_able("mada/Mada-Regular.ttf");
        assert_pass(&run_check(filename, testable));
    }

    #[test]
    fn integration_extension_mismatch_cff_named_ttf() {
        let bytes = test_able("source-sans-pro/OTF/SourceSansPro-Black.otf")
            .contents
            .clone();
        let testable = Testable::new_with_contents("SourceSansPro-Black.ttf", bytes);
        assert_results_contain(
            &run_check(filename, testable),
            StatusCode::Warn,
            Some("extension-outline-mismatch".to_string()),
        );
    }
}
