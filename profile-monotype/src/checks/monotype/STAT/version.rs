//
// version.rs
//
// Copyright © 2026 Monotype Imaging, Inc. All rights reserved
//

use fontspector_checkapi::{prelude::*, skip, testfont, FileTypeConvert};
use skrifa::raw::TableProvider;

#[check(
    id = "monotype/STAT/version",
    rationale = "
        Variable fonts should expose STAT version 1.1 or newer so clients can rely on
        elidedFallbackNameID and current axis value record layouts.
    ",
    proposal = "https://github.com/Monotype/fontspector/issues/65",
    title = "Is the STAT table version 1.1 or higher?"
)]
fn version(t: &Testable, _context: &Context) -> CheckFnResult {
    let f = testfont!(t);
    let Ok(stat) = f.font().stat() else {
        skip!("no-stat", "STAT table not found");
    };
    let ver = stat.version();
    let (major, minor) = (ver.major, ver.minor);
    let ok = major > 1 || (major == 1 && minor >= 1);
    if ok {
        Ok(Status::just_one_pass())
    } else {
        Ok(Status::just_one_fail(
            "stat-version-too-old",
            &format!("STAT version is {major}.{minor}; expected 1.1 or higher.",),
        ))
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::version;
    use fontspector_checkapi::codetesting::{assert_pass, run_check, test_able};

    #[test]
    fn pass_on_cabin_vf() {
        assert_pass(&run_check(
            version,
            test_able("cabinvf/Cabin[wdth,wght].ttf"),
        ));
    }
}
