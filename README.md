# WireLace

WireLace formats Verilog and SystemVerilog. It aligns ports, signals,
connections and assignments, preserves expression breaks, and checks that
the preprocessor sees equivalent tokens before writing a file.

[Try WireLace in your browser](https://bigyin1.github.io/wirelace/playground/) ·
[Find a formatting rule](https://bigyin1.github.io/wirelace/gallery/) ·
[Compare options](https://bigyin1.github.io/wirelace/options/)

## Installation

Download a [native archive](https://github.com/Bigyin1/wirelace/releases/latest)
for your platform, verify it against `SHA256SUMS`, and place the executable
on your PATH.

With Python 3.10 or newer, install the same command from PyPI.

```sh
python -m pip install wirelace
wirelace --version
```

## Run locally

Building from source requires Rust 1.100 or newer.

```sh
cargo build --locked --release
export PATH="$PWD/target/release:$PATH"
wirelace --style
wirelace --init
wirelace --diff rtl/
wirelace --check -j 4 -F rtl/files.f
wirelace rtl/top.sv
wirelace - < rtl/top.sv
```

Files are updated in place. Both `--check` and `--diff` leave them alone and
return a nonzero status if a file would change. Use `-` alone to read stdin.
Directory walks include .v, .vh, .sv, and .svh and respect .gitignore.
With no inputs, WireLace walks the config directory or the enclosing Git
repository. Outside either, pass an explicit path.

`-f` resolves list entries from the working directory. `-F` resolves them
from the list's directory. Nested lists, quotes, environment variables,
comments, +incdir+ and +define+ are accepted. Only the files are formatted.
`-j 0` uses available CPU cores. Set `WIRELACE_JOBS` to change the default.

## Style and configuration

WireLace looks for `wirelace.toml` from the working directory up to the Git
root. Use `--config PATH` to choose another file. Exclusions are relative to
the config directory and also apply to files named explicitly.

```toml
[fmt]
width = 100
indent = 2
max-pad = 12
exclude = ["vendor", "rtl/generated/**"]
```

```systemverilog
module bridge (
  // > Clocks
    input logic clk_i ,
  // > AXI
    // > AW
      input  logic awvalid_i ,
      output logic awready_o
);
endmodule
```

Use `// > Heading` to group related declarations. To recognize groups under
ordinary comments by indentation, place `// wirelace: regions` on its own line before the
first module. Put `// wirelace: skip` directly above an item to preserve its layout.

Run `wirelace --init --full` for a commented configuration with all options.
The short `wirelace --init` template keeps the same defaults. Both commands
protect an existing file. Run `wirelace --style` for the bundled
[formatting guide](docs/formatter.md#project-options).

Choose a profile in `[fmt]`. Explicit keys take precedence regardless of
order. Omitting `profile` preserves the usual defaults.

```toml
[fmt]
profile = "wirelace"
width = 120

[fmt.instances]
close-max-pad = 16

[fmt.expressions]
align-indices = false
```

Keep general settings in `[fmt]`. Move any old flat style keys to the
[corresponding sections](docs/formatter.md#project-options) before running
WireLace. The CLI reports a suggested replacement for each obsolete key.
Use the same sections below `[[fmt.overrides]]` for path-specific settings.

Run `wirelace --show-config rtl/bridge.sv` to print the effective TOML
for a path, including its profile and matching overrides. The file need
not exist. The `wirelace` profile keeps manual breaks in concatenations.
Set `concat-layout = "compact"` in `[fmt.lists]` to join short rows.

Try a profile with `wirelace --config examples/wirelace.toml --diff top.sv`.

- [WireLace](examples/wirelace.toml) aligns case bodies, ternary operators
  and trailing commas in parameters and struct values.
- [lowRISC-oriented](examples/lowrisc.toml) uses trailing instance commas and
  compact single statements.
- [Preserve](examples/preserve.toml) keeps manual list breaks and infers
  existing comment regions from indentation.
- [Compact](examples/compact.toml) minimizes padding and keeps short
  statements inline.

## Documentation site

[Compare the profiles on RTL examples](https://bigyin1.github.io/wirelace/gallery/).
The site follows `main`. Check `wirelace --style` for the options in your
installed version.

The playground runs a single-file build of the formatter in a Web Worker.
It reads the CLI presets and formats the source locally. With Rust, Node 22 or later and
[uv](https://docs.astral.sh/uv/) installed, build the Zensical site with

```sh
rustup target add wasm32-unknown-unknown
npm --prefix site ci --ignore-scripts
bash scripts/site.sh
```

The generated site lives in `site/build/`.
Use `bash scripts/site.sh serve` to preview it locally. The script runs each
sample through the built CLI and checks the result with a second pass.
Edit `site/samples/` and `site/catalog.toml` together. The catalog supplies
navigation, option links, examples and search shortcuts. After building, run
`node site/check-playground.mjs` with Node 22 or later to compare the browser
worker against the native CLI. Run `uv run --project site --with pytest pytest
site/test_generate.py` for catalog tests. Pull requests build the site.
GitHub Actions deploys the site from `main` to GitHub Pages.

## Development

Run `cargo test --locked --workspace`, `cargo fmt --all -- --check` and
`cargo clippy --locked --workspace --all-targets -- -D warnings`. Optional
corpus tests use `bash scripts/fetch-corpus.sh`. This pins the grammar benchmark
in `corpus/` and additional formatter inputs in `corpus-rtl/` (Caliptra, VeeR EL2,
Vortex, CV32E40P, CVFPU, Ara and BlackParrot). OpenTitan is in the first set.
Run `cargo test --release --locked -p wirelace-fmt corpus_ -- --nocapture`
to check both sets for token preservation and second-pass stability. The
small layout regressions in `tests/data/rtl` run without downloads.

See [packaging](docs/packaging.md)
for native and Python artifacts.

## Origin and license

Derived from [Astli](https://github.com/fischeti/astli) by Tim Fischer and
contributors.

Distributed under [MIT](LICENSE-MIT) OR [Apache-2.0](LICENSE-APACHE).
