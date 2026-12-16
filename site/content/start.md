# Getting started

## Install

Install the native executable from [GitHub Releases](https://github.com/Bigyin1/wirelace/releases)
or use the [Python package](https://pypi.org/project/wirelace/) with Python 3.10 or later.

```sh
python -m pip install wirelace
wirelace --version
wirelace --style
```

If your installed version does not list profiles, build the documentation
version from source with Rust 1.100 or later.

```sh
git clone https://github.com/Bigyin1/wirelace.git
cd wirelace
cargo build --locked --release
export PATH="$PWD/target/release:$PATH"
```

## Format a file

Start with a preview. The last command rewrites the file.

```sh
wirelace --show-config rtl/bridge.sv
wirelace --diff rtl/bridge.sv
wirelace --check rtl/bridge.sv
wirelace rtl/bridge.sv
```

To print the result without touching the source, use standard input.

```sh
wirelace - < rtl/bridge.sv
```

## Set up the project

Run `wirelace --init` for a short template or `wirelace --init --full`
for a list of supported settings. Both protect an existing file.
For a [profile](profiles.md), a minimal file is enough.

```toml title="wirelace.toml"
[fmt]
profile = "preserve"
exclude = ["vendor", "rtl/generated/**"]
```

WireLace looks upwards from the working directory to the Git root.
Use `--config PATH` to select a file explicitly. Exclusions are relative to
the configuration directory.

## Editor integration

Run the formatter from the project root and send the buffer on standard
input. Use the current file path for overrides and exclusions.

```sh
wirelace --stdin-filename rtl/legacy/bridge.sv -
```

Use stdout as the replacement text only on success. Keep diagnostics
on stderr separate. See [settings by path](paths.md).

## Check a design in CI

```sh
wirelace --check -j 4 rtl/
wirelace --check -F rtl/files.f
```

`--check` and `--diff` exit with a nonzero status when files would change.
Use `-f` for paths relative to the working directory and `-F` for paths
relative to the list. Use `-j 0` for automatic parallelism.
See the [command reference](reference.md) for all flags.
