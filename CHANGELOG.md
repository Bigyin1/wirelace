# Changelog

## [Unreleased]

## [0.4.0](https://github.com/Bigyin1/wirelace/compare/v0.3.0...v0.4.0) - 2026-12-21

### ⚠️ Breaking changes

- Files with indented comment groups may need one formatting pass before `wirelace --check` succeeds. Preview affected files with `wirelace --diff rtl/`. Existing configuration files and WireLace attributes remain supported.

### ✨ Added

- Put `// wirelace: regions` on its own line before the first design unit to recognize existing indentation under ordinary comments throughout the file.
- Put `// wirelace: skip` directly above a declaration or statement to preserve its internal layout.
- Group a complete conditional under a heading. WireLace indents the directives one level and the code in each branch one more level.

### 🐛 Fixed

- Preserve nested groups that start with a module instance or a `generate` block, including implicit generate loops, conditions and cases.
- Keep inner headings and conditional directives from ending the enclosing group. Preserve the layout on subsequent formatting passes.

### 📚 Documentation

The [live editor](https://bigyin1.github.io/wirelace/playground/) formats as you type. It wraps long lines on screen without changing copied text. Choose from six examples or open any of the 32 examples in the [formatting guide](https://bigyin1.github.io/wirelace/gallery/).

Install with `python -m pip install --upgrade wirelace==0.4.0` or download a native archive below and verify it against `SHA256SUMS`.

## [0.3.0](https://github.com/Bigyin1/wirelace/compare/v0.2.0...v0.3.0) - 2026-12-16

### ⚠️ Breaking changes

- Move flat style settings into sections of `wirelace.toml`. For example, replace `instance-commas = "leading"` in `[fmt]` with `commas = "leading"` in `[fmt.instances]`. The [migration table](https://bigyin1.github.io/wirelace/sections/) lists the new keys.
- The `wirelace` profile now keeps manual line breaks in concatenations. Use `concat-layout = "compact"` in `[fmt.lists]` to join short rows. Without a profile the default remains compact.
- Alignment changes may affect `wirelace --check`. Preview the changes with `wirelace --diff rtl/` before reformatting.

### ✨ Added

- Choose profiles and formatting options per directory or file with ordered `[[fmt.overrides]]` rules. Inspect the resolved TOML with `wirelace --show-config rtl/bridge.sv`. Editors can select the same rules using `wirelace --stdin-filename rtl/bridge.sv -`.
- Align matching operators in adjacent RTL expressions, decimal indices on dotted fields, part selects, ternary expressions and immediate assertions. Adjust alignment for structure members, modports and closing parentheses on named connections.
- [Try WireLace in the browser](https://bigyin1.github.io/wirelace/playground/) or [search the examples](https://bigyin1.github.io/wirelace/gallery/) by option, syntax or topic.

### 🐛 Fixed

- Keep macro connections, typedefs and parameters inside their comment groups and format items in explicit generate regions.
- Align mixed assignment operators on the equals sign and align concatenation values after leading commas.
- Keep wrapped macro arguments, trailing separators and nested concatenations stable across formatting passes.

Install with `python -m pip install --upgrade wirelace==0.3.0` or download a native archive below and verify it against `SHA256SUMS`.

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
