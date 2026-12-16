//
// mod.rs
//
// Copyright © 2026 Monotype Imaging, Inc. All rights reserved
//

use fontspector_checkapi::{Context, Status};

mod advance_widths;
mod composite_advance_widths;
mod space_widths;

pub use advance_widths::advance_widths;
pub use composite_advance_widths::composite_advance_widths;
pub use space_widths::space_widths;

/// FontSniffer `closeEnough` (`fontio3.fontmath.mathutilities.closeEnough`): |a − b| ≤ delta.
pub(crate) fn close_enough(actual: i32, expected: i32, delta: i32) -> bool {
    (actual - expected).abs() <= delta
}

/// Default |Δ| for hmtx vs CFF charstring and composite/base glyph comparisons (FontSniffer uses `< 3`).
pub const DEFAULT_ADVANCE_WIDTH_TOLERANCE: i32 = 3;

const TOLERANCE_CONFIG_KEY: &str = "tolerance";

/// Read optional `tolerance` from check configuration (non-negative integer, default [`DEFAULT_ADVANCE_WIDTH_TOLERANCE`]).
pub(crate) fn tolerance_from_config(context: &Context, check_id: &str) -> Result<i32, Status> {
    let config = context.local_config(check_id);
    let Some(value) = config.get(TOLERANCE_CONFIG_KEY) else {
        return Ok(DEFAULT_ADVANCE_WIDTH_TOLERANCE);
    };
    let Some(n) = value.as_i64() else {
        return Err(Status::fail(
            "invalid-config",
            &format!(
                "Config key '{TOLERANCE_CONFIG_KEY}' for {check_id} must be a non-negative integer."
            ),
        ));
    };
    if n < 0 {
        return Err(Status::fail(
            "invalid-config",
            &format!(
                "Config key '{TOLERANCE_CONFIG_KEY}' for {check_id} must be a non-negative integer (got {n})."
            ),
        ));
    }
    Ok(n as i32)
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use fontspector_checkapi::Context;
    use serde_json::json;

    use super::{
        close_enough, tolerance_from_config, DEFAULT_ADVANCE_WIDTH_TOLERANCE, TOLERANCE_CONFIG_KEY,
    };

    #[test]
    fn close_enough_uses_inclusive_delta() {
        assert!(close_enough(200, 202, 3));
        assert!(close_enough(200, 203, 3));
        assert!(!close_enough(200, 204, 3));
    }

    #[test]
    fn tolerance_default_when_config_missing() {
        let context = Context {
            configuration: HashMap::new(),
            ..Default::default()
        };
        match tolerance_from_config(&context, "monotype/hmtx/advance_widths") {
            Ok(t) => assert_eq!(t, DEFAULT_ADVANCE_WIDTH_TOLERANCE),
            Err(_) => panic!("expected Ok tolerance"),
        }
    }

    #[test]
    fn tolerance_reads_profile_value() {
        let context = Context {
            configuration: HashMap::from([(
                "monotype/hmtx/advance_widths".to_string(),
                json!({ TOLERANCE_CONFIG_KEY: 5 }),
            )]),
            ..Default::default()
        };
        match tolerance_from_config(&context, "monotype/hmtx/advance_widths") {
            Ok(t) => assert_eq!(t, 5),
            Err(_) => panic!("expected Ok tolerance"),
        }
    }

    #[test]
    fn tolerance_rejects_non_integer() {
        let context = Context {
            configuration: HashMap::from([(
                "monotype/hmtx/advance_widths".to_string(),
                json!({ TOLERANCE_CONFIG_KEY: "3" }),
            )]),
            ..Default::default()
        };
        assert!(tolerance_from_config(&context, "monotype/hmtx/advance_widths").is_err());
    }
}
