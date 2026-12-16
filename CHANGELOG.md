# Changelog

## [Unreleased]

## [0.2.0](https://github.com/Bigyin1/wirelace/compare/v0.1.0...v0.2.0) - 2026-12-16

### ✨ Added

- Choose a formatting profile in `wirelace.toml` with `profile = "wirelace"`, `"lowrisc"`, `"preserve"` or `"compact"`. Explicit settings override the profile. Existing configurations keep their previous defaults.
- Configure named connections, comment regions, single-statement branches, case items, ternary chains and multiline concatenations.
- Align trailing commas in module parameters and struct values independently. Use `expression-max-pad` to allow more padding in long expressions.
- Run `wirelace --init --full` to generate a documented configuration or `wirelace --style` to read the bundled guide.

### 📚 Documentation

Compare the four profiles and the default layout on 12 RTL examples in the [WireLace example gallery](https://bigyin1.github.io/wirelace/gallery/).

Install with `python -m pip install --upgrade wirelace==0.2.0` or download the native archive for your platform and verify it against `SHA256SUMS`.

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
