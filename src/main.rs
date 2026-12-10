mod check;
mod embed;
mod init;
mod skills;

use clap::{Parser, Subcommand};
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Parser, Debug)]
#[command(
    name = "ledgibly",
    version,
    about = "Bootstrap coding-agent repos with an implementation ledger (Cursor default adapter)"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Copy template/ and optional modules into a new repo
    Init {
        /// Target directory
        target: PathBuf,
        /// Project name (default: basename of target-dir)
        #[arg(long)]
        name: Option<String>,
        /// ID prefixes (default: ART DOC QA); first prefix seeds ART-style rows
        #[arg(long, default_value = "ART DOC QA")]
        prefixes: String,
        /// Profile verify command
        #[arg(long, default_value = "ledgibly check")]
        verify: String,
        /// Harness adapters: claude,copilot (Cursor is always the default)
        #[arg(long)]
        harness: Option<String>,
        /// Workflow modules: figma,source-docs,python-uv,formatter,database-design,rtk
        #[arg(long)]
        with: Option<String>,
    },
    /// Install canonical skills into ~/.agents/skills (hub). Use --claude for ~/.claude/skills.
    #[command(name = "install-skills")]
    InstallSkills {
        /// Replace even when contents already match
        #[arg(long)]
        force: bool,
        /// Also copy into ~/.claude/skills (Claude Code does not read the hub)
        #[arg(long)]
        claude: bool,
    },
    /// Structural checks for implementation_ledger.md
    Check {
        /// Repo root (default: cwd)
        #[arg(long, default_value = ".")]
        root: PathBuf,
        /// Ledger path relative to root
        #[arg(long, default_value = "implementation_ledger.md")]
        ledger: String,
        /// Docs directory relative to root
        #[arg(long, default_value = "docs")]
        docs: String,
        /// Archive size threshold in bytes
        #[arg(long, default_value_t = 100_000)]
        threshold: u64,
    },
}

fn main() -> ExitCode {
    let cli = match Cli::try_parse() {
        Ok(c) => c,
        Err(e) => {
            let _ = e.print();
            return if e.use_stderr() {
                ExitCode::from(1)
            } else {
                ExitCode::SUCCESS
            };
        }
    };

    let result = match cli.command {
        Commands::Init {
            target,
            name,
            prefixes,
            verify,
            harness,
            with,
        } => init::run(init::InitOptions {
            target,
            name,
            prefixes,
            verify,
            harness,
            with,
        }),
        Commands::InstallSkills { force, claude } => skills::run(skills::InstallSkillsOptions {
            force,
            claude,
            home: None,
        }),
        Commands::Check {
            root,
            ledger,
            docs,
            threshold,
        } => check::run(check::CheckOptions {
            root,
            ledger,
            docs,
            threshold,
        }),
    };

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            let msg = e.to_string();
            if msg != "refusing to overwrite"
                && msg != "ledger check failed"
                && msg != "ledger not found"
            {
                eprintln!("{msg}");
            }
            ExitCode::from(1)
        }
    }
}
