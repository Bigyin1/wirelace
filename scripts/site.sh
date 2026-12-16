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

for sample in site/samples/*.sv.in; do
    name=${sample##*/}
    dest="$work/${name%.sv.in}"
    mkdir "$dest"
    for profile in "${profiles[@]}" default; do
        config="examples/$profile.toml"
        if [[ $profile == default ]]; then config="$work/default.toml"; fi
        if ! "$binary" --config "$config" - < "$sample" > "$dest/$profile" 2>"$work/diagnostics" ||
           [[ -s "$work/diagnostics" ]]; then
            echo "Unexpected diagnostic in $sample ($profile)" >&2
            cat "$work/diagnostics" >&2
            exit 1
        fi
        "$binary" --config "$config" --check - < "$dest/$profile" || {
            echo "Unstable output in $sample ($profile)" >&2
            exit 1
        }
    done
done

cargo build --quiet --locked --profile dist --target wasm32-unknown-unknown -p wirelace-web
cp "${CARGO_TARGET_DIR:-target}/wasm32-unknown-unknown/dist/wirelace_web.wasm" site/content/assets/
uv run --project site --locked python site/generate.py "$work"
npm --prefix site run build
node site/licenses.mjs

{
    cat site/profiles.md
    printf '\n'
    for profile in "${profiles[@]}"; do
        {
            printf '[fmt]\n'
            sed 's/^\[/[fmt./' "crates/cli/src/profiles/$profile.toml"
        } > "$work/profile.toml"
        "$binary" --config "$work/profile.toml" - </dev/null >/dev/null
        code_tab "$profile" toml "$work/profile.toml"
    done
} > site/content/profiles.md

{
    printf '# Command line\n\n```text\n'
    "$binary" --help
    printf '```\n\n'
    printf '[Formatting rules](style.md) · [Configuration](configuration.md)\n'
} > site/content/reference.md

# Keep the website and the offline guide on the same text.
"$binary" --style > "$work/style.md"
sed '/^## Project options$/,$d' "$work/style.md" > site/content/style.md
sed -n '/^### Settings by path$/,/^### Profiles$/p' "$work/style.md" |
    sed '1s/^###/#/; $d' > site/content/paths.md
sed -n '/^## Project options$/,$p' "$work/style.md" |
    sed '1s/^## Project options/# wirelace.toml/
         /^### Settings by path$/,/^### Profiles$/ {
             /^### Profiles$/!d
         }
         /^### /s/^###/##/' > site/content/configuration.md

{
    sed '/<!-- storage -->/,$d' site/index.md
    printf '```systemverilog title="storage.sv · wirelace"\n'
    cat "$work/storage/wirelace"
    printf '```\n'
    sed '1,/<!-- storage -->/d' site/index.md
} > site/content/index.md
for page in site/content/{index,gallery}.md; do
    sed '/<!-- finder -->/ {
        r site/finder.html
        d
    }' "$page" > "$work/linked.md"
    mv "$work/linked.md" "$page"
done

cd site
case "${1:-build}" in
    build) uv run --locked zensical build -f generated.toml --clean --strict ;;
    serve) uv run --locked zensical serve -f generated.toml ;;
    *) echo 'Usage: bash scripts/site.sh [build|serve]' >&2; exit 2 ;;
esac
