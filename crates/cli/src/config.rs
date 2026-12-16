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
    profile: Option<Profile>,
    exclude: Vec<String>,
    #[serde(flatten)]
    overrides: toml::Table,
}

#[derive(Deserialize)]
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

impl Settings {
    fn resolve(self) -> Result<(Options, Vec<String>), toml::de::Error> {
        // Merge before deserializing Options so explicit false, zero and
        // values equal to the formatter defaults override the profile too.
        let fields = match self.profile {
            None => self.overrides,
            Some(profile) => {
                let mut fields: toml::Table = toml::from_str(profile.settings())?;
                fields.extend(self.overrides);
                fields
            }
        };
        Ok((fields.try_into()?, self.exclude))
    }
}

pub struct Config {
    pub options: Options,
    pub root: Option<PathBuf>,
    exclude: GlobSet,
}

impl Config {
    pub fn load(explicit: Option<&Path>) -> io::Result<Self> {
        let cwd = std::env::current_dir()?;
        let path = match explicit {
            Some(path) => Some(clean(&cwd.join(path))),
            None => discover(&cwd)?,
        };
        let mut options = Options::default();
        let mut builder = GlobSetBuilder::new();
        if let Some(path) = &path {
            let text = fs::read_to_string(path).map_err(|e| error::io(path, e))?;
            let config: Manifest =
                toml::from_str(&text).map_err(|e| error::io(path, io::Error::other(e)))?;
            let (resolved, exclusions) = config
                .fmt
                .resolve()
                .map_err(|e| error::io(path, io::Error::other(e)))?;
            options = resolved;
            for pattern in exclusions {
                let glob = GlobBuilder::new(&pattern)
                    .literal_separator(true)
                    .build()
                    .map_err(|e| error::io(path, io::Error::other(e)))?;
                builder.add(glob);
            }
        }
        Ok(Self {
            options,
            root: path.and_then(|p| p.parent().map(Path::to_owned)),
            exclude: builder.build().map_err(io::Error::other)?,
        })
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
            let (options, exclude) = config.fmt.resolve().unwrap();
            assert_eq!(options, Options::default());
            assert!(exclude.is_empty());
        }
    }
}
