# WireLace

A standalone Verilog and SystemVerilog formatter. The Python package installs
the native `wirelace` executable. Requires Python 3.10 or later.

```sh
wirelace --style
wirelace --init
wirelace --diff rtl/
wirelace rtl/top.sv
wirelace --check -F rtl/files.f
```

Group declarations under `// > Heading`. Use `// wirelace: regions` on its own line before the
first module to recognize existing indented groups under ordinary comments.
Put `// wirelace: skip` directly above an item to preserve its layout.

Derived from [Astli](https://github.com/fischeti/astli) by Tim Fischer and contributors.
Licensed under MIT OR Apache-2.0.
