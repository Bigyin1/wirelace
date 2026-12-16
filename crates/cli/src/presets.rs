//! In-memory settings shared by project discovery and the browser formatter.
use std::io;

use serde::Deserialize;

#[derive(Clone, Copy, Deserialize, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Profile {
    Wirelace,
    Lowrisc,
    Preserve,
    Compact,
}

impl Profile {
    fn settings(self) -> &'static str {
        match self {
            Self::Wirelace => include_str!("profiles/wirelace.toml"),
            Self::Lowrisc => include_str!("profiles/lowrisc.toml"),
            Self::Preserve => include_str!("profiles/preserve.toml"),
            Self::Compact => include_str!("profiles/compact.toml"),
        }
    }
}

// Convert each layer separately. A later rule replaces only the keys it
// names, even if it shares a section with a profile or an earlier rule.
pub(crate) const KEYS: &[(&str, &str, &str)] = &[
    ("regions", "infer", "infer-regions"),
    ("regions", "alignment", "region-alignment"),
    ("declarations", "align-semicolons", "align-semicolons"),
    ("declarations", "align-port-commas", "align-port-commas"),
    (
        "declarations",
        "align-parameter-commas",
        "align-parameter-commas",
    ),
    (
        "declarations",
        "align-struct-members",
        "align-struct-members",
    ),
    (
        "declarations",
        "align-modport-commas",
        "align-modport-commas",
    ),
    ("instances", "commas", "instance-commas"),
    ("instances", "alignment", "instance-alignment"),
    (
        "instances",
        "pad-empty-connections",
        "pad-empty-connections",
    ),
    ("instances", "close-max-pad", "instance-close-max-pad"),
    ("expressions", "max-pad", "expression-max-pad"),
    ("expressions", "align-operators", "align-operators"),
    ("expressions", "align-indices", "align-indices"),
    ("expressions", "ternary-alignment", "ternary-alignment"),
    (
        "expressions",
        "inline-ternary-alignment",
        "inline-ternary-alignment",
    ),
    ("statements", "single-statement", "single-statement"),
    ("statements", "case-alignment", "case-alignment"),
    ("lists", "concat-layout", "concat-layout"),
    ("lists", "pattern-layout", "pattern-layout"),
    ("lists", "pattern-alignment", "pattern-alignment"),
    ("lists", "align-pattern-commas", "align-pattern-commas"),
];

pub(crate) fn flatten(input: toml::Table) -> io::Result<toml::Table> {
    let mut result = toml::Table::new();
    for (name, value) in input {
        if matches!(name.as_str(), "indent" | "width" | "max-pad") {
            result.insert(name, value);
            continue;
        }
        if let Some((group, key, _)) = KEYS.iter().find(|(_, _, old)| *old == name) {
            return Err(io::Error::other(format!(
                "unknown key `{name}`, use `{group}.{key}` instead"
            )));
        }
        if !KEYS.iter().any(|(group, _, _)| *group == name) {
            return Err(io::Error::other(format!("unknown setting `{name}`")));
        }
        let toml::Value::Table(section) = value else {
            return Err(io::Error::other(format!("expected a table for `{name}`")));
        };
        for (field, value) in section {
            let Some((_, _, option)) = KEYS
                .iter()
                .find(|(group, key, _)| *group == name && *key == field)
            else {
                return Err(io::Error::other(format!(
                    "unknown setting `{name}.{field}`"
                )));
            };
            result.insert((*option).into(), value);
        }
    }
    Ok(result)
}

pub(crate) fn defaults(profile: Option<Profile>) -> io::Result<toml::Table> {
    match profile {
        None => Ok(toml::Table::new()),
        Some(profile) => flatten(toml::from_str(profile.settings()).map_err(io::Error::other)?),
    }
}
