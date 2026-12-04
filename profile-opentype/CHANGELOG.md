# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## v1.9.2 (2026-12-04)

### Chore

 - <csr-id-2eeadab1ba4bc0c10143bc325ce95055466affe0/> Bump versions for republication

### Bug Fixes

 - <csr-id-f7c2e1c232a32095c721288b738592a6a9812992/> Use defaults if a config file is not present
   * fix(opentype/family/unique_names): Use defaults if a config file is not present
   
   * fix(opentype/family/unique_names): Remove test for explicit config, now we use defaults
   
   * chore: Bump internal deps

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 2 commits contributed to the release.
 - 4 days passed between releases.
 - 2 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 1 unique issue was worked on: [#1070](https://github.com/fonttools/fontspector/issues/1070)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#1070](https://github.com/fonttools/fontspector/issues/1070)**
    - Use defaults if a config file is not present ([`f7c2e1c`](https://github.com/fonttools/fontspector/commit/f7c2e1c232a32095c721288b738592a6a9812992))
 * **Uncategorized**
    - Bump versions for republication ([`2eeadab`](https://github.com/fonttools/fontspector/commit/2eeadab1ba4bc0c10143bc325ce95055466affe0))
</details>

## v1.9.1 (2026-11-30)

### Other

 - <csr-id-b9d166025fd5d30f46b79a36875428cf2b3c267b/> Fix release infrastructure
   * chore: Update *everyone*'s latest Cargo.toml versions
   
   * ci: Fix release infrastructure
 - <csr-id-7696b158059c37d7f4b1f24df9813a1c45ae65f7/> Release fontspector-profile-googlefonts v1.10.3, fontspector-profile-opentype v1.9.1, fontspector-profile-universal v1.10.2, fontspector-hotfix v0.8.1, fontspector-profile-fontwerk v1.3.6, fontspector-profile-iso15008 v1.0.10, fontspector-profile-microsoft v0.1.2, fontspector-profile-monotype v1.1.0, fontspector-profile-silfonts v1.0.1, fontspector v1.9.2

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 2 commits contributed to the release.
 - 2 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 1 unique issue was worked on: [#1058](https://github.com/fonttools/fontspector/issues/1058)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#1058](https://github.com/fonttools/fontspector/issues/1058)**
    - Fix release infrastructure ([`b9d1660`](https://github.com/fonttools/fontspector/commit/b9d166025fd5d30f46b79a36875428cf2b3c267b))
 * **Uncategorized**
    - Release fontspector-profile-googlefonts v1.10.3, fontspector-profile-opentype v1.9.1, fontspector-profile-universal v1.10.2, fontspector-hotfix v0.8.1, fontspector-profile-fontwerk v1.3.6, fontspector-profile-iso15008 v1.0.10, fontspector-profile-microsoft v0.1.2, fontspector-profile-monotype v1.1.0, fontspector-profile-silfonts v1.0.1, fontspector v1.9.2 ([`7696b15`](https://github.com/fonttools/fontspector/commit/7696b158059c37d7f4b1f24df9813a1c45ae65f7))
</details>

## v1.9.0 (2026-11-30)

### Other

 - <csr-id-ad7d9ad03023544997efb1ce1607db60bcf9685b/> Release fontspector-profile-opentype v1.9.0, safety bump fontspector-hotfix v0.8.0

### Chore

 - <csr-id-c0a50f23b3e61f2d49c330e825c35c43b98f0886/> Rework dependencies for new read-fonts API
   * chore: Git deps be gone
   
   * chore: Update fontations deps
   
   * chore: Update opentype profile to new fontations API
   
   * chore: Adapt everything to new API
   
   * chore: Another easy unification
   
   * chore: fontc dep update fallout

### New Features

 - <csr-id-dff27f201092c6d6d0f8359938f19c4f9cd7b26f/> parse unique_name_ids and unique_name_id_pairs from config
 - <csr-id-270c84be2cd291edb1193475953f8e9fd14f0e98/> check axis nameIDs resolve in name table
   * feat(opentype/varfont/valid_nameids): check axis nameIDs resolve in name table (#33)

### Bug Fixes

 - <csr-id-0bcf7aa8233359f9bbaac475cfcf67181be544c0/> skip unsupported name encodings
   Fontations decodes unknown platform/encoding pairs as empty strings, so those records were reported as empty. Skip them with supported_name_entry_encoding, as the family uniqueness check does.

### Test

 - <csr-id-41384ac69e6645bf485fe3bc17fda78b543d97b3/> Port remaining tests to Rust
   * test: Port more tests to Rust
   
   * ci: Remove Python test suite

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 6 commits contributed to the release over the course of 18 calendar days.
 - 20 days passed between releases.
 - 6 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 6 unique issues were worked on: [#1025](https://github.com/fonttools/fontspector/issues/1025), [#1033](https://github.com/fonttools/fontspector/issues/1033), [#1036](https://github.com/fonttools/fontspector/issues/1036), [#1044](https://github.com/fonttools/fontspector/issues/1044), [#1052](https://github.com/fonttools/fontspector/issues/1052), [#27](https://github.com/fonttools/fontspector/issues/27)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#1025](https://github.com/fonttools/fontspector/issues/1025)**
    - Skip unsupported name encodings ([`0bcf7aa`](https://github.com/fonttools/fontspector/commit/0bcf7aa8233359f9bbaac475cfcf67181be544c0))
 * **[#1033](https://github.com/fonttools/fontspector/issues/1033)**
    - Check axis nameIDs resolve in name table ([`270c84b`](https://github.com/fonttools/fontspector/commit/270c84be2cd291edb1193475953f8e9fd14f0e98))
 * **[#1036](https://github.com/fonttools/fontspector/issues/1036)**
    - Rework dependencies for new read-fonts API ([`c0a50f2`](https://github.com/fonttools/fontspector/commit/c0a50f23b3e61f2d49c330e825c35c43b98f0886))
 * **[#1044](https://github.com/fonttools/fontspector/issues/1044)**
    - Parse unique_name_ids and unique_name_id_pairs from config ([`dff27f2`](https://github.com/fonttools/fontspector/commit/dff27f201092c6d6d0f8359938f19c4f9cd7b26f))
 * **[#1052](https://github.com/fonttools/fontspector/issues/1052)**
    - Port remaining tests to Rust ([`41384ac`](https://github.com/fonttools/fontspector/commit/41384ac69e6645bf485fe3bc17fda78b543d97b3))
 * **[#27](https://github.com/fonttools/fontspector/issues/27)**
    - Parse unique_name_ids and unique_name_id_pairs from config ([`dff27f2`](https://github.com/fonttools/fontspector/commit/dff27f201092c6d6d0f8359938f19c4f9cd7b26f))
 * **Uncategorized**
    - Release fontspector-profile-opentype v1.9.0, safety bump fontspector-hotfix v0.8.0 ([`ad7d9ad`](https://github.com/fonttools/fontspector/commit/ad7d9ad03023544997efb1ce1607db60bcf9685b))
</details>

## v1.8.0 (2026-11-10)

### Chore

 - <csr-id-70ba7b1d8dbe31eb6ed87f157f07fe17afa202fd/> Port Python check to Rust
   * chore: Port Python check to Rust
   
   * test: Add test fixtures
 - <csr-id-72c96f7ba104074edfb9f5e52a682faaa13cd1bd/> Hide sourcefixes behind feature to slim deps
   * chore: Lint fixups
   
   * chore: Hide sourcefixes behind feature to slim deps
   
   * chore: Work under unification
 - <csr-id-a50b229a5652b27f9feb0cb3d087bd53eec4e538/> rename title for checkid opentype/family/unique_names
   * chore: rename title for checkid opentype/family/unique_names

### New Features

 - <csr-id-15ff8a507fc7b698df85f0b07cb6aa2b79f6e5fd/> check registered axis tags
   * feat(opentype/fvar/registered_axis_tags): check registered axis tags
   
   * test(opentype/fvar/registered_axis_tags): add test for invalid-unregistered-axis-tag
   
   * refactor(opentype/fvar/registered_axis_tags): fix lint error (if this value is `None`, it will panic)
   
   ---------
 - <csr-id-cf73d644f28766b0bcf058c69829612745901b84/> check number of glyphs: hmtx vs. cff
   * feat(opentype/hmtx_cff_num_glyphs): check number of glyphs: hmtx vs. cff
   
   * refactor(opentype/hmtx_cff_num_glyphs): remove obsolete comment
   
   * fix(opentype/hmtx_cff_num_glyphs): a panic when reading cff charset
   
   ---------
 - <csr-id-0a51f17d1a7edd2b6ddf6767b1d8c5ab107efba8/> specific name IDs must be unique in a font family
   * feat(opentype/family/unique_names): specific name IDs must be unique within font family
   
   * test(opentype/family/unique_names): extend unittest with variable fonts to check name ID 25
   
   * fix(family/unique_names): minor adjustments to comments
   
   * test(family/unique_names): add failing unittest for name ID combos
   
   for checking name IDs uniqueness of combos: 1+2, 16+17, 21+22
   
   * test(opentype/family/unique_names): code formatting
   
   * feat(opentype/family/unique_names): check name id combos to be unique in font family
   
   for checking name IDs uniqueness of combos: 1+2, 16+17, 21+22
   + remove obsolete test test_unique_names_cabin_fail
   
   * refactor(opentype/family/unique_names): rework check description based on latest updates
   
   * refactor(opentype/family/unique_names): extend unittests
   
   with examples from Monotype
   
   * refactor(opentype/family/unique_names): fix wrong name ID in check description
   
   * refactor(opentype/family/unique_names): extend unittest with expected message
   
   * refactor(opentype/family/unique_names): improve report message
   
   use file names instead of file paths
   
   * refactor(opentype/family/unique_names): fix 'panic' (make Lint happy)
   
   * test(opentype/family/unique_names): add failing unittest to check variable font without NID 25
   
   * refactor(opentype/family/unique_names): add config (for eg. name ID 25)
   
   * refactor(monotype): custom config for opentype/family/unique_names
   
   * refactor(opentype/family/unique_names): improve message text
   
   * refactor(opentype/family/unique_names): rework FontspectorError
   
   * refactor(opentype/family/unique_names): remove .to_string()
   
   ---------

### Bug Fixes

 - <csr-id-3510b1d82718cbfe3584be8aede4f169a685edf3/> fvar includes default instance
   * fix(opentype/varfont/valid_default_instance_nameids): check if there is a default instance in the fvar table
   
   * fix(opentype/varfont/valid_default_instance_nameids): formatting
   
   ---------
 - <csr-id-76c9bdaef4f084d6dc985121fa910802f0ec984e/> include language ID in empty-record…
   * fix(opentype/name/empty_records): include language ID in empty-record message

### Other

 - <csr-id-5aa47748032622aef5a816d5489a1115dccbc1b5/> Build in core, not as a plugin
   * build(silfonts): Build in core, not as a plugin
   
   * build(silfonts): Adapt to changes on main
   
   ---------
 - <csr-id-6f8adf81c9b8d5eb656afeece0167b8e1e6f2738/> Release fontspector-profile-opentype v1.8.0

### Refactor

 - <csr-id-177157fa5fedcaf31b2547bbe7a551acf1670335/> check if fvar nameids have real name entries
   * test(opentype/varfont/valid_nameids): create a failing unittest
   
   * refactor(opentype/varfont/valid_nameids): check if fvar nameid exists in name table
   
   * test(opentype/varfont/valid_nameids): fix unittests by adding names for added fvar instances
   
   ---------

### Test

 - <csr-id-99aa644d87c1e6c8528f3faa66c9baf7beab6aa2/> Port more tests to Rust

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 12 commits contributed to the release over the course of 19 calendar days.
 - 32 days passed between releases.
 - 12 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 11 unique issues were worked on: [#1000](https://github.com/fonttools/fontspector/issues/1000), [#1001](https://github.com/fonttools/fontspector/issues/1001), [#1013](https://github.com/fonttools/fontspector/issues/1013), [#1016](https://github.com/fonttools/fontspector/issues/1016), [#934](https://github.com/fonttools/fontspector/issues/934), [#963](https://github.com/fonttools/fontspector/issues/963), [#964](https://github.com/fonttools/fontspector/issues/964), [#987](https://github.com/fonttools/fontspector/issues/987), [#989](https://github.com/fonttools/fontspector/issues/989), [#995](https://github.com/fonttools/fontspector/issues/995), [#999](https://github.com/fonttools/fontspector/issues/999)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#1000](https://github.com/fonttools/fontspector/issues/1000)**
    - Hide sourcefixes behind feature to slim deps ([`72c96f7`](https://github.com/fonttools/fontspector/commit/72c96f7ba104074edfb9f5e52a682faaa13cd1bd))
 * **[#1001](https://github.com/fonttools/fontspector/issues/1001)**
    - Port Python check to Rust ([`70ba7b1`](https://github.com/fonttools/fontspector/commit/70ba7b1d8dbe31eb6ed87f157f07fe17afa202fd))
 * **[#1013](https://github.com/fonttools/fontspector/issues/1013)**
    - Port more tests to Rust ([`99aa644`](https://github.com/fonttools/fontspector/commit/99aa644d87c1e6c8528f3faa66c9baf7beab6aa2))
 * **[#1016](https://github.com/fonttools/fontspector/issues/1016)**
    - Build in core, not as a plugin ([`5aa4774`](https://github.com/fonttools/fontspector/commit/5aa47748032622aef5a816d5489a1115dccbc1b5))
 * **[#934](https://github.com/fonttools/fontspector/issues/934)**
    - Specific name IDs must be unique in a font family ([`0a51f17`](https://github.com/fonttools/fontspector/commit/0a51f17d1a7edd2b6ddf6767b1d8c5ab107efba8))
 * **[#963](https://github.com/fonttools/fontspector/issues/963)**
    - Check number of glyphs: hmtx vs. cff ([`cf73d64`](https://github.com/fonttools/fontspector/commit/cf73d644f28766b0bcf058c69829612745901b84))
 * **[#964](https://github.com/fonttools/fontspector/issues/964)**
    - Check if fvar nameids have real name entries ([`177157f`](https://github.com/fonttools/fontspector/commit/177157fa5fedcaf31b2547bbe7a551acf1670335))
 * **[#987](https://github.com/fonttools/fontspector/issues/987)**
    - Fvar includes default instance ([`3510b1d`](https://github.com/fonttools/fontspector/commit/3510b1d82718cbfe3584be8aede4f169a685edf3))
 * **[#989](https://github.com/fonttools/fontspector/issues/989)**
    - Check registered axis tags ([`15ff8a5`](https://github.com/fonttools/fontspector/commit/15ff8a507fc7b698df85f0b07cb6aa2b79f6e5fd))
 * **[#995](https://github.com/fonttools/fontspector/issues/995)**
    - Include language ID in empty-record… ([`76c9bda`](https://github.com/fonttools/fontspector/commit/76c9bdaef4f084d6dc985121fa910802f0ec984e))
 * **[#999](https://github.com/fonttools/fontspector/issues/999)**
    - Rename title for checkid opentype/family/unique_names ([`a50b229`](https://github.com/fonttools/fontspector/commit/a50b229a5652b27f9feb0cb3d087bd53eec4e538))
 * **Uncategorized**
    - Release fontspector-profile-opentype v1.8.0 ([`6f8adf8`](https://github.com/fonttools/fontspector/commit/6f8adf81c9b8d5eb656afeece0167b8e1e6f2738))
</details>

## v1.7.1 (2026-10-09)

### Other

 - <csr-id-c4226dc8450fe451d33f475f6509052bf5866855/> Release fontspector-profile-opentype v1.7.1

### Bug Fixes

 - <csr-id-76b618a8fcfab7f87877fb1ab58da3d49ec36d3c/> 'Extrabold' was incorrectly recognized as 'Bold'
   * test(opentype/mac_style): add failing unittest for 'Extrabold' font
   
   * test(opentype/mac_style): fix formatting
   
   * fix(is_bold): 'Extrabold' was incorrectly recognized as 'Bold'
   
   * refactor(opentype/mac_style): rework unittest + add more samples
   
   * test(opentype/mac_style): adjust unittest with uncommon names
   
   * fix(is_bold): improve the way it checks names
   
   * test(opentype/mac_style): add another example to unittest
   
   * refactor(is_bold): make Lint happy
   
   ---------

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 2 commits contributed to the release.
 - 21 days passed between releases.
 - 2 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 1 unique issue was worked on: [#947](https://github.com/fonttools/fontspector/issues/947)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#947](https://github.com/fonttools/fontspector/issues/947)**
    - 'Extrabold' was incorrectly recognized as 'Bold' ([`76b618a`](https://github.com/fonttools/fontspector/commit/76b618a8fcfab7f87877fb1ab58da3d49ec36d3c))
 * **Uncategorized**
    - Release fontspector-profile-opentype v1.7.1 ([`c4226dc`](https://github.com/fonttools/fontspector/commit/c4226dc8450fe451d33f475f6509052bf5866855))
</details>

## v1.7.0 (2026-09-18)

### Chore

 - <csr-id-178f989dea5ccb0a2853fe9e32f7f6b270196b67/> Minimize the crates required by the hotfix crate
   * chore: Minimize the crates required by the hotfix crate
   
   * chore: Update fontc deps
 - <csr-id-a193d56a4e4051b2f464bc59b9351a4439c023ce/> Move from dead fontations to skrifa/write_fonts
   * chore: Drop fontations dep, use skrifa/write_fonts
   
   * chore: Thanks clippy

### New Features

 - <csr-id-200f8a255e6a5e058583a4310d974801dd9acba4/> improvements for fonts with unusual file names
   * test(opentype/fsselection): add failing unittest for fonts with names 'Ita'
   
   * feat: improve font.style so it does not rely on filename only (static fonts) + add is_bold
   
   * test(opentype/fsselection): fix unittest
   
   * test(opentype/fsselection): add unittest with 'Ita' filename
   
   expected to fail because it is Regular font)
   
   * fix: formatting
   
   * refactor(opentype/fsselection): remove obsolete code from unittest
   
   * test(opentype/mac_style): rename 'skip' unittest and let it pass
   
   ---------

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 4 commits contributed to the release over the course of 9 calendar days.
 - 73 days passed between releases.
 - 3 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 3 unique issues were worked on: [#898](https://github.com/fonttools/fontspector/issues/898), [#905](https://github.com/fonttools/fontspector/issues/905), [#908](https://github.com/fonttools/fontspector/issues/908)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#898](https://github.com/fonttools/fontspector/issues/898)**
    - Move from dead fontations to skrifa/write_fonts ([`a193d56`](https://github.com/fonttools/fontspector/commit/a193d56a4e4051b2f464bc59b9351a4439c023ce))
 * **[#905](https://github.com/fonttools/fontspector/issues/905)**
    - Minimize the crates required by the hotfix crate ([`178f989`](https://github.com/fonttools/fontspector/commit/178f989dea5ccb0a2853fe9e32f7f6b270196b67))
 * **[#908](https://github.com/fonttools/fontspector/issues/908)**
    - Improvements for fonts with unusual file names ([`200f8a2`](https://github.com/fonttools/fontspector/commit/200f8a255e6a5e058583a4310d974801dd9acba4))
 * **Uncategorized**
    - Release fontspector-profile-opentype v1.7.0 ([`54eeb16`](https://github.com/fonttools/fontspector/commit/54eeb16dd6ee4bc17039570abb50dc865026d6af))
</details>

## v1.6.0 (2026-07-07)

### New Features

 - <csr-id-d787043511a3ce9b7a98a49aa6cbc0ee60ceb026/> add fsselection_wws check
   * feat(opentype): add fsselection_wws check
   
   Warn when OS/2 fsSelection bit 8 (WWS) is inconsistent with name
   table entries. If name IDs 21/22 are absent (font naming is already
   WWS-conformant), the WWS bit should be set. If name IDs 21/22 are
   present, the WWS bit should not be set.

### Refactor

 - <csr-id-7f61c7af0c64770e5b5c53f3aa757492c80d4e29/> make it more general (except other file name + except static fonts)
   * refactor(segment_vf_collection): more general (don't look for file name)
   
   * test: add Noto Sans resources for unittests
   
   * fix(ital_axis): don't skip static fonts (they can have STAT tables as well)
   
   * test(test_ital_axis_skip_static_fonts): better name
   
   * test(test_ital_axis_static_fonts_missing_stat): use static fonts without STAT table from 'main'
   
   * refactor(ital_axis): remove obsolete imports and fix formatting
   
   * fix: don't use !format!() if it's a string without variables.
   
   * fix(ital_axis): issue with panic
   
   ---------

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 3 commits contributed to the release.
 - 11 days passed between releases.
 - 2 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 2 unique issues were worked on: [#684](https://github.com/fonttools/fontspector/issues/684), [#847](https://github.com/fonttools/fontspector/issues/847)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#684](https://github.com/fonttools/fontspector/issues/684)**
    - Add fsselection_wws check ([`d787043`](https://github.com/fonttools/fontspector/commit/d787043511a3ce9b7a98a49aa6cbc0ee60ceb026))
 * **[#847](https://github.com/fonttools/fontspector/issues/847)**
    - Make it more general (except other file name + except static fonts) ([`7f61c7a`](https://github.com/fonttools/fontspector/commit/7f61c7af0c64770e5b5c53f3aa757492c80d4e29))
 * **Uncategorized**
    - Release fontspector-profile-opentype v1.6.0, safety bump fontspector-hotfix v0.4.0 ([`dd380e5`](https://github.com/fonttools/fontspector/commit/dd380e5f7d89a57a7b13e4fac184b73c44c0e0b9))
</details>

## v1.5.1 (2026-06-26)

### Test

 - <csr-id-35b60e025c28d65cb2c858691bf11d001da34802/> Move more tests from Python to Rust

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 2 commits contributed to the release.
 - 39 days passed between releases.
 - 1 commit was understood as [conventional](https://www.conventionalcommits.org).
 - 1 unique issue was worked on: [#825](https://github.com/fonttools/fontspector/issues/825)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#825](https://github.com/fonttools/fontspector/issues/825)**
    - Move more tests from Python to Rust ([`35b60e0`](https://github.com/fonttools/fontspector/commit/35b60e025c28d65cb2c858691bf11d001da34802))
 * **Uncategorized**
    - Release fontspector-checkapi v1.7.1, fontspector-profile-fontwerk v1.3.2, fontspector-profile-googlefonts v1.8.2, fontspector-profile-iso15008 v1.0.7, fontspector-profile-opentype v1.5.1, fontspector-profile-universal v1.8.2, fontspector-hotfix v0.3.1, fontspector v1.7.2 ([`accdd2a`](https://github.com/fonttools/fontspector/commit/accdd2a9c3ab285e71e5a047120cbe366cd80a84))
</details>

## v1.5.0 (2026-05-18)

<csr-id-0d19fe268f4ca901c88f68cef20b7426b981029a/>
<csr-id-7b32eca0846e594655f304250928295ffbf6496a/>
<csr-id-21088abcfe9357b6c28be5ce87557d306e8b93e2/>

### New Features

 - <csr-id-d7a8e964d234b7bf1693e85a7610d9a1f78c572f/> Interactive fixing
   * feat(googlefonts/canonical_filename): Add hotfix
   
   * chore(web): Hotfix testables all at once
   
   * chore(web): Improve display of fixables
   
   * chore(opentype/GDEF_non_mark_chars): Add metadata, sort output
   
   * chore: Thanks clippy
   
   * chore(googlefonts): Move style map into constants
   
   * feat(googlefonts/font_names): Detect bad styles based on typos and weightclass settings
   
   * chore(web): Improve message grouping (again)
   
   * chore: Adapt fix API to request and receive structured data
   
   * feat: WIP dialogues in hotfixes
   
   * feat(web): Fix but don't download
   
   * chore: Slightly better dialogue Ux
   
   * chore: Update web to new fix API
   
   * feat(googlefonts/font_names): Add interactive fix function for statics
   
   * chore: Update hotfix lib to new fix API
   
   * chore: Update web to new fix API
   
   * fix(googlefonts/font_names): Better problem reporting
   
   * fix(web): Loading spinner
   
   * chore: Thanks clippy
   
   * chore(web): Drop the log file properly
   
   * chore: Small web fixes
   
   * test: Fix up Python test
 - <csr-id-74bc84280b54782a68489b065764dee8335352a9/> More autofixes
   * chore(web): Don't offer to fix INFOs
   
   * feat: Various hotfixes
   
   * chore: Unused crate
 - <csr-id-73ef497a79337af8d6b69dccf5ae1aae5e068b2a/> add fvar/valid_range check
   * feat(opentype): add fvar/valid_range check
   
   Validates that each fvar axis maxValue is strictly greater than minValue.
   A degenerate axis where max <= min defines no usable variation range and
   indicates a build error (e.g. single-master designspace compiled as VF).

### Bug Fixes

 - <csr-id-2542d5654c3407a82f737861dfcd3dc5639c8571/> ital_axis check should skip on statics
   * fix(opentype/STAT/ital_axis): ital_axis check should skip on statics
   
   * chore: Thanks clippy
 - <csr-id-bc9fbfc8e568707ff450d3fc20ba28a722828646/> improve ital_axis italic detection and standalone italic handling
   * fix(opentype): improve ital_axis check italic detection and standalone italic handling
   
   Use TestFont::is_italic() (OS/2 fsSelection, head macStyle, name table,
   post italic angle) instead of filename pattern matching to detect italic
   fonts. Also handle standalone italic fonts correctly by validating their
   STAT ital axis values (ital=1, non-elidable) instead of failing with
   "missing-roman".

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 9 commits contributed to the release over the course of 72 calendar days.
 - 84 days passed between releases.
 - 8 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 8 unique issues were worked on: [#665](https://github.com/fonttools/fontspector/issues/665), [#679](https://github.com/fonttools/fontspector/issues/679), [#694](https://github.com/fonttools/fontspector/issues/694), [#700](https://github.com/fonttools/fontspector/issues/700), [#710](https://github.com/fonttools/fontspector/issues/710), [#712](https://github.com/fonttools/fontspector/issues/712), [#716](https://github.com/fonttools/fontspector/issues/716), [#782](https://github.com/fonttools/fontspector/issues/782)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#665](https://github.com/fonttools/fontspector/issues/665)**
    - Add fvar/valid_range check ([`73ef497`](https://github.com/fonttools/fontspector/commit/73ef497a79337af8d6b69dccf5ae1aae5e068b2a))
 * **[#679](https://github.com/fonttools/fontspector/issues/679)**
    - Improve ital_axis italic detection and standalone italic handling ([`bc9fbfc`](https://github.com/fonttools/fontspector/commit/bc9fbfc8e568707ff450d3fc20ba28a722828646))
 * **[#694](https://github.com/fonttools/fontspector/issues/694)**
    - More autofixes ([`74bc842`](https://github.com/fonttools/fontspector/commit/74bc84280b54782a68489b065764dee8335352a9))
 * **[#700](https://github.com/fonttools/fontspector/issues/700)**
    - Port Python tests to Rust (batch 2) ([`21088ab`](https://github.com/fonttools/fontspector/commit/21088abcfe9357b6c28be5ce87557d306e8b93e2))
 * **[#710](https://github.com/fonttools/fontspector/issues/710)**
    - Interactive fixing ([`d7a8e96`](https://github.com/fonttools/fontspector/commit/d7a8e964d234b7bf1693e85a7610d9a1f78c572f))
 * **[#712](https://github.com/fonttools/fontspector/issues/712)**
    - Ital_axis check should skip on statics ([`2542d56`](https://github.com/fonttools/fontspector/commit/2542d5654c3407a82f737861dfcd3dc5639c8571))
 * **[#716](https://github.com/fonttools/fontspector/issues/716)**
    - Silence printlns ([`0d19fe2`](https://github.com/fonttools/fontspector/commit/0d19fe268f4ca901c88f68cef20b7426b981029a))
 * **[#782](https://github.com/fonttools/fontspector/issues/782)**
    - New plugin architecture ([`7b32eca`](https://github.com/fonttools/fontspector/commit/7b32eca0846e594655f304250928295ffbf6496a))
 * **Uncategorized**
    - Release fontspector-checkapi v1.6.0, fontspector-profile-fontwerk v1.3.1, fontspector-profile-googlefonts v1.8.0, fontspector-profile-iso15008 v1.0.6, fontspector-profile-opentype v1.5.0, fontspector-profile-universal v1.8.0, fontspector-hotfix v0.2.0, fontspector v1.7.0, safety bump fontspector-hotfix v0.2.0 ([`b319e16`](https://github.com/fonttools/fontspector/commit/b319e16d70daabfed30fcb18d66b8400c00fd32f))
</details>

## v1.4.0 (2026-02-23)

### New Features

 - <csr-id-568958e9b33f5c11076dde02e89ce0a73bc6a07e/> Add machine-readable metadata to (almost) all checks
   * chore(api): Add structured metadata enum
   
   * feat(googlefonts/outline): Add machine-readable metadata to all outline checks
   
   * feat(interpolation_issues): Add machine-readable metadata to interpolation issues check
   
   * chore(api): Fix metadata type
   
   * feat(universal): Add machine-readable metadata to (almost) all checks
   
   * feat(opentype): Add machine-readable metadata to (almost) all checks
   
   * feat(googlefonts): Add machine-readable metadata to (almost) all checks

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 2 commits contributed to the release over the course of 2 calendar days.
 - 17 days passed between releases.
 - 1 commit was understood as [conventional](https://www.conventionalcommits.org).
 - 1 unique issue was worked on: [#629](https://github.com/fonttools/fontspector/issues/629)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#629](https://github.com/fonttools/fontspector/issues/629)**
    - Add machine-readable metadata to (almost) all checks ([`568958e`](https://github.com/fonttools/fontspector/commit/568958e9b33f5c11076dde02e89ce0a73bc6a07e))
 * **Uncategorized**
    - Release fontspector-checkapi v1.5.0, fontspector-fontbakery-bridge v1.3.0, fontspector-profile-fontwerk v1.3.0, fontspector-profile-googlefonts v1.7.0, fontspector-profile-opentype v1.4.0, fontspector-profile-universal v1.7.0, fontspector-hotfix v0.1.0, fontspector v1.6.0, safety bump fontspector-hotfix v0.1.0 ([`cb2a669`](https://github.com/fonttools/fontspector/commit/cb2a669f1f0963a68ba22bdc1e0cd56e602219ca))
</details>

## v1.3.1 (2026-02-06)

<csr-id-19b91cdf15a6d8ea7e60b616199d28e03c76ba4d/>

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 2 commits contributed to the release over the course of 1 calendar day.
 - 144 days passed between releases.
 - 1 commit was understood as [conventional](https://www.conventionalcommits.org).
 - 1 unique issue was worked on: [#611](https://github.com/fonttools/fontspector/issues/611)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#611](https://github.com/fonttools/fontspector/issues/611)**
    - Reformat ([`19b91cd`](https://github.com/fonttools/fontspector/commit/19b91cdf15a6d8ea7e60b616199d28e03c76ba4d))
 * **Uncategorized**
    - Release fontspector-checkapi v1.4.0, fontspector-profile-fontwerk v1.2.3, fontspector-profile-googlefonts v1.6.1, fontspector-profile-opentype v1.3.1, fontspector-profile-universal v1.6.0, fontspector v1.5.4 ([`b27d3e3`](https://github.com/fonttools/fontspector/commit/b27d3e3ab7e2cf650a02883d776808bde0611edd))
</details>

## v1.3.0 (2025-09-15)

<csr-id-90205a8089d1394f957cdf13cdcc461b73824425/>
<csr-id-abd4d4cf426666d0dac52706a763fb01d0e85d2c/>

### New Features

 - <csr-id-c6dfbb4ab45f78c2501baafa6abe603e9a3bd26e/> New check

### Bug Fixes

 - <csr-id-d58c9ef800041bb3ec8cd266907d4c03f1b548c9/> Improve formatting of bulleted lists, fixes #352

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 5 commits contributed to the release over the course of 54 calendar days.
 - 75 days passed between releases.
 - 4 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 3 unique issues were worked on: [#357](https://github.com/fonttools/fontspector/issues/357), [#381](https://github.com/fonttools/fontspector/issues/381), [#418](https://github.com/fonttools/fontspector/issues/418)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#357](https://github.com/fonttools/fontspector/issues/357)**
    - Improve formatting of bulleted lists, fixes #352 ([`d58c9ef`](https://github.com/fonttools/fontspector/commit/d58c9ef800041bb3ec8cd266907d4c03f1b548c9))
 * **[#381](https://github.com/fonttools/fontspector/issues/381)**
    - New check ([`c6dfbb4`](https://github.com/fonttools/fontspector/commit/c6dfbb4ab45f78c2501baafa6abe603e9a3bd26e))
 * **[#418](https://github.com/fonttools/fontspector/issues/418)**
    - Move the tests from Python to Rust ([`abd4d4c`](https://github.com/fonttools/fontspector/commit/abd4d4cf426666d0dac52706a763fb01d0e85d2c))
 * **Uncategorized**
    - Release fontspector-checkapi v1.2.0, fontspector-profile-fontwerk v1.2.0, fontspector-profile-googlefonts v1.4.0, fontspector-profile-opentype v1.3.0, fontspector-profile-universal v1.2.0, fontspector-profile-iso15008 v1.0.4, fontspector v1.5.0 ([`de4a966`](https://github.com/fonttools/fontspector/commit/de4a966105bea222ea98da69793ddbfbdd590f9d))
    - Fontspector-checkapi v1.1.2, fontspector-fontbakery-bridge v1.2.0, fontspector-profile-fontwerk v1.1.0, fontspector-profile-googlefonts v1.3.0, fontspector-profile-opentype v1.2.1, fontspector-profile-universal v1.1.2, fontspector v1.4.0 ([`90205a8`](https://github.com/fonttools/fontspector/commit/90205a8089d1394f957cdf13cdcc461b73824425))
</details>

## v1.2.1 (2025-08-11)

### Bug Fixes

 - <csr-id-d58c9ef800041bb3ec8cd266907d4c03f1b548c9/> Improve formatting of bulleted lists, fixes #352

## v1.2.0 (2025-07-02)

<csr-id-138edbbfba88008d71d9247eccbdfc017fef8b81/>
<csr-id-a6b7ffc4f39c6b1c1bd92cd9b07f4ba22d54ef2e/>

### New Features

 - <csr-id-06e1ff0b9234917d3040559465b70c4b3c44e61e/> fontwerk profile

### Bug Fixes

<csr-id-24e8aaeb0226552af2a94eb51b724afbf4f29cf3/>

 - <csr-id-46e90e51624979590af83272f96cbcfc521b7d0a/> Improve rationale rewrapping
   * fix(cli): Improve rationale rewrapping
* chore: Style fixes for new clippy
* Extend test for bold_italic_unique_for_nameid1 with condensed styles
* Add missing ttFonts to unittest
* Fix bold_italic_unique_for_nameid1
* Use: .first(), because we avoid indexing into vectors
* Fix: Lint issue

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 6 commits contributed to the release over the course of 11 calendar days.
 - 13 days passed between releases.
 - 5 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 5 unique issues were worked on: [#161](https://github.com/fonttools/fontspector/issues/161), [#279](https://github.com/fonttools/fontspector/issues/279), [#287](https://github.com/fonttools/fontspector/issues/287), [#291](https://github.com/fonttools/fontspector/issues/291), [#299](https://github.com/fonttools/fontspector/issues/299)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#161](https://github.com/fonttools/fontspector/issues/161)**
    - Fontwerk profile ([`06e1ff0`](https://github.com/fonttools/fontspector/commit/06e1ff0b9234917d3040559465b70c4b3c44e61e))
 * **[#279](https://github.com/fonttools/fontspector/issues/279)**
    - Allow larger families with same bits ([`24e8aae`](https://github.com/fonttools/fontspector/commit/24e8aaeb0226552af2a94eb51b724afbf4f29cf3))
 * **[#287](https://github.com/fonttools/fontspector/issues/287)**
    - Deny indexing slicing ([`a6b7ffc`](https://github.com/fonttools/fontspector/commit/a6b7ffc4f39c6b1c1bd92cd9b07f4ba22d54ef2e))
 * **[#291](https://github.com/fonttools/fontspector/issues/291)**
    - Update fontations dependencies ([`138edbb`](https://github.com/fonttools/fontspector/commit/138edbbfba88008d71d9247eccbdfc017fef8b81))
 * **[#299](https://github.com/fonttools/fontspector/issues/299)**
    - Improve rationale rewrapping ([`46e90e5`](https://github.com/fonttools/fontspector/commit/46e90e51624979590af83272f96cbcfc521b7d0a))
 * **Uncategorized**
    - Release fontspector-checkapi v1.1.1, fontspector-profile-opentype v1.2.0, fontspector-profile-googlefonts v1.1.1, fontspector-profile-universal v1.1.1, fontspector v1.2.0 ([`f407a9a`](https://github.com/fonttools/fontspector/commit/f407a9aaf0aae501443842311f1b5c27eab007b6))
</details>

## v1.1.0 (2025-06-19)

<csr-id-f44be5515dcaea17b96b1df7a4b11407561d0c17/>

### New Features

<csr-id-82b1cb17c491e78f6adc0811bb632cc1531dd7dc/>

 - <csr-id-ea5107c15304c96b035aab80551ce8ddb7e7e98b/> Add fix function
   * chore(api): add_table is not polymorphic so this idea just didn't work
* feat(cjk_vertical_metrics): Add fix function
* feat(cli): Allow TOML config, allow explicit_checks/exclude_checks keys
* fix(opentype/vendor_id): Support config file key property

### Bug Fixes

 - <csr-id-5382a410d33321beecee209b270ba4158fc1514b/> cff font* test: Extend unittest for monospace* feat(monospace): fix output message* test(monospace): make unittest fail with CFF font (as expected)* fix(monospace): remove 'glyf' from required tables

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 6 commits contributed to the release over the course of 23 calendar days.
 - 31 days passed between releases.
 - 4 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 4 unique issues were worked on: [#125](https://github.com/fonttools/fontspector/issues/125), [#234](https://github.com/fonttools/fontspector/issues/234), [#275](https://github.com/fonttools/fontspector/issues/275), [#280](https://github.com/fonttools/fontspector/issues/280)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#125](https://github.com/fonttools/fontspector/issues/125)**
    - Allow TOML config, allow explicit_checks/exclude_checks keys ([`82b1cb1`](https://github.com/fonttools/fontspector/commit/82b1cb17c491e78f6adc0811bb632cc1531dd7dc))
 * **[#234](https://github.com/fonttools/fontspector/issues/234)**
    - Cff font* test: Extend unittest for monospace* feat(monospace): fix output message* test(monospace): make unittest fail with CFF font (as expected)* fix(monospace): remove 'glyf' from required tables ([`5382a41`](https://github.com/fonttools/fontspector/commit/5382a410d33321beecee209b270ba4158fc1514b))
 * **[#275](https://github.com/fonttools/fontspector/issues/275)**
    - Improve error handling ([`f44be55`](https://github.com/fonttools/fontspector/commit/f44be5515dcaea17b96b1df7a4b11407561d0c17))
 * **[#280](https://github.com/fonttools/fontspector/issues/280)**
    - Add fix function ([`ea5107c`](https://github.com/fonttools/fontspector/commit/ea5107c15304c96b035aab80551ce8ddb7e7e98b))
 * **Uncategorized**
    - Release fontspector-checkapi v1.1.0, fontspector-profile-opentype v1.1.0, fontspector-profile-googlefonts v1.1.0, fontspector-profile-universal v1.1.0 ([`b126546`](https://github.com/fonttools/fontspector/commit/b12654669b361af01b98615c288f3bb816cfe0f6))
    - Release fontspector-profile-opentype v1.1.0, fontspector-profile-googlefonts v1.1.0, fontspector-profile-universal v1.1.0 ([`7cd073b`](https://github.com/fonttools/fontspector/commit/7cd073b65714dc47fc6a007308bc7f466612010c))
</details>

## v1.0.2 (2025-05-19)

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 3 commits contributed to the release over the course of 7 calendar days.
 - 11 days passed between releases.
 - 0 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 2 unique issues were worked on: [#107](https://github.com/fonttools/fontspector/issues/107), [#111](https://github.com/fonttools/fontspector/issues/111)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#107](https://github.com/fonttools/fontspector/issues/107)**
    - Move to fontations crate ([`da2830b`](https://github.com/fonttools/fontspector/commit/da2830ba694bf3379142a81dad043031e1c39f35))
 * **[#111](https://github.com/fonttools/fontspector/issues/111)**
    - Include most of the fixes from gftools-fix ([`2de6875`](https://github.com/fonttools/fontspector/commit/2de68751c8c4da8c29f9e46d444280cdf478c6b2))
 * **Uncategorized**
    - Release fontspector-profile-opentype v1.0.2, fontspector-profile-googlefonts v1.0.2, fontspector-profile-universal v1.0.2 ([`fd2d019`](https://github.com/fonttools/fontspector/commit/fd2d0197d3918c1f74890b69fed4fe49ac8a3408))
</details>

## v1.0.1 (2025-05-08)

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 4 commits contributed to the release.
 - 0 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 2 unique issues were worked on: [#105](https://github.com/fonttools/fontspector/issues/105), [#106](https://github.com/fonttools/fontspector/issues/106)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#105](https://github.com/fonttools/fontspector/issues/105)**
    - Fix font_version parsing ([`cbf7b4b`](https://github.com/fonttools/fontspector/commit/cbf7b4bdd0cc30ddda32c919cbbae9a5e0e09cd2))
 * **[#106](https://github.com/fonttools/fontspector/issues/106)**
    - Fix gpos/gsub typo ([`95867d8`](https://github.com/fonttools/fontspector/commit/95867d8e2048e160735ac7b7f5bb7e99b0fee50e))
 * **Uncategorized**
    - Release fontspector-checkhelper v1.0.1, fontspector-profile-opentype v1.0.1, fontspector-profile-googlefonts v1.0.1, fontspector-profile-universal v1.0.1 ([`6ee7aed`](https://github.com/fonttools/fontspector/commit/6ee7aeda28e6961710b748e346cc1cc8c3e26b82))
    - Add changelogs ([`8b511ed`](https://github.com/fonttools/fontspector/commit/8b511eda27d0f3c7bb9e1f21d9749585e35c2fce))
</details>

## v1.0.0 (2025-05-08)

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 77 commits contributed to the release.
 - 0 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 0 issues like '(#ID)' were seen in commit messages

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **Uncategorized**
    - Merge pull request #102 from fonttools/release-prep ([`e5435f4`](https://github.com/fonttools/fontspector/commit/e5435f4ab282338ccc818daca8dacf543de27022))
    - Read profile cargo files for release ([`5fe1c5a`](https://github.com/fonttools/fontspector/commit/5fe1c5aff636944c257ec25b19004426660db0c2))
    - Prep for 1.0.0 release ([`c1ef822`](https://github.com/fonttools/fontspector/commit/c1ef822c860b8dd53b363c9b69201981c75f757c))
    - Merge pull request #90 from fonttools/fix-87 ([`2319315`](https://github.com/fonttools/fontspector/commit/2319315f716210e99f25bc1e932be44e595322d4))
    - Downgrade fail to warn, fixes #87 ([`8e9b831`](https://github.com/fonttools/fontspector/commit/8e9b8311d2aca93ba65b6cb6cceecab00a1ebf76))
    - Merge pull request #80 from fonttools/dependency-hell ([`b8ec37d`](https://github.com/fonttools/fontspector/commit/b8ec37d7d52f440fc2d6a9470ee2d3056df2d94c))
    - Use skrifa::raw instead of read_fonts, pin deps ([`76eacb7`](https://github.com/fonttools/fontspector/commit/76eacb755b79772e761b832b8fe8983af81e07fa))
    - Merge pull request #63 from LuxxxLucy/lucy-multiple-proposal-br ([`2d675d5`](https://github.com/fonttools/fontspector/commit/2d675d5bfe5cdb3de99e1a2cf8c65964c144bc52))
    - A little more information ([`9ddede9`](https://github.com/fonttools/fontspector/commit/9ddede9bed035098a91ad07d6e8a70a873b2905c))
    - Update the checks ([`4110dcf`](https://github.com/fonttools/fontspector/commit/4110dcfd1c79131aea9893523b50e0b0bdfd2f95))
    - Latest read-fonts API ([`47a5310`](https://github.com/fonttools/fontspector/commit/47a531036503433ae38f78ef4fad98cf76536bf7))
    - Allow returning a code with an error ([`4b9f110`](https://github.com/fonttools/fontspector/commit/4b9f110c8d47f11401d49f533c06f93ed37ce7b1))
    - New clippy found new lints! ([`1933d0a`](https://github.com/fonttools/fontspector/commit/1933d0a7835610c4c59e2ca272696789320992e9))
    - Run cargo fmt ([`a97b2a9`](https://github.com/fonttools/fontspector/commit/a97b2a96d2ffbf6fab861b842096159d666a4dc9))
    - Neater repo organization (opentype profile) ([`f7c336d`](https://github.com/fonttools/fontspector/commit/f7c336db697bad52d7fa6cbd9fad9fd4a6392158))
    - Path direction check (with disclaimer) ([`9e1d13a`](https://github.com/fonttools/fontspector/commit/9e1d13a51a5ac1caa044b1e33a8deb4a31ed988a))
    - Move BezGlyph for re-use ([`853e720`](https://github.com/fonttools/fontspector/commit/853e720b160873e68dbb65ed52b7b6fc8fdf34a4))
    - Silence warnings ([`d26e978`](https://github.com/fonttools/fontspector/commit/d26e978be6dbedf3aea4a363c7aa4d06495e71d3))
    - Use ProfileBuilder to simplify OpenType profile ([`3f7d038`](https://github.com/fonttools/fontspector/commit/3f7d0387fd5112512b383261c4e59bb15e8efe93))
    - Move alt_caron to universal ([`d3f4035`](https://github.com/fonttools/fontspector/commit/d3f4035c1b67c7749600d124e5e97f7fd0f19d2c))
    - Stat_has_axis_value_tables / inconsistencies_between_fvar_STAT ([`ed2aa43`](https://github.com/fonttools/fontspector/commit/ed2aa43f514c6f340a8db6a5b9924f4ebd431c55))
    - Opentype/gpos_kerning_info => gpos_kerning_info (Universal profile) ([`854af14`](https://github.com/fonttools/fontspector/commit/854af14cacb2c785ac5f27e8fc64bd2b8c966743))
    - [opentype/stat/ital_axis] Escape the double quotes in rationale string ([`f73946b`](https://github.com/fonttools/fontspector/commit/f73946bd29f33aa2660ad820bd1dc7bcb6a7d2b1))
    - [opentype/stat/ital_axis] update rationale ([`0d8af42`](https://github.com/fonttools/fontspector/commit/0d8af42ffce929a8e54a90bdab84884c472c7c5f))
    - Use cache to determine codepoints in font ([`0514efc`](https://github.com/fonttools/fontspector/commit/0514efcf5e99d3c157fad5795816183d8f84e091))
    - Summarize super long title ([`8d4606f`](https://github.com/fonttools/fontspector/commit/8d4606f5da6ea8f66cc5e5adb2a04e1dd81f8aea))
    - Hide the blocked checks, we can't do anything about them ([`df298c1`](https://github.com/fonttools/fontspector/commit/df298c1a2a86b73521a4c208ce13d924d80ffe41))
    - NameID Display changed! ([`a12c7b0`](https://github.com/fonttools/fontspector/commit/a12c7b05939673a0f83b1d1e56ac6d9d227296db))
    - More micro-optimizations ([`7886854`](https://github.com/fonttools/fontspector/commit/788685487526a9d2d10a4b4466c59ebe307bd432))
    - Optimizations ([`dc71848`](https://github.com/fonttools/fontspector/commit/dc7184813e71e56c302d84bb18a06f9ae37747c8))
    - Export a DEFAULT_LOCATION setting ([`1ab59e9`](https://github.com/fonttools/fontspector/commit/1ab59e9064181e168765ea3f6cab9d8a28ddac5c))
    - Move all pens to a utility module in checkapi ([`8f86fd5`](https://github.com/fonttools/fontspector/commit/8f86fd56087c660943f39957d5471d865d2755fd))
    - Alt_caron ([`e878068`](https://github.com/fonttools/fontspector/commit/e8780680b042eb4800b069e2456222640ff00f75))
    - Fontations bug now fixed ([`f33b018`](https://github.com/fonttools/fontspector/commit/f33b0186cd55027ffbd564ba4422e102c524503b))
    - Silence warning ([`d2dad2a`](https://github.com/fonttools/fontspector/commit/d2dad2a5caacc8aab4de527787c7056a14d7bc94))
    - Italic angle check ([`73f7f01`](https://github.com/fonttools/fontspector/commit/73f7f01d9ee72a1807f4e1e6c06d8bb51fa4c605))
    - Gdef_non_mark_chars ([`73c02ec`](https://github.com/fonttools/fontspector/commit/73c02ec6de4d196ad7b3a5415e32c83462892f20))
    - Loca_maxp_num_glyphs ([`3f54264`](https://github.com/fonttools/fontspector/commit/3f542641bb55a8dd0089e1353912347eb464a63c))
    - Update legacy checks proposal field ([`ad3861e`](https://github.com/fonttools/fontspector/commit/ad3861e292ef2e1cbf118d5df8329c961123c90c))
    - Another check ([`9031c2a`](https://github.com/fonttools/fontspector/commit/9031c2adc5257bad10605d3962f78e08894aa92c))
    - More tests passing ([`43a758f`](https://github.com/fonttools/fontspector/commit/43a758f6a57ac82075e34775e2d8e21016a3c66a))
    - GDEF tests ([`a7c0d86`](https://github.com/fonttools/fontspector/commit/a7c0d86a9284a8293bdd8548754ec0b6e4d9dfcb))
    - Pass tests ([`e2ea2c8`](https://github.com/fonttools/fontspector/commit/e2ea2c820482310f8cfe83801701d03ac81b404b))
    - Expose FeatureRecord/Feature tables nicely ([`3a23051`](https://github.com/fonttools/fontspector/commit/3a230516002dbb17473a12c01c63b1e584dc0b1b))
    - Share itertools versions ([`71e6f81`](https://github.com/fonttools/fontspector/commit/71e6f81d35e3fbe8540a38ec532e382effa87459))
    - Debugging prints... ([`326b634`](https://github.com/fonttools/fontspector/commit/326b634e7eb36ddf2e445d722019e91befa0850f))
    - Everyone gets unicode-properties! ([`6218042`](https://github.com/fonttools/fontspector/commit/621804215cf361f7d515be71b71e8bd84bc481d7))
    - More passing tets ([`c9ae50f`](https://github.com/fonttools/fontspector/commit/c9ae50f2cf8727b11cf88681c00deda57ecf1825))
    - More! More! More! ([`c74c661`](https://github.com/fonttools/fontspector/commit/c74c66100b01403296c5843bb040cec58548b0a6))
    - Moah tests! ([`a4e1941`](https://github.com/fonttools/fontspector/commit/a4e1941d95944aefc0dc591b3a78e3e94a54e5f6))
    - Choose how we fail for assert_all_the_same ([`f219a34`](https://github.com/fonttools/fontspector/commit/f219a3494453e052b9da509edbb63ba1bf4f7dc4))
    - More tests ([`f4844a6`](https://github.com/fonttools/fontspector/commit/f4844a6723602657429abd1b3aa8fd2af5cf7737))
    - Bump read/write/skrifa versions, dump font-types, deal with fallout ([`d2fd7e4`](https://github.com/fonttools/fontspector/commit/d2fd7e4be7f70b014776c6a56ec035b5156692c0))
    - Make the tests pass ([`e80c95d`](https://github.com/fonttools/fontspector/commit/e80c95ddcaaea959e33e4664cdb423aa110904f6))
    - Add monospace check ([`6fa5520`](https://github.com/fonttools/fontspector/commit/6fa552004580b1ac1dd9822645790d08dfc5b6fe))
    - Improve glyph name API - move unwraps into API lib ([`2a094be`](https://github.com/fonttools/fontspector/commit/2a094bea6bbe22e15320c521aebbe493f3bb4c3c))
    - Use read-fonts' glyph class constants ([`3c41053`](https://github.com/fonttools/fontspector/commit/3c41053289a71d555710a66acc7cfc61cc2402ab))
    - Add --full-lists ([`8e1ae0b`](https://github.com/fonttools/fontspector/commit/8e1ae0b994b7b050c12245b32116d561554d9523))
    - Run code-tests in CI ([`ca20b6f`](https://github.com/fonttools/fontspector/commit/ca20b6fcaaaef95ad17d1224aa7f758757330ed2))
    - Remove unused leftover code ([`40af1bf`](https://github.com/fonttools/fontspector/commit/40af1bffbf22d17fcdbad5707bc45752b01ac277))
    - More alignment between checks and tests ([`523ad07`](https://github.com/fonttools/fontspector/commit/523ad0775d2f95306aa25bf96a14ef5e2acebc5a))
    - Align check with tests ([`338a433`](https://github.com/fonttools/fontspector/commit/338a43366003ef8928159cd5242a511a6e8daf12))
    - Pass a little more ([`b92af1d`](https://github.com/fonttools/fontspector/commit/b92af1d6d37648fa48d7506312bf70d6fc286a05))
    - Happening in pytest now ([`2a628d2`](https://github.com/fonttools/fontspector/commit/2a628d2f18d9a8abf19d3e872655f91bf04a1ef5))
    - Use fontbakery-bridge tests ([`1907f2b`](https://github.com/fonttools/fontspector/commit/1907f2b1a48cbe1f3978bc73554a127d5afd9a31))
    - Fix bugs found by Python test! ([`0955eec`](https://github.com/fonttools/fontspector/commit/0955eecad72a157be5b2c374a11ea08effcc8c42))
    - Missed ([`c5b9291`](https://github.com/fonttools/fontspector/commit/c5b929148096fafa19e0869e53021ae7c0e6f62f))
    - Postscript_name_consistency check ([`388e4bc`](https://github.com/fonttools/fontspector/commit/388e4bc0d08b6f14ad4dadbd57a0770cb34c8f59))
    - Name_postscript_vs_cff check ([`eb33242`](https://github.com/fonttools/fontspector/commit/eb33242909995d7ada66f9d57bf9998b00e3ab20))
    - Skip, don’t error, on CFF ([`e94a6c0`](https://github.com/fonttools/fontspector/commit/e94a6c0ad841ba15c7ef7ccdef9fdf71225ced29))
    - Move 'name/italic_names' to Universal profile. ([`0ce2aef`](https://github.com/fonttools/fontspector/commit/0ce2aef4e63fb53b278176bcb6516f86b6117e93))
    - Move 'name/no_copyright_on_description' to Universal profile. ([`0eaff9d`](https://github.com/fonttools/fontspector/commit/0eaff9d86043c79b29a3035722e1520fd67e6644))
    - Lack of STAT table is a skip, not an error ([`c664f31`](https://github.com/fonttools/fontspector/commit/c664f31758326c4f09b6373281ee2b76286271b9))
    - Some leftovers from universal/opentype split ([`c71f0da`](https://github.com/fonttools/fontspector/commit/c71f0da94f981a4bc69bda022ad1a2039a17f0d9))
    - Don’t overflow ([`95fd245`](https://github.com/fonttools/fontspector/commit/95fd2455cc140848e7f92f1ea3ff585e5a3c12a2))
    - Merge pull request #15 from felipesanches/issue_14 ([`57a2274`](https://github.com/fonttools/fontspector/commit/57a2274c13a2ac02292eaf60ec37f7cb63098304))
    - Split profiles Universal and OpenType ([`72550af`](https://github.com/fonttools/fontspector/commit/72550af9c9c8f9a9f4dad37a52f789290b4f6fb8))
</details>

