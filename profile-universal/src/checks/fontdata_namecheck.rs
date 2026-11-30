use fontspector_checkapi::{prelude::*, skip, testfont, FileTypeConvert};
use reqwest::blocking::Client;
use skrifa::{raw::tables::name::NameId, MetadataProvider};

const NAMECHECK_URL: &str = "http://namecheck.fontdata.com/";
const NAMECHECK_API_URL: &str = "http://namecheck.fontdata.com/api/";

#[check(
    id = "fontdata_namecheck",
    rationale = "
        We need to check names are not already used, and today the best place to check
        that is http://namecheck.fontdata.com
    ",
    proposal = "https://github.com/fonttools/fontbakery/issues/494",
    title = "Familyname must be unique according to namecheck.fontdata.com"
)]
fn fontdata_namecheck(t: &Testable, context: &Context) -> CheckFnResult {
    let f = testfont!(t);
    skip!(
        context.skip_network,
        "network-check",
        "Skipping network check"
    );
    let name = f
        .font()
        .localized_strings(NameId::FAMILY_NAME)
        .english_or_first()
        .ok_or(FontspectorError::General(
            "Family name not found".to_string(),
        ))?
        .to_string();
    let client = Client::builder()
        .user_agent("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_10_1)")
        .timeout(context.network_timeout.map(std::time::Duration::from_secs))
        .build()
        .map_err(|e| FontspectorError::Network(format!("Failed to create HTTP client: {e}")))?;
    let response = client
        .post(NAMECHECK_API_URL)
        .query(&[("q", name.clone())])
        .send()
        .map_err(|e| {
            FontspectorError::Network(format!("Failed to access: {NAMECHECK_URL}. {e}"))
        })?;
    let data: serde_json::Value = response.text().map_or(
        Err(FontspectorError::Network(
            "Failed to parse response".to_string(),
        )),
        |s| {
            serde_json::from_str(&s)
                .map_err(|e| FontspectorError::Network(format!("Failed to parse response: {e}")))
        },
    )?;
    let confidence = data
        .as_object()
        .and_then(|o| o.get("data"))
        .and_then(|x| x.as_object())
        .and_then(|o| o.get("confidence"))
        .and_then(|x| x.as_object())
        .and_then(|o| o.get("1.0"))
        .and_then(|v| v.as_f64())
        .ok_or(FontspectorError::Network(
            "Failed to find confidence".to_string(),
        ))?;
    Ok(if confidence > 0.0 {
        Status::just_one_info(
            "name-collision",
            &format!(
                r#"The family name "{name}" seems to be already in use.
Please visit {NAMECHECK_URL} for more info."#
            ),
        )
    } else {
        Status::just_one_pass()
    })
}

#[cfg(test)]
mod tests {
    use fontspector_checkapi::{
        codetesting::{assert_pass, assert_results_contain, run_check, test_able},
        StatusCode,
    };

    #[test]
    #[ignore = "The namecheck service is unreliable"]
    fn test_fontdata_namecheck() {
        let used = test_able("cabin/Cabin-Regular.ttf");
        let results = run_check(super::fontdata_namecheck, used);
        assert_results_contain(
            &results,
            StatusCode::Info,
            Some("name-collision".to_string()),
        );

        let unique = test_able("familysans/FamilySans-Regular.ttf");
        let results = run_check(super::fontdata_namecheck, unique);
        assert_pass(&results);
    }
}
