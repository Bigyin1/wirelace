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

impl Layer {
    fn resolve(&self) -> io::Result<Options> {
        let mut fields: toml::Table = match self.profile {
            None => toml::Table::new(),
            Some(profile) => toml::from_str(profile.settings()).map_err(io::Error::other)?,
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
    fn compile(rule: Override) -> io::Result<Self> {
        // Check even rules that match no input, before any file is written.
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

    fn compile(settings: Settings, cwd: PathBuf, root: Option<PathBuf>) -> io::Result<Self> {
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
            let options = config.fmt.base.resolve().unwrap();
            assert_eq!(options, Options::default());
            assert!(config.fmt.exclude.is_empty());
            assert!(config.fmt.overrides.is_empty());
        }
    }
}
