//
// table_alignment.rs
//
// Copyright © 2026 Monotype Imaging, Inc. All rights reserved
//
//! Table offset alignment (clearance ID 7).
//! OpenType requires each table to begin on a 4-byte boundary in the file.

use fontspector_checkapi::{prelude::*, testfont, FileTypeConvert};

fn tag_display(tag: skrifa::Tag) -> String {
    String::from_utf8_lossy(&tag.into_bytes()).into_owned()
}

fn misaligned_table_statuses(font: &fontspector_checkapi::TestFont<'_>) -> Vec<Status> {
    font.font()
        .table_directory
        .table_records()
        .iter()
        .filter_map(|record| {
            let offset = record.offset();
            if offset.is_multiple_of(4) {
                return None;
            }
            Some(Status::warn(
                "table-not-4-byte-aligned",
                &format!(
                    "Table '{}' starts at offset {offset} which is not 4-byte aligned.",
                    tag_display(record.tag()),
                ),
            ))
        })
        .collect()
}

#[check(
    id = "monotype/table_alignment",
    rationale = "
        The OpenType specification requires every sfnt table to start at a file offset
        that is a multiple of four bytes. Misaligned tables can fail validation in
        toolchain checks and are not acceptable for new font production.
    ",
    proposal = "https://github.com/Monotype/fontspector/issues/89",
    title = "Are all font tables 4-byte aligned?"
)]
fn table_alignment(t: &Testable, _context: &Context) -> CheckFnResult {
    let font = testfont!(t);
    return_result(misaligned_table_statuses(&font))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::table_alignment;
    use fontspector_checkapi::{
        codetesting::{assert_pass, assert_results_contain, run_check, test_able},
        StatusCode, Testable,
    };
    use skrifa::FontRef;

    const TABLE_RECORD_SIZE: usize = 16;
    const TABLE_DIR_START: usize = 12;

    fn set_table_offset_in_place(font: &mut Testable, tag: &[u8; 4], new_offset: u32) {
        let f = FontRef::new(&font.contents).expect("valid test font");
        let num_tables = usize::from(f.table_directory().num_tables());
        for index in 0..num_tables {
            let record_start = TABLE_DIR_START + index * TABLE_RECORD_SIZE;
            let Some(record_tag) = font.contents.get(record_start..record_start + 4) else {
                continue;
            };
            if record_tag == tag.as_slice() {
                let offset_start = record_start + 8;
                let Some(offset_bytes) = font.contents.get_mut(offset_start..offset_start + 4)
                else {
                    panic!("table directory record truncated");
                };
                offset_bytes.copy_from_slice(&new_offset.to_be_bytes());
                return;
            }
        }
        panic!("table tag {:?} not in directory", tag);
    }

    #[test]
    fn pass_when_all_table_offsets_are_aligned() {
        assert_pass(&run_check(
            table_alignment,
            test_able("mada/Mada-Regular.ttf"),
        ));
    }

    #[test]
    fn warn_when_a_table_offset_is_not_aligned() {
        let mut testable = test_able("mada/Mada-Regular.ttf");
        let f = FontRef::new(&testable.contents).unwrap();
        let name_record = f
            .table_directory
            .table_records()
            .iter()
            .find(|r| r.tag().into_bytes() == *b"name")
            .expect("name table");
        let aligned = name_record.offset();
        assert!(aligned.is_multiple_of(4));
        set_table_offset_in_place(&mut testable, b"name", aligned + 1);

        assert_results_contain(
            &run_check(table_alignment, testable),
            StatusCode::Warn,
            Some("table-not-4-byte-aligned".to_string()),
        );
    }
}
