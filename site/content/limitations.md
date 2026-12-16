# Syntax and limitations

WireLace works on one Verilog or SystemVerilog file at a time. Browse
[design units](examples/basics.md), [types](examples/declarations.md),
[interfaces](examples/interfaces.md), [instances](examples/instances.md),
[statements](examples/statements.md) and [expressions](examples/expressions.md)
for examples checked against the formatter.

## Preprocessor branches

The formatter keeps directives in place and lays out each branch. It
does not expand a macro to discover port directions or follow includes to
find declarations. A separator next to a directive may have to stay where
it was written. See [conditional ports](examples/source.md#macros-and-conditional-ports).

## Alignment and wrapping

Blank lines, intervening comments and incompatible shapes can split a
column. Narrow lines may lose optional padding. Long literals, comments
and opaque text can exceed the requested width. See
[spacing and alignment](examples/general.md) and [all options](options.md).

## Unsupported constructs

A construct without a layout rule can retain its original text. WireLace
checks token preservation before writing. Run `wirelace --diff` to review
the result and use [the skip attribute](examples/source.md#hand-aligned-tables)
for hand-crafted tables. Use your normal compiler for design verification.
The complete modules on this site exercise formatting and have no simulation
or synthesis guarantees.
