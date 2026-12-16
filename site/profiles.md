# Formatting profiles

Start with a profile and keep only the exceptions in your project file.

```toml title="wirelace.toml"
[fmt]
profile = "wirelace"
width = 120

[fmt.declarations]
align-parameter-commas = false
```

Explicit keys always win, including `false` and `0`. Their order in the file
doesn't matter. Removing the profile keeps the ordinary formatter defaults
and any explicit settings. Indentation uses spaces in every profile.

| Profile | Where to start | Example |
| --- | --- | --- |
| `wirelace` | Align operators, parameter commas and fields of multiline struct values | [Struct values](gallery.md#parameters-and-struct-values) |
| `lowrisc` | Use trailing instance commas and compact single statements with a lowRISC-oriented style | [Connections](gallery.md#named-connections) |
| `preserve` | Keep manual list breaks and infer groups under ordinary comments | [Groups](gallery.md#indentation-under-ordinary-comments) |
| `compact` | Minimize alignment padding and keep short statements inline | [Branches](gallery.md#branch-and-loop-bodies) |

The `lowrisc` profile is a starting point for layout. Review the
[lowRISC guide](https://github.com/lowRISC/style-guides/blob/master/VerilogCodingStyle.md)
for design and naming rules.

## Settings by path

Use one `[[fmt.overrides]]` table per rule. Write rules after the global
settings. Relative paths start at the directory containing the selected
configuration, including when you use `--config`.

```toml
[fmt]
profile = "wirelace"
width = 120
exclude = ["rtl/generated"]

[[fmt.overrides]]
files = ["rtl/legacy", "sim/**/*.sv"]
profile = "preserve"

[[fmt.overrides]]
files = ["rtl/legacy/bridge.sv"]
indent = 4
```

Here the bridge uses the preserve profile, a width of 120 and four spaces
per indent. A directory name includes its descendants. Use `rtl/*.sv`
for one level or `rtl/**/*.sv` for all levels. Each matching rule applies
in order. The last selected profile supplies the defaults. Explicit options
from the project and matching rules take precedence, with later values
winning. Keep `exclude` global. Files outside the configuration directory
use the project settings.

For editor input use `wirelace --stdin-filename rtl/legacy/bridge.sv -`.
The name is relative to the working directory and need not exist. Config
discovery still starts at the working directory. Excluded input passes
through unchanged. Plain `wirelace -` uses global settings.

## Settings in each profile

These tables come from the same files compiled into the CLI.
Omitted options use the [formatter defaults](reference.md#configuration).
If you started with `--init --full`, remove any explicit settings that
should come from your profile.
