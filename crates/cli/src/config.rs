use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use globset::{GlobBuilder, GlobSet, GlobSetBuilder};
use serde::Deserialize;
use wirelace_fmt::Options;
use wirelace_text::clean;

use crate::{MANIFEST, error};

#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Manifest {
    fmt: Settings,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Settings {
    exclude: Vec<String>,
    overrides: Vec<Override>,
    #[serde(flatten)]
    base: Layer,
}

#[derive(Deserialize)]
struct Override {
    files: Vec<String>,
    #[serde(flatten)]
    settings: Layer,
}

#[derive(Default, Deserialize)]
struct Layer {
    profile: Option<Profile>,
    #[serde(flatten)]
    fields: toml::Table,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Profile {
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
const KEYS: &[(&str, &str, &str)] = &[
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

fn flatten(input: toml::Table) -> io::Result<toml::Table> {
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

impl Layer {
    fn resolve(&self) -> io::Result<Options> {
        let mut fields: toml::Table = match self.profile {
            None => toml::Table::new(),
            Some(profile) => {
                flatten(toml::from_str(profile.settings()).map_err(io::Error::other)?)?
            }
        };
        fields.extend(self.fields.clone());
        fields.try_into().map_err(io::Error::other)
    }
}

fn globs(patterns: Vec<String>) -> io::Result<GlobSet> {
    let mut builder = GlobSetBuilder::new();
    for pattern in patterns {
        let glob = GlobBuilder::new(&pattern)
            .literal_separator(true)
            .build()
            .map_err(io::Error::other)?;
        builder.add(glob);
    }
    builder.build().map_err(io::Error::other)
}

struct Rule {
    files: GlobSet,
    settings: Layer,
}

impl Rule {
    fn compile(mut rule: Override) -> io::Result<Self> {
        // Check even rules that match no input, before any file is written.
        rule.settings.fields = flatten(rule.settings.fields)?;
        rule.settings.resolve()?;
        if rule.files.is_empty() {
            return Err(io::Error::other("files must contain at least one pattern"));
        }
        let mut patterns = Vec::new();
        for pattern in rule.files {
            let path = Path::new(&pattern);
            if pattern.trim().is_empty()
                || path.is_absolute()
                || path
                    .components()
                    .any(|c| c == std::path::Component::ParentDir)
            {
                return Err(io::Error::other(format!(
                    "expected a relative file pattern, got {pattern:?}"
                )));
            }
            let pattern = pattern
                .strip_prefix("./")
                .unwrap_or(&pattern)
                .trim_end_matches('/');
            if !pattern.contains(['*', '?', '[', '{']) {
                // A literal directory also selects descendants. A glob like
                // rtl/*.sv only matches files directly under rtl.
                patterns.push(format!("{pattern}/**"));
            }
            patterns.push(pattern.to_owned());
        }
        Ok(Self {
            files: globs(patterns)?,
            settings: rule.settings,
        })
    }
}

pub struct Config {
    pub options: Options,
    pub root: Option<PathBuf>,
    cwd: PathBuf,
    exclude: GlobSet,
    base: Layer,
    rules: Vec<Rule>,
    resolved: HashMap<Vec<usize>, Options>,
}

impl Config {
    pub fn load(explicit: Option<&Path>) -> io::Result<Self> {
        let cwd = std::env::current_dir()?;
        let path = match explicit {
            Some(path) => Some(clean(&cwd.join(path))),
            None => discover(&cwd)?,
        };
        let Some(path) = path else {
            return Self::compile(Settings::default(), cwd, None);
        };
        let text = fs::read_to_string(&path).map_err(|e| error::io(&path, e))?;
        let manifest: Manifest =
            toml::from_str(&text).map_err(|e| error::io(&path, io::Error::other(e)))?;
        Self::compile(manifest.fmt, cwd, path.parent().map(Path::to_owned))
            .map_err(|e| error::io(&path, e))
    }

    fn compile(mut settings: Settings, cwd: PathBuf, root: Option<PathBuf>) -> io::Result<Self> {
        settings.base.fields = flatten(settings.base.fields)?;
        let rules = settings
            .overrides
            .into_iter()
            .enumerate()
            .map(|(index, rule)| {
                Rule::compile(rule)
                    .map_err(|err| io::Error::other(format!("fmt.overrides[{}]: {err}", index + 1)))
            })
            .collect::<io::Result<_>>()?;
        Ok(Self {
            options: settings.base.resolve()?,
            base: settings.base,
            root,
            cwd,
            exclude: globs(settings.exclude)?,
            rules,
            resolved: HashMap::new(),
        })
    }

    /// Resolve once per distinct set of matches before dispatching workers.
    pub fn options_for(&mut self, path: &Path) -> io::Result<Options> {
        if self.rules.is_empty() {
            return Ok(self.options);
        }
        let absolute = clean(&self.cwd.join(path));
        let Some(rel) = self
            .root
            .as_ref()
            .and_then(|root| absolute.strip_prefix(root).ok())
        else {
            return Ok(self.options);
        };
        let matches: Vec<_> = self
            .rules
            .iter()
            .enumerate()
            .filter_map(|(i, rule)| rule.files.is_match(rel).then_some(i))
            .collect();
        if matches.is_empty() {
            return Ok(self.options);
        }
        if let Some(options) = self.resolved.get(&matches) {
            return Ok(*options);
        }
        // Select the last profile, then apply all explicit fields in order.
        let mut combined = Layer {
            profile: self.base.profile,
            fields: self.base.fields.clone(),
        };
        for &i in &matches {
            let layer = &self.rules[i].settings;
            combined.profile = layer.profile.or(combined.profile);
            combined.fields.extend(layer.fields.clone());
        }
        let options = combined.resolve()?;
        self.resolved.insert(matches, options);
        Ok(options)
    }

    pub fn excludes(&self, path: &Path) -> bool {
        self.root
            .as_ref()
            .and_then(|root| path.strip_prefix(root).ok())
            .is_some_and(|rel| rel.ancestors().any(|parent| self.exclude.is_match(parent)))
    }
}

pub fn project_root(cwd: &Path) -> Option<&Path> {
    cwd.ancestors().find(|dir| dir.join(".git").exists())
}

fn discover(cwd: &Path) -> io::Result<Option<PathBuf>> {
    for dir in cwd.ancestors() {
        let path = dir.join(MANIFEST);
        if path.try_exists()? {
            return Ok(Some(path));
        }
        if dir.join(".git").exists() {
            break;
        }
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn both_templates_use_formatter_defaults() {
        for template in [crate::config_template(), crate::FULL_CONFIG.to_owned()] {
            let config: Manifest = toml::from_str(&template).unwrap();
            assert!(config.fmt.exclude.is_empty());
            assert!(config.fmt.overrides.is_empty());
            let options = Config::compile(config.fmt, PathBuf::new(), None)
                .unwrap()
                .options;
            assert_eq!(options, Options::default());
        }
    }

    fn compile(source: &str) -> io::Result<Config> {
        let manifest: Manifest = toml::from_str(source).unwrap();
        Config::compile(manifest.fmt, "project".into(), Some("project".into()))
    }

    #[test]
    fn reject_flat_or_misplaced_options_even_in_unmatched_rules() {
        for (section, key, old) in KEYS {
            for prefix in ["[fmt]", "[[fmt.overrides]]\nfiles = ['unused']"] {
                let err = compile(&format!("{prefix}\n{old} = false")).err().unwrap();
                assert!(
                    err.to_string().contains(&format!("{section}.{key}")),
                    "{err}"
                );
            }
        }
        for bad in [
            "regions = false",
            "regions.commas = 'auto'",
            "instances.exclude = []",
            "lists.profile = 'compact'",
        ] {
            assert!(compile(&format!("[fmt]\n{bad}")).is_err());
        }
    }

    #[test]
    fn override_individual_fields_within_a_section() {
        let mut config = compile(
            r#"
[fmt]
profile = "wirelace"
[fmt.expressions]
align-indices = false
[[fmt.overrides]]
files = ["rtl"]
[fmt.overrides.expressions]
max-pad = 0
[[fmt.overrides]]
files = ["rtl/top.sv"]
[fmt.overrides.expressions]
align-indices = true
[fmt.overrides.instances]
close-max-pad = 0
"#,
        )
        .unwrap();
        let top = config.options_for(Path::new("rtl/top.sv")).unwrap();
        assert_eq!(top.expression_max_pad, Some(0));
        assert_eq!(top.instance_close_max_pad, Some(0));
        assert!(top.align_operators && top.align_indices);
        let other = config.options_for(Path::new("rtl/other.sv")).unwrap();
        assert!(!other.align_indices);
        assert_eq!(other.instance_close_max_pad, None);
        assert_eq!(config.options.expression_max_pad, Some(32));
    }

    #[test]
    fn rtl_columns_are_opt_in_for_other_profiles() {
        for name in ["wirelace", "lowrisc", "preserve", "compact"] {
            let options = compile(&format!("[fmt]\nprofile = '{name}'"))
                .unwrap()
                .options;
            let enabled = name == "wirelace";
            assert_eq!(options.align_struct_members, enabled);
            assert_eq!(options.align_modport_commas, enabled);
            assert_eq!(options.align_indices, enabled);
            assert_eq!(
                options.inline_ternary_alignment != wirelace_fmt::TernaryAlignment::None,
                enabled
            );
            assert_eq!(options.instance_close_max_pad, None);
        }
    }
}
