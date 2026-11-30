# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## Unreleased

### New Features

 - ensure STAT axis value names are unique (`monotype/STAT_axis_value_names`);
   FAIL when more than one non-elidable shares a name (regardless of elidable
   duplicates), WARN when duplicates exist with at most one non-elidable;
   exclude format 3 when a matching format 2 shares axis/value/nameID
 - assert OS/2.fsSelection italic/bold against name-table subfamily
   (`monotype/fsselection_subfamily`)
 - detect misspelled / near-canonical sfnt table tags (`monotype/wrong_table_tags`)

## v1.0.0 (2026-09-18)

### Chore

 - <csr-id-178f989dea5ccb0a2853fe9e32f7f6b270196b67/> Minimize the crates required by the hotfix crate
   * chore: Minimize the crates required by the hotfix crate
   
   * chore: Update fontc deps

### New Features

 - <csr-id-a1d6f34f36bfc98371c8c1b35a73f7f79ae55ccc/> new profile for 'Monotype'
   * feat: new profile for 'Monotype'
   
   * chore: fontations->skrifa
   
   ---------

### Bug Fixes

 - <csr-id-9f223e7b4504844293c9a16ef2fa613bbc255598/> extend excludes
   * fix(monotype): extend excludes
   
   * refactor(fontwerk): make 'checks' not private
   
   * refactor(monotype): rework registered checks
   
   ---------

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 4 commits contributed to the release over the course of 9 calendar days.
 - 3 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 3 unique issues were worked on: [#893](https://github.com/fonttools/fontspector/issues/893), [#905](https://github.com/fonttools/fontspector/issues/905), [#916](https://github.com/fonttools/fontspector/issues/916)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#893](https://github.com/fonttools/fontspector/issues/893)**
    - New profile for 'Monotype' ([`a1d6f34`](https://github.com/fonttools/fontspector/commit/a1d6f34f36bfc98371c8c1b35a73f7f79ae55ccc))
 * **[#905](https://github.com/fonttools/fontspector/issues/905)**
    - Minimize the crates required by the hotfix crate ([`178f989`](https://github.com/fonttools/fontspector/commit/178f989dea5ccb0a2853fe9e32f7f6b270196b67))
 * **[#916](https://github.com/fonttools/fontspector/issues/916)**
    - Extend excludes ([`9f223e7`](https://github.com/fonttools/fontspector/commit/9f223e7b4504844293c9a16ef2fa613bbc255598))
 * **Uncategorized**
    - Release fontspector-profile-monotype v1.0.0 ([`2ee1558`](https://github.com/fonttools/fontspector/commit/2ee1558e7a4d0bca79057f735ccdb1b5620caa2d))
</details>

