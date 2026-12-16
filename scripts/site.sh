#!/usr/bin/env bash
# Build the documentation from the binary and presets in this checkout.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --quiet --locked --bin wirelace
binary="${CARGO_TARGET_DIR:-target}/debug/wirelace"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
profiles=(wirelace lowrisc preserve compact)
printf '[fmt]\n' > "$work/default.toml"

code_tab() {
    printf '=== "%s"\n\n    ```%s\n' "$1" "$2"
    sed 's/^/    /' "$3"
    printf '    ```\n\n'
}

render_example() {
    local sample="site/samples/$1.sv.in" profile config
    printf '## %s\n\n%s\n\n' "$2" "$3"
    for profile in "${profiles[@]}" default; do
        config="examples/$profile.toml"
        if [[ $profile == default ]]; then config="$work/default.toml"; fi
        "$binary" --config "$config" - < "$sample" > "$work/output.sv" 2>"$work/diagnostics" || {
            cat "$work/diagnostics" >&2
            exit 1
        }
        if [[ -s "$work/diagnostics" ]]; then
            echo "Unexpected diagnostic in $sample ($profile)" >&2
            cat "$work/diagnostics" >&2
            exit 1
        fi
        "$binary" --config "$config" --check - < "$work/output.sv" || {
            echo "Unstable output in $sample ($profile)" >&2
            exit 1
        }
        code_tab "$profile" systemverilog "$work/output.sv"
        if [[ $profile == wirelace ]]; then
            code_tab Input systemverilog "$sample"
        fi
    done
}

{
    cat site/gallery.md
    printf '\n'
    render_example bridge 'AXI and APB ports' \
        'Use nested headings to browse the address and data channels separately. The AXI ports share a name column. The APB group has its own terminator column.'
    render_example storage 'Multidimensional signals' \
        'Each packed dimension has separate columns. Unpacked dimensions stay with the name.'
    render_example instance 'Named connections' \
        'The first separator selects leading commas in auto mode. Try lowrisc to move eligible commas to the preceding line. Shorthand ports and empty connections keep their meaning.'
    render_example parameters 'Parameters and struct values' \
        'Compare the trailing commas after parameter values with the commas between the fields of the assignment pattern.'
    render_example mux 'Ternary chains' \
        'The wirelace profile aligns both operators and puts the final alternative under the selected values if it fits.'
    render_example decode 'Case arms' \
        'Short assignments can share columns. A block interrupts the run, so the statements in the block align independently.'
    render_example branches 'Branch and loop bodies' \
        'The lowrisc and compact profiles join short statements with their conditions. A line comment can force a break.'
    render_example concat 'Concatenations and replication' \
        'Choose preserve to keep several entries together on each source row. Replication counts stay next to the repeated group.'
    render_example operators 'AXI handshakes and interrupt masks' \
        'Read down each column to compare the three FIFO checks. The interrupt masks form a separate group. In the wake-up logic only the outer OR aligns across the two assignments.'
    render_example adapter 'Bus width checks and RGB byte swap' \
        'Compare the width checks down the two columns. Follow the three bytes from RGB to BGR, then compare the push and pop conditions at the FIFO. Switch to the input tab to see where each operator started.'
    render_example expressions 'Long expressions' \
        'The wirelace profile allows 32 spaces of padding for expression columns. The declaration limit remains independent.'
    render_example groups 'Indentation under ordinary comments' \
        'The preserve profile infers groups even without the file attribute. Deliberate indentation distinguishes a heading from an ordinary comment.'
    render_example directives 'Macros and conditional ports' \
        'The comma before the optional connection stays inside its preprocessor branch. The closing directive stays at the margin.'
    render_example skip 'Hand-aligned tables' \
        'Use the skip attribute on the whole assignment to keep a custom truth table intact while formatting surrounding code.'
} > site/content/gallery.md

{
    cat site/profiles.md
    printf '\n'
    for profile in "${profiles[@]}"; do
        code_tab "$profile" toml "crates/cli/src/profiles/$profile.toml"
    done
} > site/content/profiles.md

{
    printf '# Command and style reference\n\n```text\n'
    "$binary" --help
    printf '```\n\n'
    "$binary" --style | sed '1d'
} > site/content/reference.md

"$binary" --config examples/wirelace.toml - < site/samples/storage.sv.in > "$work/storage"
{
    sed '/<!-- storage -->/,$d' site/index.md
    printf '```systemverilog title="storage.sv · wirelace"\n'
    cat "$work/storage"
    printf '```\n'
    sed '1,/<!-- storage -->/d' site/index.md
} > site/content/index.md

cd site
case "${1:-build}" in
    build) uv run --locked zensical build --clean --strict ;;
    serve) uv run --locked zensical serve ;;
    *) echo 'Usage: bash scripts/site.sh [build|serve]' >&2; exit 2 ;;
esac
