# Packaging WireLace

The workspace version in `Cargo.toml` is shared by all crates and
maturin. Internal crates are private. On a clean release preparation branch,
`release-plz update` uses Git history and the settings in `release-plz.toml`
to prepare version and changelog edits for review. Review the Cargo lockfile
and changelog together. The tag convention is `vX.Y.Z`.

## Local macOS ARM64 example

Run from the root with maturin 1.9 or later in the 1.x series.

```sh
(cd crates/cli && maturin build --locked --profile dist --out ../../dist)
(cd crates/cli && maturin sdist --out ../../dist)
bash scripts/archive.sh macos-aarch64 dist/wirelace-*-macosx*.whl dist
```

The versioned platform archive contains the native executable, README and
licenses. The shorter `wirelace-X.Y.Z.tar.gz` is the Python source distribution.
Install a local wheel with `python -m pip install path/to/wheel.whl`.
For a native-only build with cargo-dist 0.34.0 use `dist plan` and
`dist build --artifacts=local --target aarch64-apple-darwin` on macOS ARM64.
See `dist-workspace.toml` for other native Rust targets.

## Automation

Run **Prepare release PR** in GitHub Actions on `main` to open or update
a release PR. The `release-plz` configuration reads Git tags and commits,
updates the shared version and changelog, and skips crates.io. The workflow
leaves approval, merging and tagging to the maintainer. If the bot PR has
no CI run, dispatch **CI** on the PR branch before review.

Run **Build and release WireLace** manually to test a branch without publishing.
The workflow builds seven wheels and native tarballs, plus the Python source
distribution. Targets cover glibc and musl Linux on x86-64 and ARM64, CentOS 7
x86-64, macOS ARM64 and Windows x64. The CentOS check runs both the standalone
executable and the wheel with Python 3.10 on glibc 2.17.

## Publishing a release

1. Review the CLI version, lockfile and changelog in a release PR. The
   changelog section must start with `## [X.Y.Z]`.
2. After approval and integration, verify CI and the exact commit on `main`.
   Push a new annotated `vX.Y.Z` tag for that commit to `Bigyin1/wirelace`.
3. The tag starts the same build. CI verifies the commit belongs to `main`
   and the tag matches the package version. It publishes the native archives
   and `SHA256SUMS` to GitHub Releases, then the wheels and sdist to PyPI.
4. Verify the release assets and install the exact version from PyPI.
   If a publish job fails, fix the cause and rerun only failed jobs.
   Keep the original tag and any published distributions intact.

Configure a PyPI trusted publisher for project `wirelace`, repository
`Bigyin1/wirelace`, workflow `package.yml`, and environment `pypi`.
For token-based publishing, the job also accepts the GitHub Actions secret
`PYPI_API_TOKEN` or `PYPI_TOKEN`. A configured token takes precedence.
