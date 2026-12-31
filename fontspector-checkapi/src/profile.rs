use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{Check, CheckId, Context, FontspectorError, Registry, StatusCode, TestableType};
use std::collections::HashMap;

#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[derive(Serialize, Deserialize, Clone, Debug)]
/// An override directive
///
/// Profiles may choose to override the status of a check if the vendor
/// decides that they disagree about the severity of a particular problem.
/// To do this, they match against a result code, and provide a new status
/// and a reason for the override.
pub struct Override {
    /// Result code to match against
    pub code: String,
    /// Overridden status code
    pub status: StatusCode,
    /// Reason for the override
    pub reason: String,
}

impl Override {
    /// Create a new override
    pub fn new(code: &str, status: StatusCode, reason: &str) -> Self {
        Override {
            code: code.to_string(),
            status,
            reason: reason.to_string(),
        }
    }
}

#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
/// A check profile
///
/// A check profile is a collection of checks that are run together. Vendors
/// define the list of checks that they are interested in running when QA'ing
/// a font, and organise them into sections. They can also override the status
/// of checks, and provide configuration values which are passed to checks to
/// customise their behaviour.
///
/// Profiles are written in the TOML markup language, and can either be baked
/// into fontbakery, provided through plugin modules (this is needed when
/// a vendor profile contains check implementations not contained in the fontbakery
/// core), or provided as a separate TOML file on the command line.
pub struct Profile {
    /// Checks to run
    ///
    /// The list of checks to be run is organised into a number of named
    /// sections, with a list of check IDs in each section.
    pub sections: IndexMap<String, Vec<CheckId>>,
    /// The list of profiles to include
    ///
    /// Other profiles can be included by name. For example, the `universal`
    /// profile is a superset of the `opentype` provide and includes all its
    /// checks. Vendors may use this functionality to automatically include
    /// all future checks that get added to a particular profile; alternatively,
    /// they can list all the checks they want to run manually to avoid
    /// surprises when new checks are implemented on profiles they intend to use.
    include_profiles: Vec<String>,
    /// Checks to exclude from included profiles
    ///
    /// When including a profile, it is possible to exclude certain checks
    /// from that profile. This is useful when a vendor wants to use a profile
    /// in part, excluding certain checks.
    exclude_checks: Vec<CheckId>,
    /// Overrides
    ///
    /// Override the severity of included checks. See [Override] for more information.
    pub overrides: HashMap<CheckId, Vec<Override>>,
    /// Configuration defaults
    ///
    /// Each check is passed a [Context] object, which (among other things) contains
    /// a configuration map. This configuration map is built up from the defaults
    /// provided in the profile, and then overlaid with any user-provided configuration.
    /// For example, the `file_size` check can be first configured by the vendor
    /// by providing `WARN_SIZE` and `FAIL_SIZE` values in the profile; the user
    /// can then override these values on the command line.
    ///
    /// The defaults of included profiles are used too, except for the values
    /// which this profile sets itself.
    configuration_defaults: HashMap<CheckId, HashMap<String, serde_json::Value>>,

    #[cfg(feature = "python")]
    /// Code files to include to register Python-based checks
    pub check_definitions: Vec<String>,
}

impl Profile {
    /// Create a new profile
    pub fn from_toml(toml: &str) -> Result<Profile, toml::de::Error> {
        toml::from_str(toml)
    }

    /// Validate a profile
    ///
    /// This function checks that all the checks in the profile are known to the
    /// registry, resolving any included profiles and excluded checks, and that
    /// any filetypes used in checks are known to the registry.
    pub fn validate(&mut self, registry: &Registry) -> Result<(), FontspectorError> {
        // Resolve "include_profiles" and "exclude_checks" here
        for included_profile_str in self.include_profiles.iter() {
            if let Some(profile) = registry.profiles.get(included_profile_str) {
                // I want any new included sections to be at the top
                for section in profile.sections.keys().rev() {
                    if !self.sections.contains_key(section) {
                        self.sections.insert_before(0, section.clone(), vec![]);
                    }
                }
                for (section, checks) in &profile.sections {
                    #[allow(clippy::unwrap_used)] // We added all new sections just now
                    let existing_checks = self.sections.get_mut(section).unwrap();
                    for check in checks {
                        if !existing_checks.contains(check) {
                            existing_checks.push(check.clone());
                        }
                    }
                }
                // Values we set ourselves win over those of the included profile
                for (check_id, defaults) in &profile.configuration_defaults {
                    let our_defaults = self
                        .configuration_defaults
                        .entry(check_id.clone())
                        .or_default();
                    for (key, value) in defaults {
                        our_defaults
                            .entry(key.clone())
                            .or_insert_with(|| value.clone());
                    }
                }
            } else {
                return Err(FontspectorError::UnknownProfile(
                    included_profile_str.clone(),
                ));
            }
        }

        // Ensure we have all the checks we need
        let mut missing_checks = vec![];
        for section in self.sections.values() {
            for check_id in section {
                if !registry.checks.contains_key(check_id) {
                    missing_checks.push(check_id.clone());
                }
            }
        }

        // #[cfg(not(debug_assertions))]
        // if !missing_checks.is_empty() {
        //     return Err(format!("Missing checks: {}", missing_checks.join(", ")));
        // }

        // #[cfg(debug_assertions)]
        // for missing in missing_checks {
        //     log::warn!("Missing check: {}", missing);
        // }

        for check in registry.checks.values() {
            if !registry.filetypes.contains_key(check.applies_to) {
                return Err(FontspectorError::UnknownFileType {
                    check_id: check.id.to_string(),
                    filetype: check.applies_to.to_string(),
                });
            }
        }
        Ok(())
    }

    /// Determine a check order based on the profile
    ///
    /// This applies any user-provided command line configuration (include/exclude checks)
    /// and works out which checks apply to the set of [TestableType]s provided.
    /// It returns everything needed to run each check, in order.
    pub fn check_order<'t, 'r>(
        &self,
        include_checks: &[String],
        exclude_checks: &[String],
        registry: &'r Registry<'r>,
        general_context: Context,
        configuration: &HashMap<CheckId, serde_json::Value>,
        testables: &'t [TestableType],
    ) -> Vec<(String, &'t TestableType<'t>, &'r Check<'r>, Context)> {
        // Each testable gets its own context-specific cache.
        let testable_and_cache = testables
            .iter()
            .map(|t| (t, general_context.with_new_cache()));
        // I'm just going to cheat and use nested for loops instead of iterator madness.
        let mut order = vec![];
        let mut sections_and_checks = vec![];
        for (section_name, check_ids) in self.sections.iter() {
            for check_id in check_ids.iter() {
                if !included_excluded(check_id, include_checks, exclude_checks) {
                    continue;
                }
                // The profile itself may have excluded this check
                if self.exclude_checks.contains(&check_id.to_string()) {
                    continue;
                }
                if registry.checks.contains_key(check_id) {
                    sections_and_checks.push((section_name, check_id))
                } else {
                    log::warn!("Unknown check: {check_id}");
                }
            }
        }

        for (testable, context) in testable_and_cache {
            for (section_name, check_id) in sections_and_checks.iter() {
                #[allow(clippy::unwrap_used)] // We checked for this above
                let check = registry.checks.get(check_id.as_str()).unwrap();
                if check.applies(testable, registry)
                    && per_file_included_excluded(check_id, configuration, testable)
                {
                    let specialized_context = context.specialize(check, configuration, self);
                    order.push((
                        section_name.to_string(),
                        testable,
                        check,
                        specialized_context,
                    ));
                }
            }
        }
        order
    }

    /// Get the default configuration for a check
    pub fn defaults(&self, check_id: &str) -> HashMap<String, Value> {
        self.configuration_defaults
            .get(check_id)
            .unwrap_or(&HashMap::new())
            .clone()
    }
}

/// Apply inclusions and exclusions to a list of checks
///
/// Returns true if the check should be included, false if it should be excluded.
fn included_excluded(
    checkname: &str,
    include_checks: &[String],
    exclude_checks: &[String],
) -> bool {
    if !include_checks.is_empty() && !include_checks.iter().any(|id| checkname.contains(id)) {
        return false;
    }
    if exclude_checks.iter().any(|id| checkname.contains(id)) {
        return false;
    }
    true
}

/// Apply per-file inclusions and exclusions to a list of checks
///
/// Returns true if the check should be included, false if it should be excluded.
fn per_file_included_excluded(
    check_id: &str,
    configuration: &HashMap<CheckId, serde_json::Value>,
    testable: &TestableType,
) -> bool {
    if let Some(explicit_files) = configuration
        .get(check_id)
        .and_then(|x| x.get("explicit_files"))
        .and_then(|x| x.as_array())
    {
        let explicit_file_names: Vec<&str> =
            explicit_files.iter().flat_map(|x| x.as_str()).collect();
        return match testable {
            TestableType::Single(testable) => testable
                .basename()
                .is_some_and(|b| explicit_file_names.iter().any(|s| s == &b)),
            TestableType::Collection(_) => true,
        };
    }

    if let Some(skips) = configuration
        .get(check_id)
        .and_then(|x| x.get("exclude_files"))
        .and_then(|x| x.as_array())
    {
        if skips.is_empty() {
            return true;
        }
        let is_skipped = match testable {
            TestableType::Single(testable) => testable
                .basename()
                .is_some_and(|b| skips.iter().any(|s| s.as_str() == Some(&b))),
            // Maybe you should be able to skip a collection? But surely that just means "don't run the check"?
            TestableType::Collection(_) => false,
        };
        if is_skipped {
            return false;
        }
    }
    true
}
/// A builder for creating a profile
///
/// This is a convenience builder for creating a profile in code, rather than
/// through a TOML document.
pub struct ProfileBuilder<'a> {
    /// The profile being built
    profile: Profile,
    /// Current section name
    current_section: Option<String>,
    /// Checks to be registered, when we have a registry
    checks_to_register: Vec<Check<'a>>,
}

impl<'a> ProfileBuilder<'a> {
    /// Create a new profile builder
    pub fn new() -> Self {
        ProfileBuilder {
            checks_to_register: vec![],
            profile: Profile::default(),
            current_section: None,
        }
    }

    /// Add a new section to the profile
    pub fn add_section(mut self, name: &str) -> Self {
        self.current_section = Some(name.to_string());
        if !self.profile.sections.contains_key(name) {
            self.profile.sections.insert(name.to_string(), vec![]);
        } else {
            log::warn!("Section {name} already exists");
        }
        self
    }

    /// Add a check to the current section, registering it with the registry
    pub fn add_and_register_check(mut self, check: Check<'static>) -> Self {
        let check_id = check.id.to_string();
        if let Some(section) = &self.current_section {
            self.checks_to_register.push(check);
            #[allow(clippy::unwrap_used)] // current_section is only Some if we added that section
            self.profile
                .sections
                .get_mut(section)
                .unwrap()
                .push(check_id);
        } else {
            panic!("No section to add check to");
        }
        self
    }

    /// Include another profile
    pub fn include_profile(mut self, profile: &str) -> Self {
        self.profile.include_profiles.push(profile.to_string());
        self
    }

    /// Exclude a check
    pub fn exclude_check(mut self, check: &str) -> Self {
        self.profile.exclude_checks.push(check.to_string());
        self
    }

    /// Add an override for a check
    pub fn with_overrides(mut self, check_id: &str, overrides: Vec<Override>) -> Self {
        self.profile
            .overrides
            .insert(check_id.to_string(), overrides);
        self
    }

    /// Add configuration defaults for a check
    pub fn with_configuration_defaults(
        mut self,
        check_id: &str,
        configuration_defaults: HashMap<String, serde_json::Value>,
    ) -> Self {
        self.profile
            .configuration_defaults
            .insert(check_id.to_string(), configuration_defaults);
        self
    }

    /// Register the profile
    pub fn build(self, name: &str, registry: &mut Registry<'a>) -> Result<(), FontspectorError> {
        for check in self.checks_to_register {
            registry.register_check(check);
        }
        // Plugin profiles are lazy loaded and validated at use time, not in their
        // own executable. This allows them to reference built-in fontspector plugins
        // without having to link to them.
        registry.register_profile(name, self.profile, !current_executable_is_plugin())
    }
}

/// Are we a fontspector plugin?
pub(crate) fn current_executable_is_plugin() -> bool {
    std::env::var("FONTSPECTOR_PLUGIN").is_ok()
}

impl Default for ProfileBuilder<'_> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;
    use serde_json::json;

    fn defaults_for(toml: &str) -> HashMap<String, Value> {
        let mut registry = Registry::new();
        ProfileBuilder::new()
            .with_configuration_defaults(
                "file_size",
                HashMap::from([
                    ("WARN_SIZE".to_string(), json!(1)),
                    ("FAIL_SIZE".to_string(), json!(2)),
                ]),
            )
            .build("base", &mut registry)
            .unwrap();
        // Included by the TOML profile through another profile
        ProfileBuilder::new()
            .include_profile("base")
            .build("middle", &mut registry)
            .unwrap();
        registry
            .register_profile("custom", Profile::from_toml(toml).unwrap(), true)
            .unwrap();
        registry
            .get_profile("custom")
            .unwrap()
            .defaults("file_size")
    }

    #[test]
    fn test_included_configuration_defaults() {
        assert_eq!(
            defaults_for("include_profiles = ['middle']"),
            HashMap::from([
                ("WARN_SIZE".to_string(), json!(1)),
                ("FAIL_SIZE".to_string(), json!(2)),
            ])
        );
    }

    #[test]
    fn test_own_configuration_defaults_win() {
        assert_eq!(
            defaults_for(
                "include_profiles = ['middle']
                [configuration_defaults.file_size]
                WARN_SIZE = 10"
            ),
            HashMap::from([
                ("WARN_SIZE".to_string(), json!(10)),
                ("FAIL_SIZE".to_string(), json!(2)),
            ])
        );
    }
}
