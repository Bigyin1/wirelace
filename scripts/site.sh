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
    printf '<div class="wl-example" markdown="1">\n\n'
    code_tab Input systemverilog "$sample"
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
        if [[ $profile != default ]]; then
            code_tab "$profile" systemverilog "$work/output.sv"
        fi
    done
    printf '</div>\n\n'
}

# The gallery and the topic pages share the same ordered list of samples.
# Check the inventory so a new sample cannot silently miss the stability test.
for sample in site/samples/*.sv.in; do
    name=${sample##*/}
    printf '%s\n' "${name%.sv.in}"
done | LC_ALL=C sort > "$work/samples"
awk -F'|' '/^[a-z]/ {print $1}' site/examples.txt | LC_ALL=C sort > "$work/catalog"
diff -u "$work/samples" "$work/catalog"

mkdir -p site/content/examples
cp site/gallery.md site/content/gallery.md
while IFS='|' read -r name title description; do
    [[ -n "$name" ]] || continue
    if [[ $name == "# "* ]]; then
        topic="examples/${name#\# }.md"
        printf '# %s\n\n%s\n\n' "$title" "$description" > "site/content/$topic"
        printf '\n## [%s](%s)\n\n%s\n\n' "$title" "$topic" "$description" >> site/content/gallery.md
        continue
    fi
    printf -- '- [%s](%s#%s)\n' "$title" "$topic" "$(printf '%s' "$title" | tr '[:upper:] ' '[:lower:]-')" >> site/content/gallery.md
    render_example "$name" "$title" "$description" >> "site/content/$topic"
done < site/examples.txt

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
