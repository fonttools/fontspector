# Release management

We're still working this out, but...

* Run `python3 scripts/publishable.py` to check that dependencies on local crates
  have explicit version requirements that accept the target crate version. The
  script prints the publishable crates in dependency order, and only if all
  checks pass. CI runs the same check on every commit; requirements that are
  merely behind the target version are reported as warnings, because `cargo
  smart-release` only rewrites requirements that would stop matching.
* `python3 scripts/publishable.py --fix` uses `cargo upgrade` to tighten stale
  requirements to the local crate versions; dependencies with no version at all
  are given one directly in the manifest. Re-run without `--fix` to confirm.
* `python3 scripts/publishable.py --published` also compares each crate with its
  published version on crates.io. A workspace dependency change (such as
  bumping `skrifa` in `[workspace.dependencies]`) rewrites the manifest every
  inheriting crate would publish, but leaves their own directories untouched, so
  `cargo smart-release` does not republish them. Those crates are reported, and
  `--published --fix` gives each a patch bump so it is republished in the same
  release. The release workflow runs this before creating the release.
* Install `cargo-smart-release`
* Release dependencies of fontspector with:

    cargo smart-release fontspector-checkhelper fontspector-profile-opentype fontspector-profile-googlefonts fontspector-profile-universal --no-changelog-preview --allow-fully-generated-changelogs --allow-empty-release-message --execute --update-crates-index --no-changelog-github-release

* Manually bump the fontspector-cli version (since there are unlikely to be code changes)
* Run `cargo smart-release fontspector --execute`; add release message; run it again.
