# Release management

We're still working this out, but...

* Run `python3 scripts/publishable.py` to check that dependencies on local crates
  have explicit version requirements matching the target crate versions. The
  script prints the publishable crates only if all checks pass.
* `python3 scripts/publishable.py --fix` uses `cargo upgrade` to update stale
  requirements to the local crate versions; dependencies with no version at all
  are given one directly in the manifest. Re-run without `--fix` to confirm.
* Install `cargo-smart-release`
* Release dependencies of fontspector with:

    cargo smart-release fontspector-checkhelper fontspector-profile-opentype fontspector-profile-googlefonts fontspector-profile-universal --no-changelog-preview --allow-fully-generated-changelogs --allow-empty-release-message --execute --update-crates-index --no-changelog-github-release

* Manually bump the fontspector-cli version (since there are unlikely to be code changes)
* Run `cargo smart-release fontspector --execute`; add release message; run it again.
