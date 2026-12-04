# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## v1.10.3 (2026-12-04)

### Chore

 - <csr-id-2eeadab1ba4bc0c10143bc325ce95055466affe0/> Bump versions for republication

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 1 commit contributed to the release.
 - 4 days passed between releases.
 - 1 commit was understood as [conventional](https://www.conventionalcommits.org).
 - 0 issues like '(#ID)' were seen in commit messages

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **Uncategorized**
    - Bump versions for republication ([`2eeadab`](https://github.com/fonttools/fontspector/commit/2eeadab1ba4bc0c10143bc325ce95055466affe0))
</details>

## v1.10.2 (2026-11-30)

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

## v1.10.1 (2026-11-30)

### Other

 - <csr-id-0a861f58d8e6b6f1c74f138a5efb3950d5be55ab/> Release fontspector-profile-universal v1.10.1

### Chore

 - <csr-id-c0a50f23b3e61f2d49c330e825c35c43b98f0886/> Rework dependencies for new read-fonts API
   * chore: Git deps be gone
   
   * chore: Update fontations deps
   
   * chore: Update opentype profile to new fontations API
   
   * chore: Adapt everything to new API
   
   * chore: Another easy unification
   
   * chore: fontc dep update fallout
 - <csr-id-4ab590434dde4c5e3e26e6b6bda16d3ba95024b1/> Typo: characterss instead of characters

### Bug Fixes

 - <csr-id-1c1aa91d57828e0d3ecc86d57e74670aabf06e7b/> prefer English name IDs 1 and 2
   * fix(name/italic_names): prefer English name IDs 1 and 2
   
   * fix(name/italic_names): prefer English name IDs also for 16 and 17
 - <csr-id-5562435ae0d73720ae3a4ddcfdcc3a1e3e0747a5/> iterate stored post/CFF names; fix empty-name early exit
   * fix(valid_glyphnames): validate non-CID CFF names; skip CFF2 and CID-keyed CFF
   
   Align post 3.0 skip with TrueType-only; CFF v1 with post 3 uses CFF charset names per OpenType spec.
 - <csr-id-3a26af6c83923c6d3c3482f55c6415ba348a2c78/> Quote invalid glyph names in failure message

### Test

 - <csr-id-41384ac69e6645bf485fe3bc17fda78b543d97b3/> Port remaining tests to Rust
   * test: Port more tests to Rust
   
   * ci: Remove Python test suite

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 7 commits contributed to the release over the course of 17 calendar days.
 - 20 days passed between releases.
 - 7 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 6 unique issues were worked on: [#1028](https://github.com/fonttools/fontspector/issues/1028), [#1030](https://github.com/fonttools/fontspector/issues/1030), [#1032](https://github.com/fonttools/fontspector/issues/1032), [#1036](https://github.com/fonttools/fontspector/issues/1036), [#1045](https://github.com/fonttools/fontspector/issues/1045), [#1052](https://github.com/fonttools/fontspector/issues/1052)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#1028](https://github.com/fonttools/fontspector/issues/1028)**
    - Quote invalid glyph names in failure message ([`3a26af6`](https://github.com/fonttools/fontspector/commit/3a26af6c83923c6d3c3482f55c6415ba348a2c78))
 * **[#1030](https://github.com/fonttools/fontspector/issues/1030)**
    - Typo: characterss instead of characters ([`4ab5904`](https://github.com/fonttools/fontspector/commit/4ab590434dde4c5e3e26e6b6bda16d3ba95024b1))
 * **[#1032](https://github.com/fonttools/fontspector/issues/1032)**
    - Iterate stored post/CFF names; fix empty-name early exit ([`5562435`](https://github.com/fonttools/fontspector/commit/5562435ae0d73720ae3a4ddcfdcc3a1e3e0747a5))
 * **[#1036](https://github.com/fonttools/fontspector/issues/1036)**
    - Rework dependencies for new read-fonts API ([`c0a50f2`](https://github.com/fonttools/fontspector/commit/c0a50f23b3e61f2d49c330e825c35c43b98f0886))
 * **[#1045](https://github.com/fonttools/fontspector/issues/1045)**
    - Prefer English name IDs 1 and 2 ([`1c1aa91`](https://github.com/fonttools/fontspector/commit/1c1aa91d57828e0d3ecc86d57e74670aabf06e7b))
 * **[#1052](https://github.com/fonttools/fontspector/issues/1052)**
    - Port remaining tests to Rust ([`41384ac`](https://github.com/fonttools/fontspector/commit/41384ac69e6645bf485fe3bc17fda78b543d97b3))
 * **Uncategorized**
    - Release fontspector-profile-universal v1.10.1 ([`0a861f5`](https://github.com/fonttools/fontspector/commit/0a861f58d8e6b6f1c74f138a5efb3950d5be55ab))
</details>

## v1.10.0 (2026-11-10)

### Other

 - <csr-id-d7fc773a045b890a0286e83aa4024fba8cbc1afc/> Release fontspector-profile-universal v1.10.0

### Chore

 - <csr-id-72c96f7ba104074edfb9f5e52a682faaa13cd1bd/> Hide sourcefixes behind feature to slim deps
   * chore: Lint fixups
   
   * chore: Hide sourcefixes behind feature to slim deps
   
   * chore: Work under unification

### New Features

 - <csr-id-ddf00d5a998eee7237c055482b0d99345e5bc33d/> adding a new test for checking repeating characters
   * feature(name/repeating_characters): adding a new test for checking repeating characters
   
   * refactor(name/trailing_spaces): disable check for double spaces
   
   because covered by name/repeating_characters
   
   * refactor(name/repeating_characters): make lint happy, fix: error: redundant closure
   
   * refactor(name/trailing_spaces): remove commented out code
   
   * fix(name/repeating_characters): add_and_register_check in lib.rs
   
   * test(name/repeating_characters): add failing test for name IDs above 255
   
   * fix(name/repeating_characters): check all name IDs of a font + add name_ids_to_be_skipped
   
   ---------
 - <csr-id-643f0ac04d2cd63f0078963d87b84b46723946a7/> check if all fvar axes are present in STAT
   * feat(monotype): add microsoft::STAT_table_eliding_bit to monotype checks
   
   * feat(universal/fvar_stat_axes): new test to check if all var axes are present in STAT
   
   ---------
 - <csr-id-0c0a9f28bed362f9aba5be45bb5d755837cabc4d/> a sanity check for the .notdef glyph
   * feat(universal/notdef): a sanity check for the .notdef glyph
   
   * refactor(universal/mandatory_glyphs): improve .notdef check
   
   * refactor(test_check_mandatory_glyphs): replace Nunito-Regular.ttf with Montserrat-Black.ttf
   
   because Nunito-Regular.ttf has a notdef with GlyphsApp branding
   
   * refactor(mandatory_glyphs): improve message for notdef-too-many-contours
   
   ---------
 - <csr-id-c4d85c8714b339c96482b30e677a0c711d71a681/> Add overlaps bit test/fix
   * feat(universal): Add overlaps bit test/fix
   
   * fix: Also set on composites
   
   * chore: Ricky plays golf

### Bug Fixes

 - <csr-id-6dfa585dfc04078f8bd96a5be6d6c43d8bf32a25/> skip unsupported name encodings in family uniqueness check
   * Skip unsupported name encodings in family uniqueness check.
   
   Add supported_name_entry_encoding via fontations Encoding::new so the check ignores platform/encoding pairs we cannot decode.
 - <csr-id-fb504197ddda9f25966101519d7c21b357c0c4a4/> Count characters not bytes
 - <csr-id-25b43ccc5bac758a2d74d0797bd79b3607614961/> measure outlines across the designnspace
   * fix(family/win_ascent_and_descent): measure outlines across the designspace
   
   The check compared usWinAscent/usWinDescent against head.yMin/yMax,
   which only describe the default master. Variable fonts can grow taller
   or deeper at other locations and still pass, then clip on Windows.
   
   Draw every glyph at the default location and at the peak of each of
   its gvar tuples, and use those outline extremes instead. Fail messages
   now name the glyph and axis location that set the extreme.
   
   * refactor(checkapi): make denormalize_location a TestFont method
   
   Review feedback: the helper belongs on TestFont in fontspector-checkapi
   rather than in its own module in profile-universal.
 - <csr-id-fda2a42d5791b570cd4e21fa1dc605f3185275d7/> if TrueType outlines, loca is required
   * test(required_tables): modify unittests so that loca is not optional, but required
   
   * fix(required_tables): if TrueType outlines, loca is required
   
   ---------

### Test

 - <csr-id-99aa644d87c1e6c8528f3faa66c9baf7beab6aa2/> Port more tests to Rust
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
 - <csr-id-6f2787314b319364655455accdb252814b56b139/> add unittests
   * test(cmap/format_12): add first draft of unittests
   
   * test(cmap/format_12): add test_cmap_format_12_pass
   
   * test(cmap/format_12): add failing unittest with pointless cmap subtable format 12
   
   * fix(cmap/format_12): add missing return_result(problems)
   
   * test(cmap/format_12): add test_cmap_format_12_warn
   
   ---------

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 13 commits contributed to the release over the course of 29 calendar days.
 - 32 days passed between releases.
 - 13 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 12 unique issues were worked on: [#1000](https://github.com/fonttools/fontspector/issues/1000), [#1013](https://github.com/fonttools/fontspector/issues/1013), [#950](https://github.com/fonttools/fontspector/issues/950), [#952](https://github.com/fonttools/fontspector/issues/952), [#958](https://github.com/fonttools/fontspector/issues/958), [#959](https://github.com/fonttools/fontspector/issues/959), [#960](https://github.com/fonttools/fontspector/issues/960), [#961](https://github.com/fonttools/fontspector/issues/961), [#965](https://github.com/fonttools/fontspector/issues/965), [#983](https://github.com/fonttools/fontspector/issues/983), [#986](https://github.com/fonttools/fontspector/issues/986), [#998](https://github.com/fonttools/fontspector/issues/998)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#1000](https://github.com/fonttools/fontspector/issues/1000)**
    - Hide sourcefixes behind feature to slim deps ([`72c96f7`](https://github.com/fonttools/fontspector/commit/72c96f7ba104074edfb9f5e52a682faaa13cd1bd))
 * **[#1013](https://github.com/fonttools/fontspector/issues/1013)**
    - Port more tests to Rust ([`99aa644`](https://github.com/fonttools/fontspector/commit/99aa644d87c1e6c8528f3faa66c9baf7beab6aa2))
 * **[#950](https://github.com/fonttools/fontspector/issues/950)**
    - Add unittests ([`6f27873`](https://github.com/fonttools/fontspector/commit/6f2787314b319364655455accdb252814b56b139))
 * **[#952](https://github.com/fonttools/fontspector/issues/952)**
    - Measure outlines across the designnspace ([`25b43cc`](https://github.com/fonttools/fontspector/commit/25b43ccc5bac758a2d74d0797bd79b3607614961))
 * **[#958](https://github.com/fonttools/fontspector/issues/958)**
    - If TrueType outlines, loca is required ([`fda2a42`](https://github.com/fonttools/fontspector/commit/fda2a42d5791b570cd4e21fa1dc605f3185275d7))
 * **[#959](https://github.com/fonttools/fontspector/issues/959)**
    - Adding a new test for checking repeating characters ([`ddf00d5`](https://github.com/fonttools/fontspector/commit/ddf00d5a998eee7237c055482b0d99345e5bc33d))
 * **[#960](https://github.com/fonttools/fontspector/issues/960)**
    - A sanity check for the .notdef glyph ([`0c0a9f2`](https://github.com/fonttools/fontspector/commit/0c0a9f28bed362f9aba5be45bb5d755837cabc4d))
 * **[#961](https://github.com/fonttools/fontspector/issues/961)**
    - Extend unittest ([`e63dd97`](https://github.com/fonttools/fontspector/commit/e63dd977862cac7b0b673f7e7ebbc04ab00ae272))
 * **[#965](https://github.com/fonttools/fontspector/issues/965)**
    - Add overlaps bit test/fix ([`c4d85c8`](https://github.com/fonttools/fontspector/commit/c4d85c8714b339c96482b30e677a0c711d71a681))
 * **[#983](https://github.com/fonttools/fontspector/issues/983)**
    - Count characters not bytes ([`fb50419`](https://github.com/fonttools/fontspector/commit/fb504197ddda9f25966101519d7c21b357c0c4a4))
 * **[#986](https://github.com/fonttools/fontspector/issues/986)**
    - Check if all fvar axes are present in STAT ([`643f0ac`](https://github.com/fonttools/fontspector/commit/643f0ac04d2cd63f0078963d87b84b46723946a7))
 * **[#998](https://github.com/fonttools/fontspector/issues/998)**
    - Skip unsupported name encodings in family uniqueness check ([`6dfa585`](https://github.com/fonttools/fontspector/commit/6dfa585dfc04078f8bd96a5be6d6c43d8bf32a25))
 * **Uncategorized**
    - Release fontspector-profile-universal v1.10.0 ([`d7fc773`](https://github.com/fonttools/fontspector/commit/d7fc773a045b890a0286e83aa4024fba8cbc1afc))
</details>

## v1.9.0 (2026-10-09)

### Other

 - <csr-id-9fd6c041bb0acd9ddd95744f3cdbc898f8dff8ec/> Release fontspector-profile-universal v1.9.0

### New Features

 - <csr-id-5ac424de337de94d8f09835b3dc2cf41223a7a5b/> Source fixing
   * feat: WIP source fixing infrastructure
   
   * chore: Better arg parsing
   
   * chore: CLI reporting fixes for source fixes
   
   * chore: typo
   
   * chore: More error handling, save a designspace file
   
   * feat(googlefonts/use_typo_metrics): Source-fix UFOs
   
   * chore: Don't try fixing directories
   
   * feat(soft_hyphen): Source fix
   
   * chore: Use git not local path
   
   * chore: Utility functions for source fixes
   
   * feat(linegaps): Source fix
   
   * chore(cli): Fontbakery users like uppercase names for -L
   
   * chore: Make attrs conditional
   
   * chore(cli): Add fix info to list checks output
   
   * feat(valid_glyphnames): Source fix
   
   * chore: Regenerate Cargo.lock
   
   * chore: This was never true
   
   * feat: Use interactive loop for source fixes too
   
   * chore: Thanks clippy
   
   * feat: Pipe results back into source fixes
   
   * chore: Make source map warning more prominent
   
   * feat(mandatory_glyphs): Sourcefix .notdef
   
   * feat(unreachable_glyphs): Sourcefix unreachable glyphs
   
   * chore: Thanks clippy
   
   * feat(line_breaks): Sourcefix line breaks in name table entries
   
   * feat(name/trailing_spaces): Sourcefix trailling spaces
   
   * chore: Source hygiene
   
   * feat(whitespace_widths): Sourcefix whitespace widths

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 2 commits contributed to the release over the course of 2 calendar days.
 - 9 days passed between releases.
 - 2 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 1 unique issue was worked on: [#315](https://github.com/fonttools/fontspector/issues/315)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#315](https://github.com/fonttools/fontspector/issues/315)**
    - Source fixing ([`5ac424d`](https://github.com/fonttools/fontspector/commit/5ac424de337de94d8f09835b3dc2cf41223a7a5b))
 * **Uncategorized**
    - Release fontspector-profile-universal v1.9.0 ([`9fd6c04`](https://github.com/fonttools/fontspector/commit/9fd6c041bb0acd9ddd95744f3cdbc898f8dff8ec))
</details>

## v1.8.7 (2026-09-30)

### Chore

 - <csr-id-aa18529b5dea6a8fd9ad161e44c075666aba8c8f/> Stronger gating on freetype check
   * chore(universal): Stronger gating on freetype check
   
   * ci: Check hotfi builds

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 2 commits contributed to the release.
 - 1 commit was understood as [conventional](https://www.conventionalcommits.org).
 - 1 unique issue was worked on: [#941](https://github.com/fonttools/fontspector/issues/941)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#941](https://github.com/fonttools/fontspector/issues/941)**
    - Stronger gating on freetype check ([`aa18529`](https://github.com/fonttools/fontspector/commit/aa18529b5dea6a8fd9ad161e44c075666aba8c8f))
 * **Uncategorized**
    - Release fontspector-profile-universal v1.8.7 ([`a39c361`](https://github.com/fonttools/fontspector/commit/a39c36174132dabd638b1520ecd9e2b92c488f11))
</details>

## v1.8.6 (2026-09-30)

### Chore

 - <csr-id-3bd4ae11df7b6550a9bab2213ffc8d10600d053b/> Make freetype dependency optional

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 2 commits contributed to the release.
 - 12 days passed between releases.
 - 1 commit was understood as [conventional](https://www.conventionalcommits.org).
 - 1 unique issue was worked on: [#940](https://github.com/fonttools/fontspector/issues/940)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#940](https://github.com/fonttools/fontspector/issues/940)**
    - Make freetype dependency optional ([`3bd4ae1`](https://github.com/fonttools/fontspector/commit/3bd4ae11df7b6550a9bab2213ffc8d10600d053b))
 * **Uncategorized**
    - Release fontspector-profile-universal v1.8.6 ([`7c85abf`](https://github.com/fonttools/fontspector/commit/7c85abfec9c031076510cbc2b78497835985e786))
</details>

## v1.8.5 (2026-09-18)

### Chore

 - <csr-id-f3deb23c9db46e05f55d7249d79c4a473f1eab07/> Macros apparently need semicolons
 - <csr-id-178f989dea5ccb0a2853fe9e32f7f6b270196b67/> Minimize the crates required by the hotfix crate
   * chore: Minimize the crates required by the hotfix crate
   
   * chore: Update fontc deps
 - <csr-id-a193d56a4e4051b2f464bc59b9351a4439c023ce/> Move from dead fontations to skrifa/write_fonts
   * chore: Drop fontations dep, use skrifa/write_fonts
   
   * chore: Thanks clippy

### Bug Fixes

 - <csr-id-1b971869f0af5e628ed5733837e588e18a7d23ba/> Promote Adobe's STAT_strings to universal, move current to GF

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 5 commits contributed to the release over the course of 9 calendar days.
 - 38 days passed between releases.
 - 4 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 4 unique issues were worked on: [#898](https://github.com/fonttools/fontspector/issues/898), [#905](https://github.com/fonttools/fontspector/issues/905), [#915](https://github.com/fonttools/fontspector/issues/915), [#917](https://github.com/fonttools/fontspector/issues/917)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#898](https://github.com/fonttools/fontspector/issues/898)**
    - Move from dead fontations to skrifa/write_fonts ([`a193d56`](https://github.com/fonttools/fontspector/commit/a193d56a4e4051b2f464bc59b9351a4439c023ce))
 * **[#905](https://github.com/fonttools/fontspector/issues/905)**
    - Minimize the crates required by the hotfix crate ([`178f989`](https://github.com/fonttools/fontspector/commit/178f989dea5ccb0a2853fe9e32f7f6b270196b67))
 * **[#915](https://github.com/fonttools/fontspector/issues/915)**
    - Macros apparently need semicolons ([`f3deb23`](https://github.com/fonttools/fontspector/commit/f3deb23c9db46e05f55d7249d79c4a473f1eab07))
 * **[#917](https://github.com/fonttools/fontspector/issues/917)**
    - Promote Adobe's STAT_strings to universal, move current to GF ([`1b97186`](https://github.com/fonttools/fontspector/commit/1b971869f0af5e628ed5733837e588e18a7d23ba))
 * **Uncategorized**
    - Release fontspector-profile-universal v1.8.5 ([`d1fa740`](https://github.com/fonttools/fontspector/commit/d1fa740bb2f0425da1d894dafa379aef1ffef0b2))
</details>

## v1.8.4 (2026-08-11)

### Chore

 - <csr-id-ba4aa4052252bc103ba0742bea043c75d3f25265/> Thanks clippy

### Bug Fixes

 - <csr-id-ce4d7b63623f4ccd076dcea4888fefda55971793/> use gvar/HVAR peaks in suspicious_sidebearings

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 3 commits contributed to the release over the course of 21 calendar days.
 - 35 days passed between releases.
 - 2 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 2 unique issues were worked on: [#875](https://github.com/fonttools/fontspector/issues/875), [#880](https://github.com/fonttools/fontspector/issues/880)

### Thanks Clippy

<csr-read-only-do-not-edit/>

[Clippy](https://github.com/rust-lang/rust-clippy) helped 1 time to make code idiomatic. 

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#875](https://github.com/fonttools/fontspector/issues/875)**
    - Thanks clippy ([`ba4aa40`](https://github.com/fonttools/fontspector/commit/ba4aa4052252bc103ba0742bea043c75d3f25265))
 * **[#880](https://github.com/fonttools/fontspector/issues/880)**
    - Use gvar/HVAR peaks in suspicious_sidebearings ([`ce4d7b6`](https://github.com/fonttools/fontspector/commit/ce4d7b63623f4ccd076dcea4888fefda55971793))
 * **Uncategorized**
    - Release fontspector-profile-universal v1.8.4 ([`00e9457`](https://github.com/fonttools/fontspector/commit/00e94573b949adf7641f86b4411684235ad41bdd))
</details>

## v1.8.3 (2026-07-07)

### Bug Fixes

 - <csr-id-b6bc6561e19bca3cef1652489c3111ac8641be02/> fallback to name ID 1 when 16 is absent
   * fix(typographic_family_name): fallback to name ID 1 when 16 is absent
   
   Compilers may omit name ID 16 when it is redundant in the eyes of the
   spec (identical to name ID 1), and so this fixes false positives in a
   few families.
   
   (the upstream fix fonttools/fontbakery#5012 takes the same approach)
   
   * test(typographic_family_name): cover fallback pass, and general fail
 - <csr-id-4a76eb131b22c7f45456fcfed56280b66646046c/> wrong message, must be name ID 17 and not 16.

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 3 commits contributed to the release.
 - 11 days passed between releases.
 - 2 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 2 unique issues were worked on: [#846](https://github.com/fonttools/fontspector/issues/846), [#857](https://github.com/fonttools/fontspector/issues/857)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#846](https://github.com/fonttools/fontspector/issues/846)**
    - Wrong message, must be name ID 17 and not 16. ([`4a76eb1`](https://github.com/fonttools/fontspector/commit/4a76eb131b22c7f45456fcfed56280b66646046c))
 * **[#857](https://github.com/fonttools/fontspector/issues/857)**
    - Fallback to name ID 1 when 16 is absent ([`b6bc656`](https://github.com/fonttools/fontspector/commit/b6bc6561e19bca3cef1652489c3111ac8641be02))
 * **Uncategorized**
    - Release fontspector-profile-universal v1.8.3 ([`fafdc24`](https://github.com/fonttools/fontspector/commit/fafdc2441361ea9e346f86194b8a3c892718d91e))
</details>

## v1.8.2 (2026-06-26)

### Test

 - <csr-id-35b60e025c28d65cb2c858691bf11d001da34802/> Move more tests from Python to Rust

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 2 commits contributed to the release.
 - 30 days passed between releases.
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

## v1.8.1 (2026-05-27)

### Bug Fixes

 - <csr-id-f71f89d30d9a0ed390cd15b4abe438db398a456d/> Improve documentation, equality comparison, add tests

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 2 commits contributed to the release.
 - 9 days passed between releases.
 - 1 commit was understood as [conventional](https://www.conventionalcommits.org).
 - 1 unique issue was worked on: [#803](https://github.com/fonttools/fontspector/issues/803)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#803](https://github.com/fonttools/fontspector/issues/803)**
    - Improve documentation, equality comparison, add tests ([`f71f89d`](https://github.com/fonttools/fontspector/commit/f71f89d30d9a0ed390cd15b4abe438db398a456d))
 * **Uncategorized**
    - Release fontspector-checkapi v1.7.0, fontspector-profile-googlefonts v1.8.1, fontspector-profile-universal v1.8.1, fontspector-hotfix v0.3.0, safety bump fontspector-hotfix v0.3.0 ([`4d8f418`](https://github.com/fonttools/fontspector/commit/4d8f41871df584797c2a918d2614a84b583b689d))
</details>

## v1.8.0 (2026-05-18)

<csr-id-0d19fe268f4ca901c88f68cef20b7426b981029a/>
<csr-id-7b32eca0846e594655f304250928295ffbf6496a/>
<csr-id-1d7ae179aa03daa7830b791dd3cbe17bcd179112/>
<csr-id-ae1f30c4751e7f76ee903ab072761af580ece7ca/>
<csr-id-4e585b258f40165222b17804675635f31c0783ee/>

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
 - <csr-id-a686d956816272b53b508192a64d084389d784c2/> add fvar_instance_ps_names check
   * feat(googlefonts): add fvar_instance_ps_names check
   
   Fail when named instances in variable fonts lack PostScript name entries.
   Without PostScript names, some applications (notably Adobe products) may
   have trouble printing or embedding the font in PDFs.
 - <csr-id-ec5d86f8e6b48051be61b822c5608fdc1fc3c071/> Various more hotfixes
 - <csr-id-6d13d66f388920f2b8ebabca1679487d90b10b6f/> add no_vert_and_vrt2 check
   * feat(universal): add no_vert_and_vrt2 check
   
   Adds a check that FAILs when a font has both 'vert' and 'vrt2' GSUB
   features. The OT spec states 'vert' should never be used with 'vrt2'
   since 'vrt2' is a superset. Having both causes installation failures
   on Windows (e.g. Kinto Sans).
 - <csr-id-74bc84280b54782a68489b065764dee8335352a9/> More autofixes
   * chore(web): Don't offer to fix INFOs
   
   * feat: Various hotfixes
   
   * chore: Unused crate
 - <csr-id-705321161bdbe62836fbc155cc769a589ecb7dd1/> Develop Workspace profile
   * feat(workspace): Add illegal_particles check to workspace
   
   * chore(googlefonts/font_names): Add metadata to checkk
   
   * feat(whitespace_glyphs): Add autofix
   
   * feat(whitespace_widths): Add autofix
 - <csr-id-b6ca460c3792b01bd1163892733814d09fe540cf/> split DSIG check from unwanted_tables
   * feat(universal): split DSIG check from unwanted_tables
   
   Extracts the DSIG table detection into its own separate check so that
   foundries who deliberately include a DSIG table can disable the DSIG
   check independently without suppressing the entire unwanted_tables check.
   
   The new check uses WARN severity (rather than FAIL) since the DSIG table
   is not harmful, just unnecessary for modern environments.
 - <csr-id-69fc73fe9dec85b67c91b99e1aaca57c0cadfffc/> detect leading spaces in name table entries
   Extends the name/trailing_spaces check to also detect leading spaces
   in name table entries, reporting them as FAIL with code "leading-space".

### Bug Fixes

 - <csr-id-51f11da8ef49038ff43cab6e0244c0885d33127e/> Check full names match against METADATA for varfonts
   * fix(googlefonts): Check full names match against METADATA for varfonts
   
   * chore: cargo fmt

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 15 commits contributed to the release over the course of 72 calendar days.
 - 84 days passed between releases.
 - 14 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 14 unique issues were worked on: [#656](https://github.com/fonttools/fontspector/issues/656), [#659](https://github.com/fonttools/fontspector/issues/659), [#666](https://github.com/fonttools/fontspector/issues/666), [#680](https://github.com/fonttools/fontspector/issues/680), [#681](https://github.com/fonttools/fontspector/issues/681), [#693](https://github.com/fonttools/fontspector/issues/693), [#694](https://github.com/fonttools/fontspector/issues/694), [#696](https://github.com/fonttools/fontspector/issues/696), [#699](https://github.com/fonttools/fontspector/issues/699), [#702](https://github.com/fonttools/fontspector/issues/702), [#710](https://github.com/fonttools/fontspector/issues/710), [#716](https://github.com/fonttools/fontspector/issues/716), [#775](https://github.com/fonttools/fontspector/issues/775), [#782](https://github.com/fonttools/fontspector/issues/782)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#656](https://github.com/fonttools/fontspector/issues/656)**
    - Detect leading spaces in name table entries ([`69fc73f`](https://github.com/fonttools/fontspector/commit/69fc73fe9dec85b67c91b99e1aaca57c0cadfffc))
 * **[#659](https://github.com/fonttools/fontspector/issues/659)**
    - Split DSIG check from unwanted_tables ([`b6ca460`](https://github.com/fonttools/fontspector/commit/b6ca460c3792b01bd1163892733814d09fe540cf))
 * **[#666](https://github.com/fonttools/fontspector/issues/666)**
    - Add no_vert_and_vrt2 check ([`6d13d66`](https://github.com/fonttools/fontspector/commit/6d13d66f388920f2b8ebabca1679487d90b10b6f))
 * **[#680](https://github.com/fonttools/fontspector/issues/680)**
    - Merge zero_width_chars into base_has_width check ([`1d7ae17`](https://github.com/fonttools/fontspector/commit/1d7ae179aa03daa7830b791dd3cbe17bcd179112))
 * **[#681](https://github.com/fonttools/fontspector/issues/681)**
    - Add fvar_instance_ps_names check ([`a686d95`](https://github.com/fonttools/fontspector/commit/a686d956816272b53b508192a64d084389d784c2))
 * **[#693](https://github.com/fonttools/fontspector/issues/693)**
    - Develop Workspace profile ([`7053211`](https://github.com/fonttools/fontspector/commit/705321161bdbe62836fbc155cc769a589ecb7dd1))
 * **[#694](https://github.com/fonttools/fontspector/issues/694)**
    - More autofixes ([`74bc842`](https://github.com/fonttools/fontspector/commit/74bc84280b54782a68489b065764dee8335352a9))
 * **[#696](https://github.com/fonttools/fontspector/issues/696)**
    - Various more hotfixes ([`ec5d86f`](https://github.com/fonttools/fontspector/commit/ec5d86f8e6b48051be61b822c5608fdc1fc3c071))
 * **[#699](https://github.com/fonttools/fontspector/issues/699)**
    - Port Python tests to Rust (batch 1) ([`4e585b2`](https://github.com/fonttools/fontspector/commit/4e585b258f40165222b17804675635f31c0783ee))
 * **[#702](https://github.com/fonttools/fontspector/issues/702)**
    - Port Python tests to Rust (batch 3+4: universal, varfont, googlefonts) ([`ae1f30c`](https://github.com/fonttools/fontspector/commit/ae1f30c4751e7f76ee903ab072761af580ece7ca))
 * **[#710](https://github.com/fonttools/fontspector/issues/710)**
    - Interactive fixing ([`d7a8e96`](https://github.com/fonttools/fontspector/commit/d7a8e964d234b7bf1693e85a7610d9a1f78c572f))
 * **[#716](https://github.com/fonttools/fontspector/issues/716)**
    - Silence printlns ([`0d19fe2`](https://github.com/fonttools/fontspector/commit/0d19fe268f4ca901c88f68cef20b7426b981029a))
 * **[#775](https://github.com/fonttools/fontspector/issues/775)**
    - Check full names match against METADATA for varfonts ([`51f11da`](https://github.com/fonttools/fontspector/commit/51f11da8ef49038ff43cab6e0244c0885d33127e))
 * **[#782](https://github.com/fonttools/fontspector/issues/782)**
    - New plugin architecture ([`7b32eca`](https://github.com/fonttools/fontspector/commit/7b32eca0846e594655f304250928295ffbf6496a))
 * **Uncategorized**
    - Release fontspector-checkapi v1.6.0, fontspector-profile-fontwerk v1.3.1, fontspector-profile-googlefonts v1.8.0, fontspector-profile-iso15008 v1.0.6, fontspector-profile-opentype v1.5.0, fontspector-profile-universal v1.8.0, fontspector-hotfix v0.2.0, fontspector v1.7.0, safety bump fontspector-hotfix v0.2.0 ([`b319e16`](https://github.com/fonttools/fontspector/commit/b319e16d70daabfed30fcb18d66b8400c00fd32f))
</details>

## v1.7.0 (2026-02-23)

### New Features

 - <csr-id-568958e9b33f5c11076dde02e89ce0a73bc6a07e/> Add machine-readable metadata to (almost) all checks
   * chore(api): Add structured metadata enum
   
   * feat(googlefonts/outline): Add machine-readable metadata to all outline checks
   
   * feat(interpolation_issues): Add machine-readable metadata to interpolation issues check
   
   * chore(api): Fix metadata type
   
   * feat(universal): Add machine-readable metadata to (almost) all checks
   
   * feat(opentype): Add machine-readable metadata to (almost) all checks
   
   * feat(googlefonts): Add machine-readable metadata to (almost) all checks

### Bug Fixes

 - <csr-id-eb142594b74d95a8deda5bdd16faf71dbdf34d0a/> Update file size checks
   * refactor(profile-universal/src/checks/file_size): include FATAL level
   
   * feat(googlefonts): add check to ensure families are under 25mb
   
   * chore: lint

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 3 commits contributed to the release over the course of 3 calendar days.
 - 17 days passed between releases.
 - 2 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 2 unique issues were worked on: [#628](https://github.com/fonttools/fontspector/issues/628), [#629](https://github.com/fonttools/fontspector/issues/629)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#628](https://github.com/fonttools/fontspector/issues/628)**
    - Update file size checks ([`eb14259`](https://github.com/fonttools/fontspector/commit/eb142594b74d95a8deda5bdd16faf71dbdf34d0a))
 * **[#629](https://github.com/fonttools/fontspector/issues/629)**
    - Add machine-readable metadata to (almost) all checks ([`568958e`](https://github.com/fonttools/fontspector/commit/568958e9b33f5c11076dde02e89ce0a73bc6a07e))
 * **Uncategorized**
    - Release fontspector-checkapi v1.5.0, fontspector-fontbakery-bridge v1.3.0, fontspector-profile-fontwerk v1.3.0, fontspector-profile-googlefonts v1.7.0, fontspector-profile-opentype v1.4.0, fontspector-profile-universal v1.7.0, fontspector-hotfix v0.1.0, fontspector v1.6.0, safety bump fontspector-hotfix v0.1.0 ([`cb2a669`](https://github.com/fonttools/fontspector/commit/cb2a669f1f0963a68ba22bdc1e0cd56e602219ca))
</details>

## v1.6.0 (2026-02-06)

<csr-id-19b91cdf15a6d8ea7e60b616199d28e03c76ba4d/>
<csr-id-275df045d7ee4ba95e8183c48982201531dad633/>

### New Features

<csr-id-5ee341e08c41001139a7914f346bfe70a875cc3a/>

 - <csr-id-04a449bd24ff2519f5c0300cd013ffcdbf363bf7/> Add check (implements #557)
   * chore(checkapi): Add fontdrasil and axes function
* feat(suspicious_sidebearings): Add check (implements #557)

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 5 commits contributed to the release over the course of 1 calendar day.
 - 2 days passed between releases.
 - 4 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 4 unique issues were worked on: [#582](https://github.com/fonttools/fontspector/issues/582), [#611](https://github.com/fonttools/fontspector/issues/611), [#612](https://github.com/fonttools/fontspector/issues/612), [#618](https://github.com/fonttools/fontspector/issues/618)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#582](https://github.com/fonttools/fontspector/issues/582)**
    - Check for double spaces ([`275df04`](https://github.com/fonttools/fontspector/commit/275df045d7ee4ba95e8183c48982201531dad633))
 * **[#611](https://github.com/fonttools/fontspector/issues/611)**
    - Reformat ([`19b91cd`](https://github.com/fonttools/fontspector/commit/19b91cdf15a6d8ea7e60b616199d28e03c76ba4d))
 * **[#612](https://github.com/fonttools/fontspector/issues/612)**
    - Improve warning message, fixes #609 ([`5ee341e`](https://github.com/fonttools/fontspector/commit/5ee341e08c41001139a7914f346bfe70a875cc3a))
 * **[#618](https://github.com/fonttools/fontspector/issues/618)**
    - Add check (implements #557) ([`04a449b`](https://github.com/fonttools/fontspector/commit/04a449bd24ff2519f5c0300cd013ffcdbf363bf7))
 * **Uncategorized**
    - Release fontspector-checkapi v1.4.0, fontspector-profile-fontwerk v1.2.3, fontspector-profile-googlefonts v1.6.1, fontspector-profile-opentype v1.3.1, fontspector-profile-universal v1.6.0, fontspector v1.5.4 ([`b27d3e3`](https://github.com/fonttools/fontspector/commit/b27d3e3ab7e2cf650a02883d776808bde0611edd))
</details>

## v1.5.0 (2026-02-04)

<csr-id-905b344c2702bc78927fd7407978959c32dabbfe/>
<csr-id-c8bc460e7ee09451e8cb86ce9463fcbea3703c86/>

### New Features

 - <csr-id-1680b05ab268e7acabf4444823585128ed36e2e6/> warn when variable font with vmtx lacks VVAR table
   * feat(universal): warn when variable font with vmtx lacks VVAR table
* test(universal): add Rust tests for VVAR table check
- test_vvar_missing: variable font with vmtx but no VVAR triggers WARN
     and message contains "vmtx"
- test_vvar_present: variable font with vmtx AND VVAR has no warning

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 4 commits contributed to the release over the course of 25 calendar days.
 - 49 days passed between releases.
 - 3 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 3 unique issues were worked on: [#566](https://github.com/fonttools/fontspector/issues/566), [#585](https://github.com/fonttools/fontspector/issues/585), [#586](https://github.com/fonttools/fontspector/issues/586)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#566](https://github.com/fonttools/fontspector/issues/566)**
    - Add context and improve report ([`905b344`](https://github.com/fonttools/fontspector/commit/905b344c2702bc78927fd7407978959c32dabbfe))
 * **[#585](https://github.com/fonttools/fontspector/issues/585)**
    - Warn when variable font with vmtx lacks VVAR table ([`1680b05`](https://github.com/fonttools/fontspector/commit/1680b05ab268e7acabf4444823585128ed36e2e6))
 * **[#586](https://github.com/fonttools/fontspector/issues/586)**
    - Port all remaining `required_table` tests to rust ([`c8bc460`](https://github.com/fonttools/fontspector/commit/c8bc460e7ee09451e8cb86ce9463fcbea3703c86))
 * **Uncategorized**
    - Release fontspector-checkapi v1.3.2, fontspector-profile-fontwerk v1.2.2, fontspector-profile-googlefonts v1.6.0, fontspector-profile-universal v1.5.0, fontspector-profile-iso15008 v1.0.5, fontspector v1.5.3 ([`43eb125`](https://github.com/fonttools/fontspector/commit/43eb125ce74b3424af90f5f9aa8082fdb4e2e742))
</details>

## v1.4.0 (2025-12-17)

<csr-id-3aff895fb75d510fa826e19339424347b5d3ff61/>
<csr-id-fe45168dca4d0764eb65dfddb75b2a8013bd6326/>
<csr-id-4befd6c88900e2e06c363a8a6b1cdfc9518e9c91/>

### New Features

 - <csr-id-6d1aa3c5839e5c76fe8510c029ab0c89eda81327/> check required unicodes (fixes #526)
   * feat(has_unicodes): a new universal check for required unicodes
* style(has_unicodes): make title shorter for better UX

### Bug Fixes

 - <csr-id-79be9c4d732825e2158ad9a1ff9c98b184eba7d4/> Improve output (fixes #527)
 - <csr-id-19710dd4360d090522da6d68387067988103f9c2/> ignore fonts without name ID 16 and 17
   * fix(family/uniqueness_first_31_characters): first add failing unittest
* fix(family/uniqueness_first_31_characters): skip if font has no name ID 16 and 17
* fix(family/uniqueness_first_31_characters): make lint happy

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 8 commits contributed to the release over the course of 55 calendar days.
 - 64 days passed between releases.
 - 6 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 6 unique issues were worked on: [#503](https://github.com/fonttools/fontspector/issues/503), [#528](https://github.com/fonttools/fontspector/issues/528), [#531](https://github.com/fonttools/fontspector/issues/531), [#535](https://github.com/fonttools/fontspector/issues/535), [#536](https://github.com/fonttools/fontspector/issues/536), [#552](https://github.com/fonttools/fontspector/issues/552)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#503](https://github.com/fonttools/fontspector/issues/503)**
    - Ignore fonts without name ID 16 and 17 ([`19710dd`](https://github.com/fonttools/fontspector/commit/19710dd4360d090522da6d68387067988103f9c2))
 * **[#528](https://github.com/fonttools/fontspector/issues/528)**
    - Improve output (fixes #527) ([`79be9c4`](https://github.com/fonttools/fontspector/commit/79be9c4d732825e2158ad9a1ff9c98b184eba7d4))
 * **[#531](https://github.com/fonttools/fontspector/issues/531)**
    - More from rustybuzz to harfrust ([`4befd6c`](https://github.com/fonttools/fontspector/commit/4befd6c88900e2e06c363a8a6b1cdfc9518e9c91))
 * **[#535](https://github.com/fonttools/fontspector/issues/535)**
    - Fix(required_name_ids): make universal (fixes #534) ([`ad73d4c`](https://github.com/fonttools/fontspector/commit/ad73d4cf0a8e9627723b25e2861057e7d75ad49b))
 * **[#536](https://github.com/fonttools/fontspector/issues/536)**
    - Check required unicodes (fixes #526) ([`6d1aa3c`](https://github.com/fonttools/fontspector/commit/6d1aa3c5839e5c76fe8510c029ab0c89eda81327))
 * **[#552](https://github.com/fonttools/fontspector/issues/552)**
    - Refresh dependencies ([`3aff895`](https://github.com/fonttools/fontspector/commit/3aff895fb75d510fa826e19339424347b5d3ff61))
 * **Uncategorized**
    - Release fontspector-checkapi v1.3.1, fontspector-profile-fontwerk v1.2.1, fontspector-profile-googlefonts v1.5.0, fontspector-profile-universal v1.4.0, fontspector v1.5.2 ([`2779526`](https://github.com/fonttools/fontspector/commit/2779526c00f235ea93e95882b4ebd2b41786c715))
    - Not my fail ([`fe45168`](https://github.com/fonttools/fontspector/commit/fe45168dca4d0764eb65dfddb75b2a8013bd6326))
</details>

## v1.3.0 (2025-10-14)

<csr-id-56e2f3f9167f15b2cb8cba8377403b8472514a7c/>

### New Features

 - <csr-id-008b6fa8eab5ed5e9bb9cff5a6d4e51f822ce0be/> Adding new check
   * feat(family/uniqueness_first_31_characters): Adding new check (#472)
* fix: some typos
* fix: some formatting and panic issues
* refactor: moving get_name_entry_string and get_name_pel_codes to font.rs
* refactor: rename get_name_pel_codes -> get_name_platform_tuples
* refactor: get_name_platform_tuples (return set, not sorted list)
* refactor: remove redundant first_31_char_collection.contains_key
* refactor: add struct PlatformSelector
* refactor(family_uniqueness_first_31_characters): unittest

### Bug Fixes

<csr-id-7a7f2a6fe346597071b8099a481023b24afa094d/>
<csr-id-523021c7fbf321d5f3b715955f1f59ea81b8749f/>

 - <csr-id-a059bae9570e98cffe2f6596edb752feba568731/> Fix typo in codepoint
   * fix(arabic_high_hamza): Typo in high hamza codepoint
* test(arabic_high_hamza): Add tests
* fix(whitespace_ink): Don't check for whitespace ink in format characters
* chore: Update Cargo.lock
* fix(hinting_impact): We can now dehint glyf tables
* chore: Change Rust CI workflow

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 6 commits contributed to the release over the course of 15 calendar days.
 - 29 days passed between releases.
 - 5 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 6 unique issues were worked on: [#471](https://github.com/fonttools/fontspector/issues/471), [#472](https://github.com/fonttools/fontspector/issues/472), [#473](https://github.com/fonttools/fontspector/issues/473), [#478](https://github.com/fonttools/fontspector/issues/478), [#486](https://github.com/fonttools/fontspector/issues/486), [#494](https://github.com/fonttools/fontspector/issues/494)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#471](https://github.com/fonttools/fontspector/issues/471)**
    - We can now dehint glyf tables ([`523021c`](https://github.com/fonttools/fontspector/commit/523021c7fbf321d5f3b715955f1f59ea81b8749f))
 * **[#472](https://github.com/fonttools/fontspector/issues/472)**
    - Adding new check ([`008b6fa`](https://github.com/fonttools/fontspector/commit/008b6fa8eab5ed5e9bb9cff5a6d4e51f822ce0be))
 * **[#473](https://github.com/fonttools/fontspector/issues/473)**
    - Adding new check ([`008b6fa`](https://github.com/fonttools/fontspector/commit/008b6fa8eab5ed5e9bb9cff5a6d4e51f822ce0be))
 * **[#478](https://github.com/fonttools/fontspector/issues/478)**
    - Allow testing of collections ([`56e2f3f`](https://github.com/fonttools/fontspector/commit/56e2f3f9167f15b2cb8cba8377403b8472514a7c))
 * **[#486](https://github.com/fonttools/fontspector/issues/486)**
    - Don't check for whitespace ink in format characters ([`7a7f2a6`](https://github.com/fonttools/fontspector/commit/7a7f2a6fe346597071b8099a481023b24afa094d))
 * **[#494](https://github.com/fonttools/fontspector/issues/494)**
    - Fix typo in codepoint ([`a059bae`](https://github.com/fonttools/fontspector/commit/a059bae9570e98cffe2f6596edb752feba568731))
 * **Uncategorized**
    - Release fontspector-checkapi v1.3.0, fontspector-profile-googlefonts v1.4.1, fontspector-profile-universal v1.3.0, fontspector v1.5.1 ([`7b3d29e`](https://github.com/fonttools/fontspector/commit/7b3d29e9dab0c4bf11506345219e59b378291be2))
</details>

## v1.2.0 (2025-09-15)

<csr-id-0c6365a1d3383dad9d12de3984989ee5747b35cf/>
<csr-id-90205a8089d1394f957cdf13cdcc461b73824425/>
<csr-id-abd4d4cf426666d0dac52706a763fb01d0e85d2c/>

### New Features

<csr-id-fe2405db54f4da13ae03673150e91163f4f6d889/>
<csr-id-74f8cf3206b0b74227b9e22a5f0071a016ad9973/>

 - <csr-id-36399a0f334f5348bf7c5dc951c3d03fb1fe0afe/> New check
 - <csr-id-6726d1fc9f61577ad6020127b0135146abfe507b/> colr_glyph_entry_with_no_layers
   * test: Add testdata –> color font with glyph entry within the COLR table with no layers (modified with ttx)
* Update .gitignore
* feat: colr_glyph_entry_with_no_layers
* refactor: remove comment
* refactor: run cargo fmt
* fix: this `if let` can be collapsed into the outer `if let`
* feat(opentype/field_values): New check
* chore: improve fvar serialization

### Bug Fixes

 - <csr-id-d58c9ef800041bb3ec8cd266907d4c03f1b548c9/> Improve formatting of bulleted lists, fixes #352
 - <csr-id-1fd17e6a7e44c5d31bf560d02c6cf846f4fc59b3/> Rebuild desired glyph data, fixes #284
 - <csr-id-0c50d3bf0c259394384857c2908b59f5da279170/> Only run check on hinted fonts, fixes #347

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 11 commits contributed to the release over the course of 59 calendar days.
 - 75 days passed between releases.
 - 10 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 9 unique issues were worked on: [#348](https://github.com/fonttools/fontspector/issues/348), [#349](https://github.com/fonttools/fontspector/issues/349), [#357](https://github.com/fonttools/fontspector/issues/357), [#371](https://github.com/fonttools/fontspector/issues/371), [#405](https://github.com/fonttools/fontspector/issues/405), [#407](https://github.com/fonttools/fontspector/issues/407), [#409](https://github.com/fonttools/fontspector/issues/409), [#417](https://github.com/fonttools/fontspector/issues/417), [#418](https://github.com/fonttools/fontspector/issues/418)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#348](https://github.com/fonttools/fontspector/issues/348)**
    - Rebuild desired glyph data, fixes #284 ([`1fd17e6`](https://github.com/fonttools/fontspector/commit/1fd17e6a7e44c5d31bf560d02c6cf846f4fc59b3))
 * **[#349](https://github.com/fonttools/fontspector/issues/349)**
    - Only run check on hinted fonts, fixes #347 ([`0c50d3b`](https://github.com/fonttools/fontspector/commit/0c50d3bf0c259394384857c2908b59f5da279170))
 * **[#357](https://github.com/fonttools/fontspector/issues/357)**
    - Improve formatting of bulleted lists, fixes #352 ([`d58c9ef`](https://github.com/fonttools/fontspector/commit/d58c9ef800041bb3ec8cd266907d4c03f1b548c9))
 * **[#371](https://github.com/fonttools/fontspector/issues/371)**
    - Get working again ([`0c6365a`](https://github.com/fonttools/fontspector/commit/0c6365a1d3383dad9d12de3984989ee5747b35cf))
 * **[#405](https://github.com/fonttools/fontspector/issues/405)**
    - New check ([`74f8cf3`](https://github.com/fonttools/fontspector/commit/74f8cf3206b0b74227b9e22a5f0071a016ad9973))
 * **[#407](https://github.com/fonttools/fontspector/issues/407)**
    - New check ([`fe2405d`](https://github.com/fonttools/fontspector/commit/fe2405db54f4da13ae03673150e91163f4f6d889))
 * **[#409](https://github.com/fonttools/fontspector/issues/409)**
    - Colr_glyph_entry_with_no_layers ([`6726d1f`](https://github.com/fonttools/fontspector/commit/6726d1fc9f61577ad6020127b0135146abfe507b))
 * **[#417](https://github.com/fonttools/fontspector/issues/417)**
    - New check ([`36399a0`](https://github.com/fonttools/fontspector/commit/36399a0f334f5348bf7c5dc951c3d03fb1fe0afe))
 * **[#418](https://github.com/fonttools/fontspector/issues/418)**
    - Move the tests from Python to Rust ([`abd4d4c`](https://github.com/fonttools/fontspector/commit/abd4d4cf426666d0dac52706a763fb01d0e85d2c))
 * **Uncategorized**
    - Release fontspector-checkapi v1.2.0, fontspector-profile-fontwerk v1.2.0, fontspector-profile-googlefonts v1.4.0, fontspector-profile-opentype v1.3.0, fontspector-profile-universal v1.2.0, fontspector-profile-iso15008 v1.0.4, fontspector v1.5.0 ([`de4a966`](https://github.com/fonttools/fontspector/commit/de4a966105bea222ea98da69793ddbfbdd590f9d))
    - Fontspector-checkapi v1.1.2, fontspector-fontbakery-bridge v1.2.0, fontspector-profile-fontwerk v1.1.0, fontspector-profile-googlefonts v1.3.0, fontspector-profile-opentype v1.2.1, fontspector-profile-universal v1.1.2, fontspector v1.4.0 ([`90205a8`](https://github.com/fonttools/fontspector/commit/90205a8089d1394f957cdf13cdcc461b73824425))
</details>

## v1.1.2 (2025-08-11)

<csr-id-0c6365a1d3383dad9d12de3984989ee5747b35cf/>

### Chore

 - <csr-id-0c6365a1d3383dad9d12de3984989ee5747b35cf/> get working again
   * chore: Upgrade fontations deps
   
   * chore: API changed
   
   * chore: Comply with new elided lifetime rules

### Bug Fixes

 - <csr-id-d58c9ef800041bb3ec8cd266907d4c03f1b548c9/> Improve formatting of bulleted lists, fixes #352
 - <csr-id-1fd17e6a7e44c5d31bf560d02c6cf846f4fc59b3/> Rebuild desired glyph data, fixes #284
 - <csr-id-0c50d3bf0c259394384857c2908b59f5da279170/> Only run check on hinted fonts, fixes #347

## v1.1.1 (2025-07-02)

<csr-id-138edbbfba88008d71d9247eccbdfc017fef8b81/>
<csr-id-a6b7ffc4f39c6b1c1bd92cd9b07f4ba22d54ef2e/>

### Bug Fixes

 - <csr-id-46e90e51624979590af83272f96cbcfc521b7d0a/> Improve rationale rewrapping
   * fix(cli): Improve rationale rewrapping
* chore: Style fixes for new clippy

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 4 commits contributed to the release over the course of 11 calendar days.
 - 13 days passed between releases.
 - 3 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 3 unique issues were worked on: [#287](https://github.com/fonttools/fontspector/issues/287), [#291](https://github.com/fonttools/fontspector/issues/291), [#299](https://github.com/fonttools/fontspector/issues/299)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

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

 - <csr-id-ea5107c15304c96b035aab80551ce8ddb7e7e98b/> Add fix function
   * chore(api): add_table is not polymorphic so this idea just didn't work
* feat(cjk_vertical_metrics): Add fix function

### Bug Fixes

 - <csr-id-bc48fb1bc721e5b8b59780900e75c6e3ed177409/> Move to tabled to display tables correctly

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 5 commits contributed to the release over the course of 22 calendar days.
 - 31 days passed between releases.
 - 3 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 3 unique issues were worked on: [#137](https://github.com/fonttools/fontspector/issues/137), [#275](https://github.com/fonttools/fontspector/issues/275), [#280](https://github.com/fonttools/fontspector/issues/280)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#137](https://github.com/fonttools/fontspector/issues/137)**
    - Move to tabled to display tables correctly ([`bc48fb1`](https://github.com/fonttools/fontspector/commit/bc48fb1bc721e5b8b59780900e75c6e3ed177409))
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

 - 5 commits contributed to the release over the course of 7 calendar days.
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
    - Release fontspector-profile-universal v1.0.2 ([`768ee53`](https://github.com/fonttools/fontspector/commit/768ee534822c8a8a9bce8cc6f80e8bc0a702d0ed))
    - Release fontspector-profile-googlefonts v1.0.2, fontspector-profile-universal v1.0.2 ([`d26f105`](https://github.com/fonttools/fontspector/commit/d26f105058189e6baa1ccd726d2151851e4e7d85))
    - Release fontspector-profile-opentype v1.0.2, fontspector-profile-googlefonts v1.0.2, fontspector-profile-universal v1.0.2 ([`fd2d019`](https://github.com/fonttools/fontspector/commit/fd2d0197d3918c1f74890b69fed4fe49ac8a3408))
</details>

## v1.0.1 (2025-05-08)

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 3 commits contributed to the release.
 - 0 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 1 unique issue was worked on: [#105](https://github.com/fonttools/fontspector/issues/105)

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **[#105](https://github.com/fonttools/fontspector/issues/105)**
    - Fix font_version parsing ([`cbf7b4b`](https://github.com/fonttools/fontspector/commit/cbf7b4bdd0cc30ddda32c919cbbae9a5e0e09cd2))
 * **Uncategorized**
    - Release fontspector-checkhelper v1.0.1, fontspector-profile-opentype v1.0.1, fontspector-profile-googlefonts v1.0.1, fontspector-profile-universal v1.0.1 ([`6ee7aed`](https://github.com/fonttools/fontspector/commit/6ee7aeda28e6961710b748e346cc1cc8c3e26b82))
    - Add changelogs ([`8b511ed`](https://github.com/fonttools/fontspector/commit/8b511eda27d0f3c7bb9e1f21d9749585e35c2fce))
</details>

## v1.0.0 (2025-05-08)

<csr-id-7cc0e15f42ffbf1d512f2fa50d42fe12ba3aca44/>
<csr-id-d7968d62b6271d79869a3ebf34c1d20365482c6c/>

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 212 commits contributed to the release over the course of 301 calendar days.
 - 2 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 0 issues like '(#ID)' were seen in commit messages

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **Uncategorized**
    - Merge pull request #102 from fonttools/release-prep ([`e5435f4`](https://github.com/fonttools/fontspector/commit/e5435f4ab282338ccc818daca8dacf543de27022))
    - Prepare for release ([`7bc8c9f`](https://github.com/fonttools/fontspector/commit/7bc8c9ff57581c560d64c092c210255ab47247b7))
    - Read profile cargo files for release ([`5fe1c5a`](https://github.com/fonttools/fontspector/commit/5fe1c5aff636944c257ec25b19004426660db0c2))
    - Prep for 1.0.0 release ([`c1ef822`](https://github.com/fonttools/fontspector/commit/c1ef822c860b8dd53b363c9b69201981c75f757c))
    - Merge pull request #99 from fonttools/rich-metadata ([`dfd2c49`](https://github.com/fonttools/fontspector/commit/dfd2c49e542a5c5def5929c6c5e5dbd30e5015bb))
    - Stupid newline fix ([`1a30fa0`](https://github.com/fonttools/fontspector/commit/1a30fa05c32bf1e6cf0bfbf2f274a09f8170772e))
    - Merge pull request #96 from fonttools/non-ink-characters ([`1577008`](https://github.com/fonttools/fontspector/commit/15770084eaa140071658b5b6157ceb8174c8eb3a))
    - Move AnythingPen -> HasInkPen ([`3ca0531`](https://github.com/fonttools/fontspector/commit/3ca05318046d24109aa3404c9158c55ed9293159))
    - Merge pull request #88 from fonttools/reduce-false-positives ([`dcf298d`](https://github.com/fonttools/fontspector/commit/dcf298d93ad3abe68d4f520f8e980914eb74c008))
    - Only warn once per feature ([`18e2ccd`](https://github.com/fonttools/fontspector/commit/18e2ccd33a5ff938ffa30a0bb50f0c1bde080fe0))
    - Merge pull request #80 from fonttools/dependency-hell ([`b8ec37d`](https://github.com/fonttools/fontspector/commit/b8ec37d7d52f440fc2d6a9470ee2d3056df2d94c))
    - Reformat ([`ab0a4e4`](https://github.com/fonttools/fontspector/commit/ab0a4e4a5bbd316783438d0337782090a03e0a3f))
    - Use skrifa::raw instead of read_fonts, pin deps ([`76eacb7`](https://github.com/fonttools/fontspector/commit/76eacb755b79772e761b832b8fe8983af81e07fa))
    - Merge pull request #63 from LuxxxLucy/lucy-multiple-proposal-br ([`2d675d5`](https://github.com/fonttools/fontspector/commit/2d675d5bfe5cdb3de99e1a2cf8c65964c144bc52))
    - Add fontwerk check ([`c01b612`](https://github.com/fonttools/fontspector/commit/c01b612302e66f7da9d59e33f42f84e8ed345aea))
    - Unreachable_subsetting ([`3bd965f`](https://github.com/fonttools/fontspector/commit/3bd965f6874955e4a45fb782f50eaff3a6862997))
    - Warn about decomposing components in variable font ([`6984523`](https://github.com/fonttools/fontspector/commit/6984523892f273e660d0ab5f9af165b30de5fff8))
    - Allow for chaining hotfixes ([`9543e3d`](https://github.com/fonttools/fontspector/commit/9543e3da857864027bc6e69d86b52b2d6fd4500b))
    - Handle transforms correctly when decomposing ([`2ee4431`](https://github.com/fonttools/fontspector/commit/2ee44315895bac888a0520e1d6654d3e556e46df))
    - Make nested components fix depth first (still other problems to fix here) ([`0463a58`](https://github.com/fonttools/fontspector/commit/0463a586161221f4498b96df0068b1a97217ca13))
    - Update the checks ([`4110dcf`](https://github.com/fonttools/fontspector/commit/4110dcfd1c79131aea9893523b50e0b0bdfd2f95))
    - Hotfix nested components ([`f928774`](https://github.com/fonttools/fontspector/commit/f928774222d364f0fa48428fa16725139a282f54))
    - Latest read-fonts API ([`47a5310`](https://github.com/fonttools/fontspector/commit/47a531036503433ae38f78ef4fad98cf76536bf7))
    - Redo the way configuration files work to match fontbakery ([`bf2dac6`](https://github.com/fonttools/fontspector/commit/bf2dac6551472828c04519afe502440f870945f0))
    - Transform decomposed components hotfix ([`53583ba`](https://github.com/fonttools/fontspector/commit/53583ba214dcfbaac529391df056a5692d8ce4bb))
    - Use namecheck API ([`2be2e5d`](https://github.com/fonttools/fontspector/commit/2be2e5d8853687a1ae66916ad1d17713b5e6e302))
    - New clippy found new lints! ([`1933d0a`](https://github.com/fonttools/fontspector/commit/1933d0a7835610c4c59e2ca272696789320992e9))
    - Run cargo fmt ([`a97b2a9`](https://github.com/fonttools/fontspector/commit/a97b2a96d2ffbf6fab861b842096159d666a4dc9))
    - Neater repo organization (universal profile) ([`20504e5`](https://github.com/fonttools/fontspector/commit/20504e5488f0a59a01a6812f6cbb7cbec5c3d59b))
    - Hashbrown is just faster ([`dbf0907`](https://github.com/fonttools/fontspector/commit/dbf09072a4541938696440ef7a394dbc644146fc))
    - Oops missing checks ([`56a1792`](https://github.com/fonttools/fontspector/commit/56a1792cf3fed7fbc27b0c80725fa44585e0f10e))
    - Use profile builder in Universal profile ([`d42afd6`](https://github.com/fonttools/fontspector/commit/d42afd60144ed575f26cddcb42f4ba77d8bd4314))
    - Move alt_caron to universal ([`d3f4035`](https://github.com/fonttools/fontspector/commit/d3f4035c1b67c7749600d124e5e97f7fd0f19d2c))
    - Share some crates, add axis registry ([`683ec0e`](https://github.com/fonttools/fontspector/commit/683ec0eeb3a0b1d34fc13c4935d448489be0fd58))
    - Vttclean is now merged into unwanted_tables ([`1fbf4f8`](https://github.com/fonttools/fontspector/commit/1fbf4f841c2dc7dcb87c77bc81a956caddbc8e66))
    - Left to port: 'overlapping_path_segments' ([`8d4c2ea`](https://github.com/fonttools/fontspector/commit/8d4c2ea1e8504c4d69e75af2f219ba383c26d485))
    - Move to Universal profile ([`7cc0e15`](https://github.com/fonttools/fontspector/commit/7cc0e15f42ffbf1d512f2fa50d42fe12ba3aca44))
    - Varfont/duplexed_axis_reflow was already ported ([`8da0603`](https://github.com/fonttools/fontspector/commit/8da060360bc2d3709d671e7319bca281e7e174aa))
    - Googlefonts/varfont/bold_wght_coord => varfont/bold_wght_coord ([`c040fe0`](https://github.com/fonttools/fontspector/commit/c040fe032d87f2db4f2546f2b9ae53fc524c4181))
    - Migrate render_own_name to GoogleFonts profile ([`220d710`](https://github.com/fonttools/fontspector/commit/220d71044c2ee91c7ff7b78b71231b04a4e3bdcb))
    - No_debugging_tables was merged into unwanted_tables ([`03880af`](https://github.com/fonttools/fontspector/commit/03880af0747dff248a689cd085da1860ba6bdbb9))
    - [name/italic_names] on Universal profile seems to be Google Fonts specific ([`c9408e9`](https://github.com/fonttools/fontspector/commit/c9408e9fff0c0429c5fc3b4882560f45fe66b5fa))
    - Sort ([`48c0b78`](https://github.com/fonttools/fontspector/commit/48c0b7839da8e5b581ee022cabb0e638facfb81f))
    - Stat_has_axis_value_tables / inconsistencies_between_fvar_STAT ([`ed2aa43`](https://github.com/fonttools/fontspector/commit/ed2aa43f514c6f340a8db6a5b9924f4ebd431c55))
    - Opentype/gpos_kerning_info => gpos_kerning_info (Universal profile) ([`854af14`](https://github.com/fonttools/fontspector/commit/854af14cacb2c785ac5f27e8fc64bd2b8c966743))
    - Rename glyf_nested_components to nested_components ([`e3ec242`](https://github.com/fonttools/fontspector/commit/e3ec242efc48a0b936333e38078e47e90fd184c9))
    - Sync with latest fontbakery ([`d7968d6`](https://github.com/fonttools/fontspector/commit/d7968d62b6271d79869a3ebf34c1d20365482c6c))
    - Use cache to determine codepoints in font ([`0514efc`](https://github.com/fonttools/fontspector/commit/0514efcf5e99d3c157fad5795816183d8f84e091))
    - Hey, unique_glyphnames is unnecessary now ([`70db0ef`](https://github.com/fonttools/fontspector/commit/70db0eff4f05e27f3b69500e49b3598c0eb6a54a))
    - Remove noise ([`bbd6894`](https://github.com/fonttools/fontspector/commit/bbd6894ea17cf58f986826acf846b0cb3048dd51))
    - Expose the checks so docs can be built ([`911e557`](https://github.com/fonttools/fontspector/commit/911e55758ecf2fc7c21f62eb470f0d42c9668723))
    - Another super-long title ([`85c016b`](https://github.com/fonttools/fontspector/commit/85c016b610c66e7a35d89700114496e0609c5be7))
    - Don't use cmap manually, use skrifa ([`b2357df`](https://github.com/fonttools/fontspector/commit/b2357dfa77de6b2e1016dc5d812c036b929cf156))
    - Duplexed_axes_reflow urgh urgh urgh ([`d5ed74b`](https://github.com/fonttools/fontspector/commit/d5ed74b8bfea97aebfed0fa7e6b74e0237e5d424))
    - Isolate the *madness* behind an API function ([`8235ad1`](https://github.com/fonttools/fontspector/commit/8235ad10aa928c5d45e0bcc0f4b4b0ef09ee17ae))
    - Give up on that check ([`eaa5244`](https://github.com/fonttools/fontspector/commit/eaa52447ddc4a42e26b6430841a43026870d8a48))
    - Ligature carets ([`907d865`](https://github.com/fonttools/fontspector/commit/907d86521eb790c234ca8b471753549c400fdfad))
    - Contour_count ([`c4b7e2b`](https://github.com/fonttools/fontspector/commit/c4b7e2bd20bcb691b9dd431eedf8c2be962fc6ba))
    - Reorg profile ([`2e97ee1`](https://github.com/fonttools/fontspector/commit/2e97ee14fda61b24d055ad6f8cbd6c8a951189c9))
    - No fontdata_namecheck for WASM ([`3b0e5f0`](https://github.com/fonttools/fontspector/commit/3b0e5f03b889f4710c583c74ca46122312866260))
    - Wrong title ([`f3a66dc`](https://github.com/fonttools/fontspector/commit/f3a66dc110237463ab5bd25992ebcad49d20cfa0))
    - Fontdata_namecheck ([`669b9ad`](https://github.com/fonttools/fontspector/commit/669b9adc66079ae21bea5f9754c1e304cda62d17))
    - Tabular_kerning ([`8253254`](https://github.com/fonttools/fontspector/commit/8253254bbd099e1c4aee1f5ae63f749fc30b27d9))
    - Varfont_instances_in_order ([`b41e00a`](https://github.com/fonttools/fontspector/commit/b41e00a9d38998f8372bc487e8046989319436b2))
    - File_size ([`a74c5e4`](https://github.com/fonttools/fontspector/commit/a74c5e401c4f588dc27fa0a4cb8b839500c1b80d))
    - Vtt_volt_data, reorg profile ([`0de3e26`](https://github.com/fonttools/fontspector/commit/0de3e268cf9ecfd5c151c76add3e6d2755750d15))
    - Smallcaps_before_ligatures ([`b118298`](https://github.com/fonttools/fontspector/commit/b118298fcb50315f4c4b52132ed140b3f08b5673))
    - Missing_small_caps_glyphs implementation ([`2c585f4`](https://github.com/fonttools/fontspector/commit/2c585f41a61eab465923d584ed8a152c749e1404))
    - Use new GetSubstitutionMap trait ([`d43a5e2`](https://github.com/fonttools/fontspector/commit/d43a5e2945fbbf9ceb0ee1d6a53ec09e109e77d3))
    - Unreachable glyphs check ([`9d227ef`](https://github.com/fonttools/fontspector/commit/9d227efee1d5f39130813158c1be52f602b166e9))
    - Reorder profile ([`1c6cfeb`](https://github.com/fonttools/fontspector/commit/1c6cfeb9f7211965ad25edd8a8980f1c467e846f))
    - Improve reporting ([`6d9c838`](https://github.com/fonttools/fontspector/commit/6d9c8386979b699fd8da4ee46a0cf65ddc341bcc))
    - More dehinting ([`3edb308`](https://github.com/fonttools/fontspector/commit/3edb3086741e084900986211a8d1bb6e74d04331))
    - Bit more progress but stymied by the API ([`0512dbb`](https://github.com/fonttools/fontspector/commit/0512dbb630c1f46ce0749da5f37b5426bce61147))
    - Don't freetype on wasm ([`2e8740a`](https://github.com/fonttools/fontspector/commit/2e8740a79574151040092f41e19f18783127ac9f))
    - Freetype_rasterizer ([`faa2aba`](https://github.com/fonttools/fontspector/commit/faa2aba767a5404ef1cd5d2850b74d02eaa26a18))
    - Empty_letters ([`51b0b33`](https://github.com/fonttools/fontspector/commit/51b0b337b08ddd4391df6dbea58aa59a9eaf8be5))
    - Hinting_impact ([`5537d2a`](https://github.com/fonttools/fontspector/commit/5537d2a8245805bc2eaf41d70db8f55fcfcbdec9))
    - Legacy_accents ([`bedab08`](https://github.com/fonttools/fontspector/commit/bedab08451ca212e82560a75dc5831506f9810fc))
    - Math_signs_width ([`0a47714`](https://github.com/fonttools/fontspector/commit/0a47714d0fee21fab0149c0d1e82f7c08a45c657))
    - Rearrange some checks ([`d271eb0`](https://github.com/fonttools/fontspector/commit/d271eb022dfbf27ee90827ab01a10a1b5b23c3ce))
    - More micro-optimizations ([`7886854`](https://github.com/fonttools/fontspector/commit/788685487526a9d2d10a4b4466c59ebe307bd432))
    - Optimizations ([`2c52e34`](https://github.com/fonttools/fontspector/commit/2c52e3460b55d399054917b42b8a5c0eeb6a4ea7))
    - Optimizations ([`dc71848`](https://github.com/fonttools/fontspector/commit/dc7184813e71e56c302d84bb18a06f9ae37747c8))
    - Empty_glyph_on_gid1_for_colrv0 ([`483c66c`](https://github.com/fonttools/fontspector/commit/483c66ce8aca43af4d40ef4e649490176e03eff6))
    - Cjk_not_enough_glyphs ([`b40cc36`](https://github.com/fonttools/fontspector/commit/b40cc3684954fdc1c134f84f83a6b963c2900479))
    - Arabic_high_hamza ([`7b794ca`](https://github.com/fonttools/fontspector/commit/7b794ca4e377286722f2fb5724ccc4c05271461f))
    - Export a DEFAULT_LOCATION setting ([`1ab59e9`](https://github.com/fonttools/fontspector/commit/1ab59e9064181e168765ea3f6cab9d8a28ddac5c))
    - Move all pens to a utility module in checkapi ([`8f86fd5`](https://github.com/fonttools/fontspector/commit/8f86fd56087c660943f39957d5471d865d2755fd))
    - Tidy up universal profile ([`595db25`](https://github.com/fonttools/fontspector/commit/595db25e1f4804b91a28db3905248b328fdbd3f7))
    - Ckj_chws_feature ([`d79455a`](https://github.com/fonttools/fontspector/commit/d79455a0132e072bad3a08cd67acb715e801f375))
    - Fix warning about unused import ([`58660c1`](https://github.com/fonttools/fontspector/commit/58660c15d1f0f776efbd666e4f56ac4cb0977148))
    - Mandatory_glyphs (just notdef these days) ([`f041dee`](https://github.com/fonttools/fontspector/commit/f041deebbba37f3ca2403ed37e6e4b3b1149d485))
    - Typoascender_exceeds_agrave ([`cf38b4d`](https://github.com/fonttools/fontspector/commit/cf38b4d8b29043734100d9906af76c3b24473d55))
    - Smart_dropout ([`378482a`](https://github.com/fonttools/fontspector/commit/378482abb37f7bceea31ab9d424e3192d0f81f47))
    - Gpos7 ([`9448970`](https://github.com/fonttools/fontspector/commit/94489707017b9877b7c147d2e2df490328b74070))
    - Family and style max length ([`6a3a2df`](https://github.com/fonttools/fontspector/commit/6a3a2df4a1e8329c6e815370c5225de25a508f97))
    - Family_vertical_metrics ([`3e2be97`](https://github.com/fonttools/fontspector/commit/3e2be970c57992e566f1e95a90b9f43345cd14ad))
    - STAT_in_statics ([`d54f0df`](https://github.com/fonttools/fontspector/commit/d54f0dfb6d23161ff2bbb532cbd3949ba3c275ff))
    - Stat_strings ([`d8aea2f`](https://github.com/fonttools/fontspector/commit/d8aea2fb3891e4dfb66a0cc56610be7a95cdf020))
    - Family_win_ascent_and_descent ([`4eaddac`](https://github.com/fonttools/fontspector/commit/4eaddac11088b9b963e64acbe05778f8a0dc6299))
    - Update check to new API ([`22e9516`](https://github.com/fonttools/fontspector/commit/22e9516358cf82b4eb57dc9ac50106753451161c))
    - Dependency hell ([`83ec39e`](https://github.com/fonttools/fontspector/commit/83ec39e3a9cd61d63f8b3b6ce977dd66870283ce))
    - New “base has width” check ([`564e18c`](https://github.com/fonttools/fontspector/commit/564e18c8deb779f47474411927e6bdbe3427500b))
    - Reorder check list, reflecting recently ported checks ([`440d664`](https://github.com/fonttools/fontspector/commit/440d6645ad55917051c3535419a9cfb041392198))
    - Glyf_nested_components ([`e6f05b3`](https://github.com/fonttools/fontspector/commit/e6f05b316546036701df66c9d99067f50ea97601))
    - Color check tests ([`7b0d4a8`](https://github.com/fonttools/fontspector/commit/7b0d4a86b29570db2ef6baa5db2accdc58e99a27))
    - Name char restrictions ([`8ca7f3f`](https://github.com/fonttools/fontspector/commit/8ca7f3f03acdffc0fb2fad39d886b8b3aef732bd))
    - No mac entries ([`de8a783`](https://github.com/fonttools/fontspector/commit/de8a7835e16dc08505416798580248ba268305e9))
    - Two color tests ([`6830f15`](https://github.com/fonttools/fontspector/commit/6830f15d8f9268f4125850a8687f8fd109e955b6))
    - Unique_glyphnames ([`845f537`](https://github.com/fonttools/fontspector/commit/845f53797855d0a086e96adc90980a5142461472))
    - Oops missing ([`7343b74`](https://github.com/fonttools/fontspector/commit/7343b74b890c3cd54d1d83a0b2e841a4b2b0a348))
    - Cmap format 12 ([`9ba1a0e`](https://github.com/fonttools/fontspector/commit/9ba1a0e27a6c0a41ed7ba1703b04a3c3007102df))
    - Control chars ([`34fe8a8`](https://github.com/fonttools/fontspector/commit/34fe8a8426a79334e4b6377e84b952075ce946b7))
    - Typographic_family_name ([`f7cf15a`](https://github.com/fonttools/fontspector/commit/f7cf15ad462cc66e5647ffca9d1c5894eadca391))
    - Linegaps ([`1e2e501`](https://github.com/fonttools/fontspector/commit/1e2e501163c10ff27fe5edcd502dafe6e076bbfb))
    - Integer_ppem_if_hinted ([`7a41ac8`](https://github.com/fonttools/fontspector/commit/7a41ac8ef9a2cfbb66dc76e4f743970da7ba2fcb))
    - New check: unwanted_aat_tables ([`c692652`](https://github.com/fonttools/fontspector/commit/c6926527db87518ed1c8a106ced717fc74572df4))
    - Update legacy checks proposal field ([`ad3861e`](https://github.com/fonttools/fontspector/commit/ad3861e292ef2e1cbf118d5df8329c961123c90c))
    - Add interpolation issues check ([`7671c6b`](https://github.com/fonttools/fontspector/commit/7671c6bc9c045ff6842356ba5437d48ae3f3d313))
    - Os2_metrics_match_hhea ([`709ff4c`](https://github.com/fonttools/fontspector/commit/709ff4c79c9612a2df9abf89257dcde2e025c62a))
    - Soft_hyphen ([`b4cf4b5`](https://github.com/fonttools/fontspector/commit/b4cf4b5066eb5c861fa9e7253018ba1e95c3f7df))
    - Sfnt_version ([`000987b`](https://github.com/fonttools/fontspector/commit/000987bf46bba698c5558dda113b1629d89b3660))
    - Four more checkcs ([`8970345`](https://github.com/fonttools/fontspector/commit/8970345d53d7d388fa696be118ff74a870b29e0a))
    - More unwanted tables ([`38ea16d`](https://github.com/fonttools/fontspector/commit/38ea16dbb08a59c015e5c1d226dcb7ea185c6245))
    - Two more checks ([`567d91a`](https://github.com/fonttools/fontspector/commit/567d91a87f6e410d7927c6b66c1f5aa21e5afaf0))
    - Add stylistic set check ([`9e54b7a`](https://github.com/fonttools/fontspector/commit/9e54b7a8c61349c7b9698ca4a35b50a21744fb97))
    - Share itertools versions ([`71e6f81`](https://github.com/fonttools/fontspector/commit/71e6f81d35e3fbe8540a38ec532e382effa87459))
    - More tests ([`c0a40cd`](https://github.com/fonttools/fontspector/commit/c0a40cdb6b0c6bdf9b69ab807d99f69c0f9a1ea1))
    - Case mapping check ([`18d34bb`](https://github.com/fonttools/fontspector/commit/18d34bbf5e3902448e99d009d8e90a9fc9de95f0))
    - Whitespace widths check ([`11891cd`](https://github.com/fonttools/fontspector/commit/11891cd5e31e868945919759525b7a10cab8adb3))
    - Add whitespace ink check ([`1341cd5`](https://github.com/fonttools/fontspector/commit/1341cd5560280623016ddd55d15d82b28c1bb817))
    - Everyone gets unicode-properties! ([`6218042`](https://github.com/fonttools/fontspector/commit/621804215cf361f7d515be71b71e8bd84bc481d7))
    - Bump read/write/skrifa versions, dump font-types, deal with fallout ([`d2fd7e4`](https://github.com/fonttools/fontspector/commit/d2fd7e4be7f70b014776c6a56ec035b5156692c0))
    - Improve glyph name API - move unwraps into API lib ([`2a094be`](https://github.com/fonttools/fontspector/commit/2a094bea6bbe22e15320c521aebbe493f3bb4c3c))
    - Use read-fonts' glyph class constants ([`3c41053`](https://github.com/fonttools/fontspector/commit/3c41053289a71d555710a66acc7cfc61cc2402ab))
    - More passes ([`d61590b`](https://github.com/fonttools/fontspector/commit/d61590b39cc724ef546ff66ee5753c2a3d6815e3))
    - Rupee check ([`b720c74`](https://github.com/fonttools/fontspector/commit/b720c74f60efef8a183abb1457f31db3ed2a6002))
    - Move 'name/italic_names' to Universal profile. ([`0ce2aef`](https://github.com/fonttools/fontspector/commit/0ce2aef4e63fb53b278176bcb6516f86b6117e93))
    - Move 'name/no_copyright_on_description' to Universal profile. ([`0eaff9d`](https://github.com/fonttools/fontspector/commit/0eaff9d86043c79b29a3035722e1520fd67e6644))
    - Some leftovers from universal/opentype split ([`c71f0da`](https://github.com/fonttools/fontspector/commit/c71f0da94f981a4bc69bda022ad1a2039a17f0d9))
    - Merge pull request #15 from felipesanches/issue_14 ([`57a2274`](https://github.com/fonttools/fontspector/commit/57a2274c13a2ac02292eaf60ec37f7cb63098304))
    - Split profiles Universal and OpenType ([`72550af`](https://github.com/fonttools/fontspector/commit/72550af9c9c8f9a9f4dad37a52f789290b4f6fb8))
    - Several more checks ([`9512dfd`](https://github.com/fonttools/fontspector/commit/9512dfded101ee67c6c7413109db97517a783826))
    - Three more checks ([`35db31f`](https://github.com/fonttools/fontspector/commit/35db31f26fdf3640a5be7397e97bce6b5dd48906))
    - Weighted average check ([`4fe626b`](https://github.com/fonttools/fontspector/commit/4fe626bf621b1fb7dd8944289778eb5368a50bc0))
    - Fix to float parsing ([`0633a88`](https://github.com/fonttools/fontspector/commit/0633a88d5d3396600fe3908ada0608095c050579))
    - Rustfmt ([`44db2b0`](https://github.com/fonttools/fontspector/commit/44db2b0f70cf4ed96b1f43b7368d54a41fabccba))
    - Another one ([`1c082a3`](https://github.com/fonttools/fontspector/commit/1c082a37ad1ff30439dc45c9d990889d3cb66a8b))
    - Fix check ID ([`8a18ce0`](https://github.com/fonttools/fontspector/commit/8a18ce055d4fdab50d13cbc14e55d5eb9ed7a91b))
    - Error fixups ([`c5fba48`](https://github.com/fonttools/fontspector/commit/c5fba480c620ad99f9e4842900dc6879070a09a7))
    - Another check ([`172fea4`](https://github.com/fonttools/fontspector/commit/172fea494a2aef8530c9418c17f3a45d14ee6544))
    - A bunch more checks ([`c47194b`](https://github.com/fonttools/fontspector/commit/c47194b6132888d7a6e2372aff68c430dc909ffe))
    - Slant direction check ([`174c9a9`](https://github.com/fonttools/fontspector/commit/174c9a9831ae1476ee9ff89de1d9360a2aba0ab3))
    - Plus register some checks we forgot... ([`c52ca71`](https://github.com/fonttools/fontspector/commit/c52ca7144bae331e214e957151b06affdc9c16a4))
    - Another stat check ([`2fe9d95`](https://github.com/fonttools/fontspector/commit/2fe9d95670a75a10fbf2e124d5e4342cdf8011b3))
    - Mild speed improvement ([`c65ba86`](https://github.com/fonttools/fontspector/commit/c65ba8611d3f2d6e2a609cb0b0b2e5cde8a3bf24))
    - Rework Python bridge ([`e357d73`](https://github.com/fonttools/fontspector/commit/e357d73000b82b71ee93f28f71c5b16c5ca819d1))
    - Port another seven opentype checks ([`f11d58a`](https://github.com/fonttools/fontspector/commit/f11d58a7569cf32a15091880901923c49b62d534))
    - Empty result is a pass ([`c4cff3b`](https://github.com/fonttools/fontspector/commit/c4cff3b51774733b19e6cb83d9e6390e75ef284d))
    - Merge pull request #10 from felipesanches/more_checks_2024_sep_20 ([`8cfb898`](https://github.com/fonttools/fontspector/commit/8cfb898458a69666f439676be4d02e7f115bf7a0))
    - Code-tests for opentype/code_pages ([`77f0008`](https://github.com/fonttools/fontspector/commit/77f00085df2b7422c22f2f1e19707d2f2957065d))
    - Added code-tests for opentype/name/empty_records ([`432d0e3`](https://github.com/fonttools/fontspector/commit/432d0e3b9b47ab719499d7d13da28cf7976a6826))
    - Comment out unfinished check ([`cf856a1`](https://github.com/fonttools/fontspector/commit/cf856a183aa29344ef67384068b6f894998fb819))
    - Fixup ([`d5389fb`](https://github.com/fonttools/fontspector/commit/d5389fba16ed6dacea06ffba4487da12dc3db736))
    - Some name checks ([`12a4163`](https://github.com/fonttools/fontspector/commit/12a4163175d185d20568a982d6045a96f8a187ee))
    - Glyf table checks ([`0ef8110`](https://github.com/fonttools/fontspector/commit/0ef81104a58d51bf4c1adc959e45240e7d6aaaec))
    - Panose_familytype ([`2d10caf`](https://github.com/fonttools/fontspector/commit/2d10cafd4f35b31cdc2559d5f6078b174cc89fea))
    - Clippy ([`1a9d3b4`](https://github.com/fonttools/fontspector/commit/1a9d3b44c85bafd9c4e3ca903d7b07a8b037f639))
    - Merge pull request #9 from felipesanches/a_few_additional_ports_of_checks ([`16bc0b0`](https://github.com/fonttools/fontspector/commit/16bc0b01713e1ace3cf5aade9415614a2a39c488))
    - Split the registering of checks between opentype and universal profiles ([`a6a5e35`](https://github.com/fonttools/fontspector/commit/a6a5e3553aa6f1cc4f0a37a61334af984a6dc155))
    - New check: 'opentype/code_pages' ([`a2eb17c`](https://github.com/fonttools/fontspector/commit/a2eb17c953cf8fc634ca496b89d0a00dee747d36))
    - More checks! ([`65d31a3`](https://github.com/fonttools/fontspector/commit/65d31a31feea5b48e853d1962b2c122b65d79a6f))
    - Implement three more checks ([`6264892`](https://github.com/fonttools/fontspector/commit/6264892c82030579f178ca5421f36811589b0a86))
    - Merge pull request #6 from felipesanches/new_check_ids ([`4fdc7c5`](https://github.com/fonttools/fontspector/commit/4fdc7c52a7582dbc984f89d8d0b35f6a58748cbd))
    - Reorganization of profiles ([`d48de7a`](https://github.com/fonttools/fontspector/commit/d48de7a018f9b46ebf44fc03f6a3ce3d4ae486c4))
    - Update check-ID following FontBakery's new naming scheme ([`64e3e5d`](https://github.com/fonttools/fontspector/commit/64e3e5d452fec3f6c86cff9f34e33816951af3d5))
    - Another stat check ([`4ab581e`](https://github.com/fonttools/fontspector/commit/4ab581eb8cfeb8aebd9f7e3110b1334d7f5a2874))
    - Merge pull request #2 from felipesanches/new_check_arabic_spacing_symbols ([`e49cfed`](https://github.com/fonttools/fontspector/commit/e49cfed72bf775ee70d0abce5621a33c5a1cd299))
    - Simplify ([`c19cb45`](https://github.com/fonttools/fontspector/commit/c19cb45d6cb7a19c7272a81b00d3da831f4cd2bd))
    - Syntax and type fixes ([`d5082b2`](https://github.com/fonttools/fontspector/commit/d5082b25bb24c7dc5d811d670aa1f9c05f8b21c1))
    - Run rustfmt ([`fd0cbff`](https://github.com/fonttools/fontspector/commit/fd0cbffdbd2cc883e873f07cc0fad2ed4a7b6ba7))
    - Check that Arabic spacing symbols aren't classified as marks ([`dd4af2c`](https://github.com/fonttools/fontspector/commit/dd4af2c5e4631c1a1cba8815bb7368b346c23d8e))
    - A couple more checks ([`b8c42b4`](https://github.com/fonttools/fontspector/commit/b8c42b42a140065f264918c7ad1e9e8f42b128a5))
    - Move to the hellish procmacro ([`20d9a48`](https://github.com/fonttools/fontspector/commit/20d9a48838d57250cac9e84c8d7e00ac6359b4bd))
    - More universal/opentype checks ([`f5750bd`](https://github.com/fonttools/fontspector/commit/f5750bdf9cdfcf5b1e5fefb76bc34a600046b488))
    - Fencepost error ([`8f4e609`](https://github.com/fonttools/fontspector/commit/8f4e60982e9fffd5aebb145205d352b9be478bec))
    - Regexes are slow, use optimised glyph name access ([`7ba0913`](https://github.com/fonttools/fontspector/commit/7ba09133812a73d425dd35b1536e1fbdd811bdd2))
    - Checks for correctness of axis ranges ([`fc1c923`](https://github.com/fonttools/fontspector/commit/fc1c9238904fcef076689da65f2f402e24393dfb))
    - Space name checks ([`8735cea`](https://github.com/fonttools/fontspector/commit/8735cea7aa45490624dc204901f57c88e8108077))
    - Valid/unique glyph names check ([`dcbe80f`](https://github.com/fonttools/fontspector/commit/dcbe80f504e1105813454f0b0ea9e0d23ca18c59))
    - Make check implementation (one/all) an enum ([`d57b5c8`](https://github.com/fonttools/fontspector/commit/d57b5c8a08433ecb0ac60330c35df94a91461541))
    - Improve error/skip story, add fvar regular coords check ([`c23b8b0`](https://github.com/fonttools/fontspector/commit/c23b8b0eae9f7f97a15c2d70092196ab1175fe9b))
    - Tidy up dependencies ([`395112f`](https://github.com/fonttools/fontspector/commit/395112f646b53d446dd082174026fa3ce381f095))
    - Make checks serializable, add check flags ([`c4996e0`](https://github.com/fonttools/fontspector/commit/c4996e08b590d3710763c117b99d9df61b631e3e))
    - Rearrange run result struct, add subresult codenames/severity ([`2d99a2b`](https://github.com/fonttools/fontspector/commit/2d99a2b760b43d7cdf4630800d25493e0d7485a1))
    - Add configuration and check context ([`caeb4b7`](https://github.com/fonttools/fontspector/commit/caeb4b7478a4a51bd5130fe85eb7043758e2236d))
    - Improve display ([`27c29fd`](https://github.com/fonttools/fontspector/commit/27c29fdfe1ee02e8dc337e9542c288ca93efc0cb))
    - Merge pull request #5 from felipesanches/rationales_not_optional ([`ee113d9`](https://github.com/fonttools/fontspector/commit/ee113d98a0cb146a764163c6afeacae05f0ece9f))
    - Merge branch 'main' into rationales_not_optional ([`37122c3`](https://github.com/fonttools/fontspector/commit/37122c334183fa689fbe4f5617b1ca24e6abb95c))
    - Be (slightly) more grown-up about error handling ([`2818a76`](https://github.com/fonttools/fontspector/commit/2818a764da76b9acc2c33127cb156238dca970c1))
    - Rationale and proposal fields are not optional ([`752d559`](https://github.com/fonttools/fontspector/commit/752d5593f3c5a345a781f8b76e5907607bda7dbd))
    - Built-in profiles shouldn't pluginate ([`71cea65`](https://github.com/fonttools/fontspector/commit/71cea651e8556fa0ab1e119b25c39c6b52f0d1bd))
    - Add has_table utility ([`b7f43d1`](https://github.com/fonttools/fontspector/commit/b7f43d1021693e7f87c273271df00c9e7941c14e))
    - Allow included profiles, make registering profile a Result ([`4d7a296`](https://github.com/fonttools/fontspector/commit/4d7a296a76c2717c895784d8d1e795a1740a3859))
    - Improve log messages ([`774a638`](https://github.com/fonttools/fontspector/commit/774a638bb974b087f48dbfbc624a0ea91b6ede6d))
    - Add fixes ([`248f457`](https://github.com/fonttools/fontspector/commit/248f457d99f5352940f287d2c75e2d8b540f7048))
    - Update fontread/write dependencies ([`83a2abc`](https://github.com/fonttools/fontspector/commit/83a2abcf0ce9c4a3a2fe6d3fd4fc5c28862a3824))
    - Make check registry a map ([`44aae7b`](https://github.com/fonttools/fontspector/commit/44aae7bdc987e6a01587fcfd38dabb5fdfdeadd8))
    - Use a prelude ([`fb66913`](https://github.com/fonttools/fontspector/commit/fb669139300ca7e671ee2af8b47ba8f9e6ccfdd3))
    - Tidy lots of things up, allow pluggable file types ([`1651816`](https://github.com/fonttools/fontspector/commit/1651816d634137e319925acb9dc33da66ccf38e9))
    - Rename workspace members ([`f97a39a`](https://github.com/fonttools/fontspector/commit/f97a39a80faf667006de20741f14e7736c5a966c))
</details>

