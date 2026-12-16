"""Generate linked rule pages and search data from the checked CLI outputs."""

import json
import re
import sys
import tomllib
from dataclasses import dataclass
from html import escape
from pathlib import Path
from textwrap import indent

SITE = Path(__file__).parent
CONTENT = SITE / "content"
CLI = SITE.parent / "crates/cli/src"
PROFILES = ("wirelace", "lowrisc", "preserve", "compact")


@dataclass(frozen=True)
class Example:
    """One checked sample and its permanent location in the guide."""

    name: str
    page: str
    data: dict

    @property
    def title(self) -> str:
        return self.data["title"]

    @property
    def link(self) -> str:
        if self.page.startswith("designs/"):
            return self.page
        anchor = re.sub("[^a-z0-9]+", "-", self.title.lower()).strip("-")
        return f"{self.page}#{anchor}"

    def search_entry(self) -> dict:
        return {
            "id": self.name,
            "title": self.title,
            "url": self.link.replace(".md", "/"),
            "terms": [
                self.data["text"],
                *self.data.get("keywords", []),
                *self.data.get("options", []),
            ],
            "symbols": self.data.get("symbols", []),
        }


def collect(catalog: dict) -> dict[str, Example]:
    """Resolve cross references before writing any pages."""
    examples = {}
    for topic, section in catalog["topics"].items():
        for key, data in section["rules"].items():
            if key in examples or key in catalog["designs"]:
                raise ValueError(f"Duplicate sample {key}")
            examples[key] = Example(key, f"examples/{topic}.md", data)
    for key, data in catalog["designs"].items():
        examples[key] = Example(key, f"designs/{key}.md", data)
    for item in examples.values():
        unknown = set(item.data["related"]) - examples.keys()
        if unknown:
            raise ValueError(f"{item.name} links to missing examples {unknown}")
    return examples


def flatten(table: dict) -> dict:
    """Flatten the single level of formatter sections for cross references."""
    fields = {}
    for key, value in table.items():
        if isinstance(value, dict):
            fields.update({f"{key}.{name}": val for name, val in value.items()})
        else:
            fields[key] = value
    return fields


def settings(catalog: dict) -> dict:
    """Show inherited values explicitly, including the two optional limits."""
    defaults = flatten(tomllib.loads((CLI / "full.toml").read_text())["fmt"])
    defaults.update(
        {
            "profile": None,
            "overrides": [],
            "instances.close-max-pad": None,
            "expressions.max-pad": None,
        }
    )
    if defaults.keys() != catalog["options"].keys():
        raise ValueError(
            f"Check catalog options {defaults.keys() ^ catalog['options'].keys()}"
        )
    values = {"default": defaults}
    for profile in PROFILES:
        preset = tomllib.loads((CLI / f"profiles/{profile}.toml").read_text())
        values[profile] = defaults | flatten(preset) | {"profile": profile}
    return values


def show(key: str, values: dict) -> str:
    """Resolve padding inherited from the active profile."""
    value = values[key]
    if value is not None:
        return json.dumps(value).strip('"')
    if key == "expressions.max-pad":
        return f"{values['max-pad']} (inherited)"
    if key == "instances.close-max-pad":
        return "unlimited"
    return "none"


def option_id(key: str) -> str:
    return "fmt-" + key.replace(".", "-")


def option_row(key: str, text: str, values: dict, examples: dict[str, Example]) -> str:
    links = [
        f'<a href="../{item.link.replace(".md", "/")}">{escape(item.title)}</a>'
        for item in examples.values()
        if key in item.data.get("options", [])
    ]
    if not links:
        guides = {"profile": "profiles", "exclude": "start", "overrides": "paths"}
        links = [f'<a href="../{guides[key]}/">Guide</a>']
    displayed = {name: show(key, fields) for name, fields in values.items()}
    encoded = escape(json.dumps(displayed))
    anchor = option_id(key)
    section = key.partition(".")[0] if "." in key else "general"
    return f"""<tr id="{anchor}" data-section="{section}" data-values="{encoded}">
<td><a href="#{anchor}"><code>{key}</code></a><br>{escape(text)}</td>
<td>{displayed["default"]}</td><td class="wl-value">{displayed["wirelace"]}</td>
<td>{"<br>".join(links)}</td></tr>"""


def render_options(catalog: dict, values: dict, examples: dict[str, Example]) -> None:
    lines = [(SITE / "options.md").read_text()]
    for key, text in catalog["options"].items():
        lines.append(option_row(key, text, values, examples))
    lines.append("</tbody></table>\n\n[Move flat settings to sections](sections.md)\n")
    (CONTENT / "options.md").write_text("\n".join(lines))


def tab(name: str, source: str) -> str:
    return f'=== "{name}"\n\n    ```systemverilog\n{indent(source.rstrip(), "    ")}\n    ```\n'


def config_block(keys: list[str], values: dict) -> str:
    """Render a copyable WireLace configuration grouped by section."""
    sections = {}
    for key in keys:
        section, _, field = key.rpartition(".")
        table = "fmt." + section if section else "fmt"
        value = values["wirelace"][key]
        line = f"{field} = {json.dumps(value)}"
        if value is None:
            line = f"# {field} = 16  # optional limit"
        sections.setdefault(table, []).append(line)
    lines = [
        '<details markdown="1">',
        "<summary>Configuration and profile values</summary>",
        "",
        "```toml",
    ]
    for table, rows in sections.items():
        lines.extend([f"[{table}]", *rows, ""])
    lines.extend(
        [
            "```",
            "",
            "| Option | Default | " + " | ".join(PROFILES) + " |",
            "| --- |" + " --- |" * len(values),
        ]
    )
    for key in keys:
        cells = " | ".join(show(key, fields) for fields in values.values())
        lines.append(f"| [`{key}`](../options.md#{option_id(key)}) | {cells} |")
    lines.extend(["", "</details>"])
    return "\n".join(lines)


def render_example(
    item: Example, examples: dict[str, Example], values: dict, work: Path
) -> str:
    data = item.data
    heading = "#" if item.page.startswith("designs/") else "##"
    parts = [f"{heading} {item.title}", data["text"]]
    source = (SITE / f"samples/{item.name}.sv.in").read_text()
    parts.extend(['<div class="wl-example" markdown="1">', tab("Input", source)])
    for profile in PROFILES:
        parts.append(tab(profile, (work / item.name / profile).read_text()))
    parts.extend(
        ["</div>", f"[Try this example →](../playground.md?sample={item.name})"]
    )
    if "options" in data:
        parts.append(config_block(data["options"], values))
        parts.append("**Topics** " + " · ".join(data["keywords"]))
    if "limit" in data:
        parts.append("**Limit** " + data["limit"])
    links = [
        f"[{examples[key].title}](../{examples[key].link})" for key in data["related"]
    ]
    parts.append("**See also** " + " · ".join(links))
    return "\n\n".join(parts) + "\n"


def render_pages(
    catalog: dict, examples: dict[str, Example], values: dict, work: Path
) -> None:
    gallery = [(SITE / "gallery.md").read_text()]
    for key, topic in catalog["topics"].items():
        parts = ["# " + topic["title"], topic["intro"]]
        gallery.append(f"## [{topic['title']}](examples/{key}.md)\n")
        for name in topic["rules"]:
            item = examples[name]
            parts.append(render_example(item, examples, values, work))
            gallery.append(f"- [{item.title}]({item.link})")
        (CONTENT / f"examples/{key}.md").write_text("\n\n".join(parts))
        gallery.append("")
    gallery.append("## Complete modules\n")
    for key in catalog["designs"]:
        item = examples[key]
        (CONTENT / item.page).write_text(render_example(item, examples, values, work))
        gallery.append(f"- [{item.title}]({item.link})")
    (CONTENT / "gallery.md").write_text("\n".join(gallery) + "\n")


def navigation(catalog: dict, examples: dict[str, Example]) -> None:
    config = (SITE / "zensical.toml").read_text()
    topics = {
        data["title"]: f"examples/{key}.md" for key, data in catalog["topics"].items()
    }
    designs = {examples[key].title: examples[key].page for key in catalog["designs"]}
    for name, links in [("topics", topics), ("designs", designs)]:
        rows = [f'    {{ "{title}" = "{page}" }},' for title, page in links.items()]
        config = config.replace(f"    # {name}", "\n".join(rows))
    (SITE / "generated.toml").write_text(config)


def main(work: Path) -> None:
    """Publish only samples covered by the CLI verification pass."""
    catalog = tomllib.loads((SITE / "catalog.toml").read_text())
    examples = collect(catalog)
    samples = {
        p.name.removesuffix(".sv.in") for p in (SITE / "samples").glob("*.sv.in")
    }
    if samples != examples.keys():
        raise ValueError(f"Check catalog samples {samples ^ examples.keys()}")
    values = settings(catalog)
    for folder in ("examples", "designs"):
        (CONTENT / folder).mkdir(exist_ok=True)
    render_options(catalog, values, examples)
    render_pages(catalog, examples, values, work)
    navigation(catalog, examples)
    entries = [item.search_entry() for item in examples.values()]
    (CONTENT / "assets/catalog.js").write_text(
        f"window.wirelaceCatalog = {json.dumps(entries)};\n"
    )
    sources = {key: (SITE / f"samples/{key}.sv.in").read_text() for key in examples}
    (CONTENT / "assets/samples.json").write_text(json.dumps(sources))


if __name__ == "__main__":
    main(Path(sys.argv[1]))
