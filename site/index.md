---
title: Overview
description: "WireLace is a Verilog and SystemVerilog formatter written in Rust. Format a file, check a directory in CI or use an existing RTL filelist."
hide:
  - toc
---

# WireLace

A Verilog and SystemVerilog formatter in one binary, written in Rust.
WireLace formats a single module, a directory of RTL or the files in a
simulator filelist.

[Try WireLace in your browser](playground.md){ .md-button .md-button--primary }
[All options](options.md){ .md-button }

<!-- finder -->

```sh
wirelace rtl/top.sv           # Format one file in place
wirelace --diff rtl/          # Preview changes across a directory
wirelace --check -F rtl/top.f # Check the files in a filelist, for CI
wirelace - < rtl/top.sv       # Write the formatted module to stdout
```

Run `wirelace` in a Git repository without arguments and it finds the files
itself. An optional `wirelace.toml` sets the formatting rules and excludes
files such as generated RTL. When WireLace finds that file, it starts the
directory walk there.

!!! tip "Compare profiles on the same module"
    Open the [rule finder](gallery.md) and switch between the input
    and the four [profiles](profiles.md). The site builds
    every example with the formatter and checks it again on a second pass.

## Core capabilities

**Declarations and instances**

- [Comment regions](examples/interfaces.md#axi-and-apb-ports) group related ports and
  signals. A heading for the AXI bus can contain a heading for each channel,
  so an editor with indentation folding can collapse either one.
- [Signal declarations](examples/declarations.md#multidimensional-signals) line up on
  their names even when a group mixes scalars and multidimensional arrays.
- [Named connections](examples/instances.md#named-connections) align on the parentheses.
  WireLace accepts both leading and trailing commas.

<!-- storage -->

**Statements and expressions**

- [Assignments](examples/statements.md#branch-and-loop-bodies) can share an operator
  column across adjacent `if` statements and `else if` arms.
- [Case items](examples/statements.md#case-arms), [ternary chains](examples/expressions.md#ternary-chains)
  and [struct values](examples/declarations.md#parameters-and-struct-values) have separate
  alignment settings.
- [Concatenations](examples/expressions.md#concatenations-and-replication) can keep the
  rows you wrote, including several entries on one line.

## How it works

WireLace parses each source file on its own. It lays out both sides of
an `` `ifdef `` and leaves [macro calls](examples/source.md#macros-and-conditional-ports)
where they appear. You can format a module without its include paths, macro
definitions or the modules it instantiates.

Before writing, WireLace checks that formatting preserves the preprocessor
tokens. If the check fails, it leaves that file alone. Use
`(* wirelace_skip *)` to keep a [hand-aligned table](examples/source.md#hand-aligned-tables)
as you wrote it.

The [formatting rules](style.md) follow the main branch. Run `wirelace --style`
for the rules in your installed version.

[Get started](start.md){ .md-button .md-button--primary }
