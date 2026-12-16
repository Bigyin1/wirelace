# Changelog

## [Unreleased]

## [0.1.1](https://github.com/Bigyin1/wirelace/compare/v0.1.0...v0.1.1) - 2026-12-16

### ✨ Added

#### cli

- resolve formatting profiles before explicit project settings
- read formatting options and generate a documented full config

#### fmt

- configure RTL alignment, comment regions and expression layout

### 📚 Documentation

- explain formatting options and add project examples

## [0.1.0](https://github.com/Bigyin1/wirelace/releases/tag/v0.1.0) - 2026-12-15

WireLace is a standalone Verilog and SystemVerilog formatter. It aligns
ports, declarations, assignments and module connections. Use `// > Heading`
to group related signals and fold nested sections in long RTL files.

- Format individual files, directories, stdin or filelists with `-f` and `-F`.
- Preview edits with `wirelace --diff` or check formatting in CI with `wirelace --check`.
- Run `wirelace --init` to create `wirelace.toml` and `wirelace --style` for the formatting rules.

Download the native archive for your platform and verify it against
`SHA256SUMS`.
For Python 3.10 or later, install with `python -m pip install wirelace==0.1.0`.
