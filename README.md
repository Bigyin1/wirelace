# WireLace

WireLace formats Verilog and SystemVerilog. It aligns ports, signals,
connections and assignments, preserves expression breaks, and checks that
the preprocessor sees equivalent tokens before writing a file.

## Installation

Download a [native archive](https://github.com/Bigyin1/wirelace/releases/latest)
for your platform, verify it against `SHA256SUMS`, and place the executable
on your PATH. For CentOS 7 x86-64, use the `centos7-x86_64` archive.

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
ordinary comments by indentation, place `(* wirelace_regions *)` before the
first module. Use `(* wirelace_skip *)` to preserve hand-formatted items.

See the [formatting guide](docs/formatter.md) for comment regions, alignment
and layout rules. The same rules ship inside the binary.

## Development

Run `cargo test --locked --workspace`, `cargo fmt --all -- --check` and
`cargo clippy --locked --workspace --all-targets -- -D warnings`. Optional
corpus tests use `scripts/fetch-corpus.sh`. See [packaging](docs/packaging.md)
for native and Python artifacts.

## Origin and license

Derived from [Astli](https://github.com/fischeti/astli) by Tim Fischer and
contributors.

Distributed under [MIT](LICENSE-MIT) OR [Apache-2.0](LICENSE-APACHE).
