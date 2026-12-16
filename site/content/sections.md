# Moving to sections

Keep `profile`, `width`, `indent`, `max-pad` and `exclude` under `[fmt]`.
Move each style option into its section. WireLace rejects the old flat
spellings. In particular, the project padding limit and the expression
limit belong in different tables.

```toml title="wirelace.toml"
[fmt]
profile = "wirelace"
max-pad = 12

[fmt.expressions]
max-pad = 24

[fmt.instances]
commas = "leading"
close-max-pad = 16

[[fmt.overrides]]
files = ["rtl/legacy"]
[fmt.overrides.instances]
commas = "trailing"
```

The legacy directory keeps the same closing limit. Its rule changes
only the placement of commas. See [settings by path](paths.md).

## Key lookup

| Old key in `[fmt]` | Section | Key |
| --- | --- | --- |
| `infer-regions` | `[fmt.regions]` | `infer` |
| `region-alignment` | `[fmt.regions]` | `alignment` |
| `align-semicolons` | `[fmt.declarations]` | `align-semicolons` |
| `align-port-commas` | `[fmt.declarations]` | `align-port-commas` |
| `align-parameter-commas` | `[fmt.declarations]` | `align-parameter-commas` |
| `instance-commas` | `[fmt.instances]` | `commas` |
| `instance-alignment` | `[fmt.instances]` | `alignment` |
| `pad-empty-connections` | `[fmt.instances]` | `pad-empty-connections` |
| `expression-max-pad` | `[fmt.expressions]` | `max-pad` |
| `align-operators` | `[fmt.expressions]` | `align-operators` |
| `ternary-alignment` | `[fmt.expressions]` | `ternary-alignment` |
| `single-statement` | `[fmt.statements]` | `single-statement` |
| `case-alignment` | `[fmt.statements]` | `case-alignment` |
| `concat-layout` | `[fmt.lists]` | `concat-layout` |
| `pattern-layout` | `[fmt.lists]` | `pattern-layout` |
| `pattern-alignment` | `[fmt.lists]` | `pattern-alignment` |
| `align-pattern-commas` | `[fmt.lists]` | `align-pattern-commas` |

For a single ternary in adjacent assignments, set
`inline-ternary-alignment` under `[fmt.expressions]`. The setting
`ternary-alignment` in the same section applies to chains.
