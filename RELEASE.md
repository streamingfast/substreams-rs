## Release Process

Releases go through CI: the `Draft release` and `Publish release` workflows (backed by
[sfreleaser](https://github.com/streamingfast/sfreleaser) actions) do the checks, tagging and crates.io publishing. A
release is a pull request to `develop` that bumps the version and finalizes the changelog.

### Instructions

1. Create a branch **in this repository** (not from a fork, the workflows skip fork pull requests) from `develop`.
2. Bump the version, replacing `0.8.1` below by your real version (a pre-release is e.g. `0.8.1-rc.2`):

   ```bash
   export version=0.8.1

   sd '^version = ".*?"$' "version = \"${version}\"" Cargo.toml
   sd 'version = ".*?",' "version = \"${version}\"," Cargo.toml
   sd '## (Next|Unreleased)' "## [${version}](https://github.com/streamingfast/substreams-rs/releases/tag/v${version})" CHANGELOG.md

   # Updates Cargo.lock and checks everything still passes, change 'aarch64-apple-darwin' to fit your own platform!
   cargo test --target aarch64-apple-darwin
   ```

   Requires [sd](https://github.com/chmln/sd). The `substreams-macro` dependency version in `Cargo.toml` must be bumped
   too (the second `sd` command does it).

3. Commit (`git add -A . && git commit -m "Preparing release of ${version}"`) and open a pull request to `develop`.
4. `Draft release` runs on the pull request (it triggers when `CHANGELOG.md` changes), detects it is a release and
   verifies the version is bumped consistently and prepares a draft release.
5. Merge the pull request. `Publish release` runs on merge: it creates the `v${version}` tag and the GitHub release,
   then publishes `substreams-macro` and `substreams` to crates.io using trusted publishing. **Publishing is
   irreversible.**

If the publish step fails part way, re-run `Publish release` manually from the Actions tab (`workflow_dispatch`) with
the release tag, e.g. `v0.8.1`.
