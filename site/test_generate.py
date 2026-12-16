"""Regression checks for the documentation catalog."""

import tomllib

import pytest

import generate


@pytest.fixture
def catalog() -> dict:
    """Load the catalog that ships with the website."""
    return tomllib.loads((generate.SITE / "catalog.toml").read_text())


def test_settings_come_from_presets(catalog: dict) -> None:
    values = generate.settings(catalog)
    assert generate.show("expressions.max-pad", values["compact"]) == "0 (inherited)"
    assert generate.show("expressions.max-pad", values["wirelace"]) == "32"
    assert generate.show("instances.close-max-pad", values["default"]) == "unlimited"
    assert generate.show("expressions.align-indices", values["preserve"]) == "false"


def test_reject_broken_references(catalog: dict) -> None:
    catalog["designs"]["fifo"]["related"].append("missing")
    with pytest.raises(ValueError, match="missing"):
        generate.collect(catalog)


def test_reject_duplicate_ids(catalog: dict) -> None:
    catalog["designs"]["indices"] = {}
    with pytest.raises(ValueError, match="Duplicate sample"):
        generate.collect(catalog)


def test_catalog_is_complete(catalog: dict) -> None:
    examples = generate.collect(catalog)
    options = set()
    symbols = set()
    for example in examples.values():
        entry = example.search_entry()
        assert symbols.isdisjoint(entry["symbols"])
        symbols.update(entry["symbols"])
        keys = example.data.get("options", [])
        if keys:
            options.update(keys)
            block = generate.config_block(keys, generate.settings(catalog))
            config = block.split("```toml\n")[1].split("```")[0]
            assert "fmt" in tomllib.loads(config)
    assert options == catalog["options"].keys() - {"exclude", "overrides", "profile"}
    assert {"<=", "+=", "&&", "?:", "+:", "// >", "'{", ",."} <= symbols
