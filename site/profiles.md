# Formatting profiles

[Compare settings by profile](options.md). Start with a profile and keep only the exceptions in your project file.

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
| `wirelace` | Keep concatenation rows and align operators, parameter commas and struct values | [Struct values](examples/declarations.md#parameters-and-struct-values) |
| `lowrisc` | Use trailing instance commas and compact single statements with a lowRISC-oriented style | [Connections](examples/instances.md#named-connections) |
| `preserve` | Keep manual list breaks and infer groups under ordinary comments | [Groups](examples/regions.md#indentation-under-ordinary-comments) |
| `compact` | Minimize alignment padding and keep short statements inline | [Branches](examples/statements.md#branch-and-loop-bodies) |

The `lowrisc` profile is a starting point for layout. Review the
[lowRISC guide](https://github.com/lowRISC/style-guides/blob/master/VerilogCodingStyle.md)
for design and naming rules.

[Set different profiles for files and directories](paths.md).

## Settings in each profile

These tables show the settings each profile changes. Copy individual keys
into the corresponding sections of your project file.
Omitted options use the [formatter defaults](configuration.md#configuration).
If you started with `--init --full`, remove any explicit settings that
should come from your profile.
