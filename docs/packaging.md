# Packaging WireLace

The CLI version in `crates/cli/Cargo.toml` is shared by the binary and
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

CI checks formatting, Clippy, tests, docs and CLI behavior. The manually
dispatched **Build WireLace packages** workflow produces seven wheels, the
Python source archive and seven native tarballs with SHA-256 checksums.
It builds Linux glibc and musl on x86-64 and ARM64, CentOS 7 x86-64, macOS
ARM64 and Windows x64. Each tarball uses the executable from its matching
wheel. The CentOS check runs both distributions on glibc 2.17 with Python
3.10 for the wheel.

Download the native archives artifact, verify it with `sha256sum -c SHA256SUMS`,
and unpack the appropriate tarball. The workflows only build and test.
GitHub Releases, tag creation and publishing to PyPI are disabled.
