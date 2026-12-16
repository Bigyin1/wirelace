mod config;
mod error;
mod filelist;
mod presets;
mod sources;

use std::fs::{self, File};
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use rayon::prelude::*;
use similar::TextDiff;
use usage_rs::Cli;
use wirelace_fmt::Options;
use wirelace_parse::SyntaxTree;

#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

const MANIFEST: &str = "wirelace.toml";
// Maturin relocates the Cargo readme when it builds a source distribution.
const GUIDE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/",
    env!("CARGO_PKG_README")
));

/// Format SystemVerilog and Verilog in place. Use - for stdin and stdout.
#[derive(Cli)]
#[usage(bin = "wirelace", long_version, unknown_flags = "error")]
struct Command {
    /// Print the formatting rules and a configuration example
    #[usage(long, exclusive)]
    style: bool,
    /// Create wirelace.toml in the current directory
    #[usage(
        long,
        conflicts(
            "--check",
            "--diff",
            "--config",
            "--stdin-filename",
            "--jobs",
            "--filelist",
            "--filelist-relative",
            "files"
        )
    )]
    init: bool,
    /// Include all formatting options and their defaults with --init
    #[usage(long, requires("--init"))]
    full: bool,
    #[usage(flatten)]
    sources: sources::Sources,
    /// List files that need formatting without modifying them
    #[usage(long)]
    check: bool,
    /// Print a unified diff without modifying files
    #[usage(long, conflicts("--check"))]
    diff: bool,
    /// Read settings from this file
    #[usage(long, value_name = "FILE")]
    config: Option<PathBuf>,
    /// Print the effective TOML settings for a path without reading the source
    #[usage(
        long,
        value_name = "FILE",
        conflicts(
            "--style",
            "--init",
            "--check",
            "--diff",
            "--stdin-filename",
            "--filelist",
            "--filelist-relative",
            "files"
        )
    )]
    show_config: Option<PathBuf>,
    /// Select path-specific settings for stdin without reading this file
    #[usage(long, value_name = "FILE")]
    stdin_filename: Option<PathBuf>,
    /// Worker threads (0 uses all available cores)
    #[usage(short = 'j', long, default = "0", env = "WIRELACE_JOBS")]
    jobs: usize,
}

fn main() -> ExitCode {
    match Command::parse().run() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(err) if err.kind() == ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("wirelace: {err}");
            ExitCode::FAILURE
        }
    }
}

impl Command {
    fn run(&self) -> io::Result<bool> {
        let mut out = io::stdout().lock();
        if self.style {
            print_style(&mut out)?;
            return Ok(true);
        }
        if self.init {
            init_config(self.full)?;
            writeln!(out, "Created {MANIFEST}")?;
            return Ok(true);
        }

        let mut config = config::Config::load(self.config.as_deref())?;
        if let Some(path) = &self.show_config {
            write!(out, "{}", config.show(path)?)?;
            return Ok(true);
        }
        if self.sources.stdin()? {
            let input = io::read_to_string(io::stdin().lock())?;
            let (path, options) = match &self.stdin_filename {
                Some(path) => {
                    let absolute = wirelace_text::clean(&std::env::current_dir()?.join(path));
                    if config.excludes(&absolute) {
                        if !self.check && !self.diff {
                            write!(out, "{input}")?;
                        }
                        return Ok(true);
                    }
                    (path.as_path(), config.options_for(path)?)
                }
                None => (Path::new("<stdin>"), config.options),
            };
            let result = self.format(path, input, &options, true)?;
            write!(out, "{}", result.output)?;
            return Ok(!result.dirty);
        }
        if self.stdin_filename.is_some() {
            return Err(io::Error::other(
                "--stdin-filename requires - as the only input",
            ));
        }
        let paths = self
            .sources
            .collect(&config)?
            .into_iter()
            .map(|path| {
                let options = config.options_for(&path)?;
                Ok((path, options))
            })
            .collect::<io::Result<Vec<_>>>()?;
        let process = |(path, options): &(PathBuf, Options)| {
            let input = fs::read_to_string(path).map_err(|e| error::io(path, e))?;
            self.format(path, input, options, false)
        };
        // Preserve the order of file names and patches regardless of thread count.
        let results = if paths.len() <= 1 || self.jobs == 1 {
            paths.iter().map(process).collect::<Vec<_>>()
        } else {
            rayon::ThreadPoolBuilder::new()
                .num_threads(self.jobs)
                .build()
                .map_err(io::Error::other)?
                .install(|| paths.par_iter().map(process).collect())
        };
        let mut ok = true;
        for result in results {
            match result {
                Ok(report) => {
                    write!(out, "{}", report.output)?;
                    ok &= !report.dirty;
                }
                Err(err) => {
                    eprintln!("wirelace: {err}");
                    ok = false;
                }
            }
        }
        Ok(ok)
    }

    fn format(
        &self,
        path: &Path,
        input: String,
        options: &Options,
        stdin: bool,
    ) -> io::Result<Report> {
        let tree = SyntaxTree::parse(path, input);
        let name = path.display();
        for diagnostic in tree.diagnostics() {
            eprintln!(
                "{name}:{}: {}: {}",
                tree.line_col(diagnostic.at.start),
                diagnostic.severity,
                diagnostic.message
            );
        }
        let text = wirelace_fmt::format(&tree, options).map_err(|err| {
            io::Error::other(format!("{name}:{}: {err}", tree.line_col(err.offset)))
        })?;
        let changed = text != tree.source();
        let output = if self.check && changed {
            format!("{name}\n")
        } else if self.diff && changed {
            let label = name.to_string();
            TextDiff::from_lines(tree.source(), &text)
                .unified_diff()
                .header(&label, &label)
                .to_string()
        } else if self.check || self.diff {
            String::new()
        } else if stdin {
            text
        } else {
            if changed {
                fs::write(path, text).map_err(|e| error::io(path, e))?;
            }
            String::new()
        };
        Ok(Report {
            output,
            dirty: changed && (self.check || self.diff),
        })
    }
}

struct Report {
    output: String,
    dirty: bool,
}

fn config_template() -> String {
    let Options {
        width,
        indent,
        max_pad,
        ..
    } = Options::default();
    format!(
        "[fmt]\n# profile = \"wirelace\"\nwidth = {width}\nindent = {indent}\n# max-pad = {max_pad}\nexclude = []\n"
    )
}

const FULL_CONFIG: &str = include_str!("full.toml");

fn init_config(full: bool) -> io::Result<()> {
    let template = if full {
        FULL_CONFIG.to_owned()
    } else {
        config_template()
    };
    File::create_new(MANIFEST)
        .and_then(|mut file| file.write_all(template.as_bytes()))
        .map_err(|err| io::Error::new(err.kind(), format!("{MANIFEST}: {err}")))
}

fn print_style(out: &mut impl Write) -> io::Result<()> {
    let (_, style) = GUIDE.split_once("\n## Style\n").unwrap_or(("", GUIDE));
    let (style, _) = style.split_once("\n## Design\n").unwrap_or((style, ""));
    writeln!(out, "# WireLace formatter style\n{}", style.trim_end())?;
    writeln!(
        out,
        "\n## Configuration\n\n\
         `wirelace --init` creates a minimal template. Use `wirelace --init --full` for all options.\n\
         Explicit `// >` headings work without configuration.\n\n\
         ```toml\n{}```",
        FULL_CONFIG
    )
}
