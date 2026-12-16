# Formatting profiles

Start with a profile and keep only the exceptions in your project file.

```toml title="wirelace.toml"
[fmt]
profile = "wirelace"
width = 120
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

## Settings in each profile

These tables come from the same files compiled into the CLI.
Omitted options use the [formatter defaults](reference.md#configuration).
If you started with `--init --full`, remove any explicit settings that
should come from your profile.
