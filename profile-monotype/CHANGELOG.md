# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## 1.1.1 (2026-12-04)

### Chore

 - <csr-id-2eeadab1ba4bc0c10143bc325ce95055466affe0/> Bump versions for republication

### Bug Fixes

 - <csr-id-f7c2e1c232a32095c721288b738592a6a9812992/> Use defaults if a config file is not present
   * fix(opentype/family/unique_names): Use defaults if a config file is not present
   
   * fix(opentype/family/unique_names): Remove test for explicit config, now we use defaults
   
   * chore: Bump internal deps
 - <csr-id-917f3960c443d8980e95cc238a9bad189c8c54d1/> unnecessary_tables status codes and unified config
   * fix(monotype/unnecessary_tables): split status codes and unified config (#44)
 - <csr-id-86d284da17a5940db330c88ccbce60ade4a83e47/> apply reserved keyword rules for name IDs 1 and 2
 - <csr-id-25b7e186c85153a23626896038ff5cfbdb353e97/> rename STAT check to elided_fallback_name
   Drop redundant table_ prefix now that the check lives under STAT/.
   Check ID becomes monotype/STAT/elided_fallback_name.
   
   Closes Monotype/fontspector#46

### Refactor

 - <csr-id-e1a1e21729f5fb7fc0363e7ee2be87ada81e7a84/> align check folders and IDs with profile-opentype
   Group Monotype checks under table-oriented submodules (cmap, name, STAT, OS2)
   so check IDs mirror module paths. Flat sfnt roster checks stay at monotype root.
   
   Closes Monotype/fontspector#45

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 6 commits contributed to the release over the course of 2 calendar days.
 - 4 days passed between releases.
 - 6 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 7 unique issues were worked on: [#1066](https://github.com/fonttools/fontspector/issues/1066), [#1067](https://github.com/fonttools/fontspector/issues/1067), [#1068](https://github.com/fonttools/fontspector/issues/1068), [#1069](https://github.com/fonttools/fontspector/issues/1069), [#1070](https://github.com/fonttools/fontspector/issues/1070), [#44](https://github.com/fonttools/fontspector/issues/44), [#47](https://github.com/fonttools/fontspector/issues/47)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#1066](https://github.com/fonttools/fontspector/issues/1066)**
    - Align check folders and IDs with profile-opentype ([`e1a1e21`](https://github.com/fonttools/fontspector/commit/e1a1e21729f5fb7fc0363e7ee2be87ada81e7a84))
 * **[#1067](https://github.com/fonttools/fontspector/issues/1067)**
    - Rename STAT check to elided_fallback_name ([`25b7e18`](https://github.com/fonttools/fontspector/commit/25b7e186c85153a23626896038ff5cfbdb353e97))
 * **[#1068](https://github.com/fonttools/fontspector/issues/1068)**
    - Apply reserved keyword rules for name IDs 1 and 2 ([`86d284d`](https://github.com/fonttools/fontspector/commit/86d284da17a5940db330c88ccbce60ade4a83e47))
 * **[#1069](https://github.com/fonttools/fontspector/issues/1069)**
    - Unnecessary_tables status codes and unified config ([`917f396`](https://github.com/fonttools/fontspector/commit/917f3960c443d8980e95cc238a9bad189c8c54d1))
 * **[#1070](https://github.com/fonttools/fontspector/issues/1070)**
    - Use defaults if a config file is not present ([`f7c2e1c`](https://github.com/fonttools/fontspector/commit/f7c2e1c232a32095c721288b738592a6a9812992))
 * **[#44](https://github.com/fonttools/fontspector/issues/44)**
    - Unnecessary_tables status codes and unified config ([`917f396`](https://github.com/fonttools/fontspector/commit/917f3960c443d8980e95cc238a9bad189c8c54d1))
 * **[#47](https://github.com/fonttools/fontspector/issues/47)**
    - Apply reserved keyword rules for name IDs 1 and 2 ([`86d284d`](https://github.com/fonttools/fontspector/commit/86d284da17a5940db330c88ccbce60ade4a83e47))
 * **Uncategorized**
    - Bump versions for republication ([`2eeadab`](https://github.com/fonttools/fontspector/commit/2eeadab1ba4bc0c10143bc325ce95055466affe0))
</details>

## 1.1.0 (2026-11-30)

### Test

 - <csr-id-e63dd977862cac7b0b673f7e7ebbc04ab00ae272/> extend unittest
   * test(universal/valid_glyphnames): extend unittest
   
   * test(test_various_glyphnames): add "zero.tnum" as valid name
   
   * test(test_various_glyphnames): glyph name which exceeds the limit of 63 chars
   
   * test(valid_glyphnames): add failing test
   
   * test(valid_glyphnames): extend test_various_glyphnames_adobe
   
   * test(valid_glyphnames): add failing test for names including hyphens
   
   * refactor(valid_glyphnames): allow special characters via config
   
   * fix(valid_glyphnames): formatting
   
   * test(valid_glyphnames): add unittest with config for ALLOWED_SPECIAL_CHARS
   
   * refactor(monotype): use config ALLOWED_SPECIAL_CHARS for valid_glyphnames
   
   * refactor(monotype): remove unused imports
   
   ---------

### Other

 - <csr-id-b9d166025fd5d30f46b79a36875428cf2b3c267b/> Fix release infrastructure
   * chore: Update *everyone*'s latest Cargo.toml versions
   
   * ci: Fix release infrastructure
 - <csr-id-cdc0cbf26c2842f6686f95aa466941b6c9a71c26/> Release fontspector-profile-monotype v1.1.0
 - <csr-id-0ad68fae2f8d29f2d106ba7ed6e77173f690d7f5/> Release fontspector-profile-monotype v1.1.0
 - <csr-id-69e30ff7dab640c64c3708df6550dd4460d948a5/> Release fontspector-profile-microsoft v0.1.0, fontspector-profile-monotype v1.1.0
 - <csr-id-7696b158059c37d7f4b1f24df9813a1c45ae65f7/> Release fontspector-profile-googlefonts v1.10.3, fontspector-profile-opentype v1.9.1, fontspector-profile-universal v1.10.2, fontspector-hotfix v0.8.1, fontspector-profile-fontwerk v1.3.6, fontspector-profile-iso15008 v1.0.10, fontspector-profile-microsoft v0.1.2, fontspector-profile-monotype v1.1.0, fontspector-profile-silfonts v1.0.1, fontspector v1.9.2

### Chore

 - <csr-id-a9ce32aeb48256085710f8394834f7b69fb53bf7/> Thanks clippy
 - <csr-id-72c96f7ba104074edfb9f5e52a682faaa13cd1bd/> Hide sourcefixes behind feature to slim deps
   * chore: Lint fixups
   
   * chore: Hide sourcefixes behind feature to slim deps
   
   * chore: Work under unification

### New Features

 - ensure STAT axis value names are unique (`monotype/STAT_axis_value_names`);
   FAIL when more than one non-elidable shares a name (regardless of elidable
   duplicates), WARN when duplicates exist with at most one non-elidable;
   exclude format 3 when a matching format 2 shares axis/value/nameID
 - assert OS/2.fsSelection italic/bold against name-table subfamily
   (`monotype/fsselection_subfamily`)
 - detect misspelled / near-canonical sfnt table tags (`monotype/wrong_table_tags`)
 - <csr-id-74567865f188d27a10dd9fae239b112266d68437/> Is name ID 1 free of the reserved keywords?
   * fix(PlatformSelector): make it cloneable
   
   * feat: create new monotype check 'style_in_family_name'
   
   * test(monotype/style_in_family_name): extend unittest with keyword 'Regular' in name ID 1+2
   
   * fix(monotype/style_in_family_name): add 'Regular' to reserved style names
   
   * fix(monotype/style_in_family_name): title description
   
   * refactor(monotype/style_in_family_name): make Lint happy
   
   ---------
 - <csr-id-065698a426c3e767ab4305b20e271b056da5fc5b/> add "monotype/widthclass"
   * feat(monotype): add "monotype/widthclass"
   
   * refactor(monotype/widthclass): formatting
   
   * fix(monotype/widthclass): fix failing unittest
   
   * test(test_widthclass): remove duplicate
   
   * refactor(monotype/widthclass): use two separate codes
   
   * test(monotype/widthclass): add family names
   
   * test(monotype/widthclass): extend (failing) test cases
   
   width name in family name (this happens)
   
   * refactor(monotype/widthclass): use full name instead of subfamily (only)
   
   * test(monotype/widthclass): add Monotype specific width names
   
   * refactor(monotype/widthclass): add Monotype specific width names
   
   * test(monotype/widthclass): add edge cases to unittests
   
   * test(monotype/widthclass): add more edge cases to unittests
   
   * refactor(monotype/widthclass): update report strings
   
   * refactor(monotype/widthclass): more consistent variable name
   
   * refactor(monotype/widthclass): formatting
   
   * feat(monotype/widthclass): add config for preferred width class names
   
   * feat(monotype/widthclass): add more width names
   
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
 - <csr-id-811b49ea88e5c972f64ed46dd9f78b5c970c5d44/> add microsoft/office_ribz_req
   * feat(monotype): add microsoft/office_ribz_req
   
   * fix(monotype): add missing profile-microsoft
   
   ---------
 - <csr-id-643f0ac04d2cd63f0078963d87b84b46723946a7/> check if all fvar axes are present in STAT
   * feat(monotype): add microsoft::STAT_table_eliding_bit to monotype checks
   
   * feat(universal/fvar_stat_axes): new test to check if all var axes are present in STAT
   
   ---------
 - <csr-id-1c19d5a1b938705400278788a1c9423faa035020/> new check for cmap encoding records
   * feat(): first (empty) implementation of new check 'monotype/cmap_subtables'
   
   * feat(monotype/cmap_encoding_records): implement first draft
 - <csr-id-3ae64e1f9bc0afc5d92d04f69c230b143cfb22b6/> add monotype specific check for weight classes
   * feat(monotype/weightclass): add monotype specific check for weight classes
   
   * test(monotype/weightclass): extend with example 'UltraBold' = 800 -> fail
   
   * refactor(monotype/weightclass): Update check texts
   
   ---------
 - <csr-id-ebccc3d4cdae3a7572d0a7b586db4fd1ac267027/> add first draft of a check
   * feat(monotype/vertical_metrics_sane): add first draft of a test
   
   * feat(monotype): use microsoft/vertical_metrics
   
   * fix(monotype/vertical_metrics_sane): win ascent and descent cannot be a negativ value –> check == 0
   
   ---------
 - <csr-id-9f87c1473922a2d90ec04e989983c9a215b19d4e/> report unnecessary font tables
   * feat(monotype/unnecessary_tables): add first draft of new check for unnecessary tables
   
   * refactor(monotype/unnecessary_tables): find solution for TSI.|MT..|ASC.|edt.|ABA.
   
   * docs: design for configurable monotype/unnecessary_tables lists
 - <csr-id-22cbf589a061f1ad6864c8bb6ebc8332b571f827/> require format-4 cmap for BMP-only fonts
   * feat(monotype/bmp_has_cmap_format4_subtable): require format-4 cmap for BMP-only fonts
 - <csr-id-9b46f06de3d120aef2df34944e772054225adb10/> wire microsoft check into Monotype profile
 - <csr-id-dff27f201092c6d6d0f8359938f19c4f9cd7b26f/> parse unique_name_ids and unique_name_id_pairs from config
 - <csr-id-5b1dbbe234b8c7e1fb509ca39a98af8dc9c76ccb/> detect misspelled standard sfnt table tags
   * feat(monotype/wrong_table_tags): detect misspelled standard sfnt table tags (#39)
 - <csr-id-f5c423952125f5322b83a48e5017768867438cae/> assert fsSelection italic/bold vs subfamily
   * feat(monotype/fsselection_subfamily): assert fsSelection italic/bold vs subfamily (#41)
 - <csr-id-f61e67b10dd719000baeafd5f9c50a62bfbc8ca2/> ensure STAT axis value names are unique
   * feat(monotype/STAT_axis_value_names): ensure STAT axis value names are unique (#37)
   
   * fix(monotype/STAT_axis_value_names): use Jira status code duplicate-stat-axis-value-name (#37)
   
   * style(monotype/STAT_axis_value_names): rustfmt match expression (#37)
   
   * feat(monotype/STAT_axis_value_names): WARN elidable name duplicates, FAIL otherwise (#37)
   
   Split STAT axis value name counts by ELIDABLE_AXIS_VALUE_NAME so pure non-elidable collisions stay FAIL while any elidable involvement reports WARN.
 - <csr-id-4bf03dd42540179942782dacd8b76f3be72c9c47/> compare fvar and STAT axis names
   * feat(monotype/fvar_STAT_axis_names): compare fvar and STAT axis names (#36)
   
   * style(monotype): allow non-snake_case module names in check mod.rs
 - <csr-id-17e4f9a3df1b9e41d6b3b468c0b334315b107a74/> resolve and match name ID 2
   * test(monotype/STAT_elided_fallback_nameid): add failing pass scaffold (#35)

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 25 commits contributed to the release over the course of 41 calendar days.
 - 73 days passed between releases.
 - 25 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 27 unique issues were worked on: [#1000](https://github.com/fonttools/fontspector/issues/1000), [#1029](https://github.com/fonttools/fontspector/issues/1029), [#1031](https://github.com/fonttools/fontspector/issues/1031), [#1034](https://github.com/fonttools/fontspector/issues/1034), [#1035](https://github.com/fonttools/fontspector/issues/1035), [#1038](https://github.com/fonttools/fontspector/issues/1038), [#1040](https://github.com/fonttools/fontspector/issues/1040), [#1041](https://github.com/fonttools/fontspector/issues/1041), [#1042](https://github.com/fonttools/fontspector/issues/1042), [#1044](https://github.com/fonttools/fontspector/issues/1044), [#1058](https://github.com/fonttools/fontspector/issues/1058), [#27](https://github.com/fonttools/fontspector/issues/27), [#34](https://github.com/fonttools/fontspector/issues/34), [#36](https://github.com/fonttools/fontspector/issues/36), [#37](https://github.com/fonttools/fontspector/issues/37), [#39](https://github.com/fonttools/fontspector/issues/39), [#41](https://github.com/fonttools/fontspector/issues/41), [#904](https://github.com/fonttools/fontspector/issues/904), [#921](https://github.com/fonttools/fontspector/issues/921), [#923](https://github.com/fonttools/fontspector/issues/923), [#934](https://github.com/fonttools/fontspector/issues/934), [#948](https://github.com/fonttools/fontspector/issues/948), [#951](https://github.com/fonttools/fontspector/issues/951), [#961](https://github.com/fonttools/fontspector/issues/961), [#962](https://github.com/fonttools/fontspector/issues/962), [#975](https://github.com/fonttools/fontspector/issues/975), [#986](https://github.com/fonttools/fontspector/issues/986)

### Thanks Clippy

<csr-read-only-do-not-edit/>

[Clippy](https://github.com/rust-lang/rust-clippy) helped 1 time to make code idiomatic. 

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#1000](https://github.com/fonttools/fontspector/issues/1000)**
    - Hide sourcefixes behind feature to slim deps ([`72c96f7`](https://github.com/fonttools/fontspector/commit/72c96f7ba104074edfb9f5e52a682faaa13cd1bd))
 * **[#1029](https://github.com/fonttools/fontspector/issues/1029)**
    - Require format-4 cmap for BMP-only fonts ([`22cbf58`](https://github.com/fonttools/fontspector/commit/22cbf589a061f1ad6864c8bb6ebc8332b571f827))
 * **[#1031](https://github.com/fonttools/fontspector/issues/1031)**
    - Thanks clippy ([`a9ce32a`](https://github.com/fonttools/fontspector/commit/a9ce32aeb48256085710f8394834f7b69fb53bf7))
 * **[#1034](https://github.com/fonttools/fontspector/issues/1034)**
    - Wire microsoft check into Monotype profile ([`9b46f06`](https://github.com/fonttools/fontspector/commit/9b46f06de3d120aef2df34944e772054225adb10))
 * **[#1035](https://github.com/fonttools/fontspector/issues/1035)**
    - Resolve and match name ID 2 ([`17e4f9a`](https://github.com/fonttools/fontspector/commit/17e4f9a3df1b9e41d6b3b468c0b334315b107a74))
 * **[#1038](https://github.com/fonttools/fontspector/issues/1038)**
    - Compare fvar and STAT axis names ([`4bf03dd`](https://github.com/fonttools/fontspector/commit/4bf03dd42540179942782dacd8b76f3be72c9c47))
 * **[#1040](https://github.com/fonttools/fontspector/issues/1040)**
    - Ensure STAT axis value names are unique ([`f61e67b`](https://github.com/fonttools/fontspector/commit/f61e67b10dd719000baeafd5f9c50a62bfbc8ca2))
 * **[#1041](https://github.com/fonttools/fontspector/issues/1041)**
    - Detect misspelled standard sfnt table tags ([`5b1dbbe`](https://github.com/fonttools/fontspector/commit/5b1dbbe234b8c7e1fb509ca39a98af8dc9c76ccb))
 * **[#1042](https://github.com/fonttools/fontspector/issues/1042)**
    - Assert fsSelection italic/bold vs subfamily ([`f5c4239`](https://github.com/fonttools/fontspector/commit/f5c423952125f5322b83a48e5017768867438cae))
 * **[#1044](https://github.com/fonttools/fontspector/issues/1044)**
    - Parse unique_name_ids and unique_name_id_pairs from config ([`dff27f2`](https://github.com/fonttools/fontspector/commit/dff27f201092c6d6d0f8359938f19c4f9cd7b26f))
 * **[#1058](https://github.com/fonttools/fontspector/issues/1058)**
    - Fix release infrastructure ([`b9d1660`](https://github.com/fonttools/fontspector/commit/b9d166025fd5d30f46b79a36875428cf2b3c267b))
 * **[#27](https://github.com/fonttools/fontspector/issues/27)**
    - Parse unique_name_ids and unique_name_id_pairs from config ([`dff27f2`](https://github.com/fonttools/fontspector/commit/dff27f201092c6d6d0f8359938f19c4f9cd7b26f))
 * **[#34](https://github.com/fonttools/fontspector/issues/34)**
    - Wire microsoft check into Monotype profile ([`9b46f06`](https://github.com/fonttools/fontspector/commit/9b46f06de3d120aef2df34944e772054225adb10))
 * **[#36](https://github.com/fonttools/fontspector/issues/36)**
    - Compare fvar and STAT axis names ([`4bf03dd`](https://github.com/fonttools/fontspector/commit/4bf03dd42540179942782dacd8b76f3be72c9c47))
 * **[#37](https://github.com/fonttools/fontspector/issues/37)**
    - Ensure STAT axis value names are unique ([`f61e67b`](https://github.com/fonttools/fontspector/commit/f61e67b10dd719000baeafd5f9c50a62bfbc8ca2))
 * **[#39](https://github.com/fonttools/fontspector/issues/39)**
    - Detect misspelled standard sfnt table tags ([`5b1dbbe`](https://github.com/fonttools/fontspector/commit/5b1dbbe234b8c7e1fb509ca39a98af8dc9c76ccb))
 * **[#41](https://github.com/fonttools/fontspector/issues/41)**
    - Assert fsSelection italic/bold vs subfamily ([`f5c4239`](https://github.com/fonttools/fontspector/commit/f5c423952125f5322b83a48e5017768867438cae))
 * **[#904](https://github.com/fonttools/fontspector/issues/904)**
    - Add "monotype/widthclass" ([`065698a`](https://github.com/fonttools/fontspector/commit/065698a426c3e767ab4305b20e271b056da5fc5b))
 * **[#921](https://github.com/fonttools/fontspector/issues/921)**
    - Add monotype specific check for weight classes ([`3ae64e1`](https://github.com/fonttools/fontspector/commit/3ae64e1f9bc0afc5d92d04f69c230b143cfb22b6))
 * **[#923](https://github.com/fonttools/fontspector/issues/923)**
    - Add first draft of a check ([`ebccc3d`](https://github.com/fonttools/fontspector/commit/ebccc3d4cdae3a7572d0a7b586db4fd1ac267027))
 * **[#934](https://github.com/fonttools/fontspector/issues/934)**
    - Specific name IDs must be unique in a font family ([`0a51f17`](https://github.com/fonttools/fontspector/commit/0a51f17d1a7edd2b6ddf6767b1d8c5ab107efba8))
 * **[#948](https://github.com/fonttools/fontspector/issues/948)**
    - Is name ID 1 free of the reserved keywords? ([`7456786`](https://github.com/fonttools/fontspector/commit/74567865f188d27a10dd9fae239b112266d68437))
 * **[#951](https://github.com/fonttools/fontspector/issues/951)**
    - New check for cmap encoding records ([`1c19d5a`](https://github.com/fonttools/fontspector/commit/1c19d5a1b938705400278788a1c9423faa035020))
 * **[#961](https://github.com/fonttools/fontspector/issues/961)**
    - Extend unittest ([`e63dd97`](https://github.com/fonttools/fontspector/commit/e63dd977862cac7b0b673f7e7ebbc04ab00ae272))
 * **[#962](https://github.com/fonttools/fontspector/issues/962)**
    - Report unnecessary font tables ([`9f87c14`](https://github.com/fonttools/fontspector/commit/9f87c1473922a2d90ec04e989983c9a215b19d4e))
 * **[#975](https://github.com/fonttools/fontspector/issues/975)**
    - Add microsoft/office_ribz_req ([`811b49e`](https://github.com/fonttools/fontspector/commit/811b49ea88e5c972f64ed46dd9f78b5c970c5d44))
 * **[#986](https://github.com/fonttools/fontspector/issues/986)**
    - Check if all fvar axes are present in STAT ([`643f0ac`](https://github.com/fonttools/fontspector/commit/643f0ac04d2cd63f0078963d87b84b46723946a7))
 * **Uncategorized**
    - Release fontspector-profile-googlefonts v1.10.3, fontspector-profile-opentype v1.9.1, fontspector-profile-universal v1.10.2, fontspector-hotfix v0.8.1, fontspector-profile-fontwerk v1.3.6, fontspector-profile-iso15008 v1.0.10, fontspector-profile-microsoft v0.1.2, fontspector-profile-monotype v1.1.0, fontspector-profile-silfonts v1.0.1, fontspector v1.9.2 ([`7696b15`](https://github.com/fonttools/fontspector/commit/7696b158059c37d7f4b1f24df9813a1c45ae65f7))
    - Release fontspector-profile-monotype v1.1.0 ([`cdc0cbf`](https://github.com/fonttools/fontspector/commit/cdc0cbf26c2842f6686f95aa466941b6c9a71c26))
    - Release fontspector-profile-monotype v1.1.0 ([`0ad68fa`](https://github.com/fonttools/fontspector/commit/0ad68fae2f8d29f2d106ba7ed6e77173f690d7f5))
    - Release fontspector-profile-microsoft v0.1.0, fontspector-profile-monotype v1.1.0 ([`69e30ff`](https://github.com/fonttools/fontspector/commit/69e30ff7dab640c64c3708df6550dd4460d948a5))
</details>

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

