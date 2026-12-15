use ignore::WalkBuilder;
use std::collections::HashSet;
use std::io;
use std::path::{Path, PathBuf};
use usage_rs::Args;
use wirelace_text::clean;

use crate::config::{Config, project_root};
use crate::filelist::{self, Base};

#[derive(Args, Default)]
pub struct Sources {
    /// Files or directories (defaults to the project root)
    #[usage(arg)]
    files: Vec<PathBuf>,
    /// Filelist relative to the working directory
    #[usage(short = 'f', long = "filelist")]
    filelist: Vec<PathBuf>,
    /// Filelist relative to the filelist itself
    #[usage(short = 'F', long = "filelist-relative")]
    relative: Vec<PathBuf>,
}

impl Sources {
    pub fn stdin(&self) -> io::Result<bool> {
        let stdin = self.files.iter().any(|p| p == Path::new("-"));
        if stdin && self.files.len() + self.filelist.len() + self.relative.len() != 1 {
            return Err(io::Error::other("stdin must be the only input"));
        }
        Ok(stdin)
    }

    pub fn collect(&self, config: &Config) -> io::Result<Vec<PathBuf>> {
        let cwd = std::env::current_dir()?;
        let mut inputs = self.files.clone();
        if inputs.is_empty() && self.filelist.is_empty() && self.relative.is_empty() {
            let root = config
                .root
                .as_deref()
                .or_else(|| project_root(&cwd))
                .ok_or_else(|| io::Error::other("no project found; specify a file or directory"))?;
            inputs.push(root.to_owned());
        }
        for (lists, base) in [(&self.filelist, Base::Cwd), (&self.relative, Base::File)] {
            for list in lists {
                inputs.extend(filelist::read(list, base)?.files);
            }
        }

        let mut files = Vec::new();
        for input in inputs {
            if input.is_dir() {
                walk(&input, &mut files)?;
            } else {
                files.push(input);
            }
        }
        let mut seen = HashSet::new();
        files.retain(|file| {
            let absolute = clean(&cwd.join(file));
            !config.excludes(&absolute) && seen.insert(absolute)
        });
        Ok(files)
    }
}

fn walk(dir: &Path, files: &mut Vec<PathBuf>) -> io::Result<()> {
    let walk = WalkBuilder::new(dir)
        .require_git(false)
        .sort_by_file_path(Path::cmp)
        .build();
    for entry in walk {
        let entry = entry.map_err(io::Error::other)?;
        if entry.file_type().is_some_and(|kind| kind.is_file())
            && matches!(
                entry.path().extension().and_then(|ext| ext.to_str()),
                Some("sv" | "svh" | "v" | "vh")
            )
        {
            files.push(entry.into_path());
        }
    }
    Ok(())
}
