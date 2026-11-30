use fontspector_checkapi::{prelude::*, FileTypeConvert};
use hashbrown::HashMap;
use skrifa::string::StringId;

use crate::{checks::googlefonts::metadata::family_proto, constants::EXPECTED_COPYRIGHT_PATTERN};

#[check(
    id = "googlefonts/font_copyright",
    rationale = "
        
        This check aims at ensuring a uniform and legally accurate copyright statement
        on the name table entries and METADATA.pb files of font files across the Google
        Fonts library.

        We also check that the copyright field in METADATA.pb matches the
        contents of the name table nameID 0 (Copyright), and that the copyright
        notice within the METADATA.pb file is not too long; if it is more than 500
        characters, this may be an indication that either a full license or the
        font's description has been included in this field by mistake.
    
        The expected pattern for the copyright string adheres to the following rules:

        * It must say \"Copyright\" followed by a 4 digit year (optionally followed by
          a hyphen and another 4 digit year)

        * Additional years or year ranges are also valid.

        * An optional comma can be placed here.

        * Then it must say \"The <familyname> Project Authors\" and, within parentheses,
          a URL for a git repository must be provided. But we have an exception
          for the fonts from the Noto project, that simply have
          \"google llc. all rights reserved\" here.

        * The check is case insensitive and does not validate whether the familyname
          is correct, even though we'd obviously expect it to be.


        Here is an example of a valid copyright string:

        \"Copyright 2017 The Archivo Black Project Authors
         (https://github.com/Omnibus-Type/ArchivoBlack)\"

    ",
    proposal = "https://github.com/fonttools/fontbakery/pull/2383",
    proposal = "https://github.com/fonttools/fontbakery/issues/4829",
    title = "Copyright notices match canonical pattern in fonts",
    implementation = "all"
)]
fn font_copyright(c: &TestableCollection, context: &Context) -> CheckFnResult {
    let fonts = TTF.from_collection(c);
    let mut problems = vec![];
    let mdpb = c
        .get_file("METADATA.pb")
        .map(|x: &Testable| family_proto(x))
        .transpose()?;
    let mdpb_copyrights = mdpb
        .map(|proto| {
            proto
                .fonts
                .iter()
                .map(|f| (f.filename().to_string(), f.copyright().to_string()))
                .collect::<HashMap<String, _>>()
        })
        .unwrap_or_default();

    for font in fonts {
        let basename = font
            .filename
            .file_name()
            .and_then(|x| x.to_str())
            .unwrap_or_default();
        // let filename = font.filename.as_os_str().to_str().unwrap_or_default();
        let mut copyrights = vec![];
        font.get_name_entry_strings(StringId::COPYRIGHT_NOTICE)
            .for_each(|x| copyrights.push((format!("{basename}: Name Table entry"), x)));
        if let Some(md_copyright) = mdpb_copyrights.get(basename) {
            copyrights.push(("METADATA.pb".to_string(), md_copyright.to_string()));
        }
        let mut copyright_sources: HashMap<String, Vec<String>> = HashMap::new();
        for (source, string) in copyrights {
            let string = string.to_lowercase();
            if !EXPECTED_COPYRIGHT_PATTERN.is_match(&string) {
                problems.push(Status::fail(
                "bad-notice-format",
                &format!(
                  "{source}: Copyright notices should match a pattern similar to:\n\n\"Copyright 2020 The Familyname Project Authors (git url)\"\n\nBut instead we have got:\n\n\"{string}\""
                )
              )
            );
            }
            if string.len() > 500 {
                problems.push(Status::fail(
                "max-length",
                &format!(
                  "{}: The length of the following copyright notice ({}) exceeds 500 chars:\n\n\"{}\"",
                  source, string.len(), string
                )
              )
            );
            }
            let entry = copyright_sources.entry(string);
            entry.or_default().push(source);
        }
        if copyright_sources.len() > 1 {
            problems.push(Status::fail(
                "mismatch",
                &format!("Copyright notices differ between name table entries and METADATA.pb. The following entries were found:\n\n{}",
                bullet_list(
                  context,
                  copyright_sources.iter().map(|(a, b)| format!("{a}: {b:?}"))
              )
            )
          ))
        }
    }

    return_result(problems)
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::font_copyright;
    use fontspector_checkapi::{
        codetesting::{
            assert_pass, assert_results_contain, run_check_with_config, set_name_entry, test_able,
        },
        CheckResult, StatusCode, Testable, TestableCollection, TestableType,
    };
    use skrifa::raw::types::NameId;

    const GOOD_COPYRIGHT_NOTICES: [&str; 5] = [
        "Copyright 2017 The Archivo Black Project Authors (https://github.com/Omnibus-Type/ArchivoBlack)",
        "Copyright 2017-2018 The YearRange Project Authors (https://github.com/Looks/Good)",
        "Copyright 2012-2014, 2016, 2019-2021, 2023 The MultiYear Project Authors (https://github.com/With/ManyRanges)",
        "COPYRIGHT 2017 THE ARCHIVO BLACK PROJECT AUTHORS (HTTPS://GITHUB.COM/OMNIBUS-TYPE/ARCHIVOBLACK)",
        "copyright 2017 the archivo black project authors (https://github.com/omnibus-type/archivoblack)",
    ];

    fn mdpb(copyright: &str) -> Testable {
        let original = test_able("cabin/METADATA.pb");
        let text = String::from_utf8(original.contents.clone())
            .unwrap_or_else(|e| panic!("Invalid UTF-8 in Cabin METADATA fixture: {e}"));
        let old = "Copyright 2016 The Cabin Project Authors (impallari@gmail.com)";
        let updated = text.replacen(old, copyright, 1);
        Testable::new_with_contents("METADATA.pb", updated.into_bytes())
    }

    fn run(files: Vec<Testable>) -> Option<CheckResult> {
        let collection = TestableCollection::from_testables(files, None);
        run_check_with_config(
            font_copyright,
            TestableType::Collection(&collection),
            HashMap::new(),
        )
    }

    fn set_copyright(testable: &mut Testable, copyright: &str) {
        set_name_entry(
            testable,
            3,
            1,
            0x0409,
            NameId::COPYRIGHT_NOTICE,
            copyright.to_string(),
        );
    }

    #[test]
    fn test_font_copyright() {
        // Cabin's copyright uses an email address instead of a git URL.
        let testable = test_able("cabin/Cabin-Regular.ttf");
        let results = run(vec![testable]);
        assert_results_contain(
            &results,
            StatusCode::Fail,
            Some("bad-notice-format".to_string()),
        );

        for good_string in GOOD_COPYRIGHT_NOTICES {
            let mut testable = test_able("cabin/Cabin-Regular.ttf");
            set_copyright(&mut testable, good_string);
            assert_pass(&run(vec![testable.clone(), mdpb(good_string)]));

            let too_long = format!("{good_string}{}", "x".repeat(501 - good_string.len()));
            set_copyright(&mut testable, &too_long);
            let results = run(vec![testable.clone(), mdpb(&too_long)]);
            assert_results_contain(&results, StatusCode::Fail, Some("max-length".to_string()));
        }

        // Different (but valid) notices in the font and METADATA.pb.
        let mut testable = test_able("cabin/Cabin-Regular.ttf");
        set_copyright(&mut testable, GOOD_COPYRIGHT_NOTICES[0]);
        let results = run(vec![testable, mdpb(GOOD_COPYRIGHT_NOTICES[1])]);
        assert_results_contain(&results, StatusCode::Fail, Some("mismatch".to_string()));
    }
}
