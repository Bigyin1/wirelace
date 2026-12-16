# WireLace

WireLace is a SystemVerilog and Verilog formatter written in Rust. Optimize for
reading RTL. Corresponding signals should be easy to compare, small edits
should have local effects, and the result must keep its meaning on every
preprocessor branch.

## Find the relevant code

- Start with [the formatter guide](docs/formatter.md) for the style and the
  document printer. [The README](README.md) describes the command.
- Follow the crates from text and spans (`wirelace-text`) to tokens and rowan
  nodes (`wirelace-syntax`), directives (`wirelace-preproc`), the syntax tree
  (`wirelace-parse`) and layout (`wirelace-fmt`). The binary in `crates/cli`
  discovers inputs, resolves configuration and handles files and stdin.
  `wirelace-testing` provides test fixtures and the corpus walker.
- In the formatter, syntax rules build documents. The printer decides line
  breaks. The alignment pass pads columns in the resulting rows. Comment
  placement and region boundaries have their own code. Fix a decision where
  it belongs. Keep helpers focused and reuse the table and list machinery.
- Explain the reason for a subtle rule in a short comment. Keep session
  history and local paths out of the sources.

## Layout invariants

- Preserve tokens, comments, directive order, macro calls, escaped identifiers
  and skipped text. Keep the transparency check intact. Reformatting the
  result must be byte-for-byte stable.
- Match syntax roles. Do not rely on signal names, a particular IP block
  or a regex over printed source. Avoid expanding macros to guess layout.
- Keep optional padding bounded by the appropriate settings and line width.
  Check short, overlong and wrapped neighbors, blank lines, nested regions,
  trailing comments, missing cells and conditional branches. Test the
  disabled case too. Use `(* wirelace_skip *)` for hand-laid tables.
- Review actual before and after examples, including where a column starts
  and stops. A whitespace-only change can still make a signal hard to find.

## Verify the change

- Reproduce a bug with a small original example. Use a paired `.sv` and
  `.out` under `crates/wirelace-fmt/tests/data` for default output.
  `UPDATE_EXPECT=1 cargo test -p wirelace-fmt --test it snapshots` can
  rewrite unrelated snapshots. Inspect every diff. Use integration tests for
  options, cross-profile behavior and CLI errors.
- Run `cargo fmt --all -- --check`,
  `cargo clippy --locked --workspace --all-targets -- -D warnings`,
  `cargo test --locked --workspace`, `cargo doc --locked --workspace --no-deps`,
  `cargo build --locked` and `bash scripts/check-wirelace.sh "$PWD/target/debug/wirelace"`.
- For changes affecting real designs, `bash scripts/fetch-corpus.sh` fetches
  pinned sources into ignored directories. Run
  `cargo test --release --locked --workspace corpus_ -- --nocapture`.
  Check the log for skips. Keep third-party sources and scratch examples
  outside commits. Use copies for in-place trials. Compare repeated runs of
  the same release build, inputs and worker count when measuring performance.
- Keep built-in profiles, config templates, CLI tests, guide, README and
  examples consistent. Run `bash scripts/site.sh` for the strict Zensical
  build. Edit the sources and samples. Generated pages are disposable.
  Check light and dark themes and narrow screens when changing presentation.

## Delivery

Use topic branches and reviewed pull requests. Preserve unrelated work.
Use Conventional Commits and mark incompatible changes against the last
release, including config syntax or changes to previously valid output
that can fail `--check`. See [packaging](docs/packaging.md) for release-plz,
wheels and archives. Keep version bumps, tags, publishing and deployment
separate from ordinary feature work. They require explicit authorization.
