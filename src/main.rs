use std::{path::PathBuf, process::ExitCode};

use clap::{Parser, Subcommand};
use log::{LevelFilter, debug, error};
use stow::Stow;

fn main() -> ExitCode {
    let cli = Cli::parse();
    setup_logging(&cli);

    if let Err(err) = run(cli) {
        error!("{err}");
        return ExitCode::FAILURE;
    }

    ExitCode::SUCCESS
}

fn run(cli: Cli) -> Result<(), anyhow::Error> {
    let stow = Stow::new(&cli.stow_dir, cli.link_dir)?;
    debug!("stow = {stow:?}");

    match cli.action {
        Action::Add { file } => stow.add(&file)?,
        Action::Remove { file } => stow.remove(&file)?,
        Action::Sync { clean } => {
            stow.sync()?;
            if clean {
                stow.clean()?;
            }
        }
        Action::Clean => stow.clean()?,
    }

    Ok(())
}

#[derive(Parser, Debug)]
struct Cli {
    /// The directory the links point into.
    #[arg(short = 'S', long)]
    stow_dir: PathBuf,

    /// The directory to create links in.
    #[arg(short = 'L', long)]
    link_dir: PathBuf,

    /// Enable debug logging.
    #[arg(short, long, global = true)]
    verbose: bool,

    #[command(subcommand)]
    action: Action,
}

#[derive(Subcommand, Debug)]
enum Action {
    /// Adds a new file to the stow directory.
    Add { file: PathBuf },
    /// Removes a file from the stow directory.
    Remove { file: PathBuf },
    /// Creates missing links to the stow directory.
    Sync {
        /// Also remove dangling links to the stow directory.
        #[arg(short, long)]
        clean: bool,
    },
    /// Removes dangling links to the stow directory.
    Clean,
}

fn setup_logging(cli: &Cli) {
    let level_filter = if cli.verbose {
        LevelFilter::Debug
    } else {
        LevelFilter::Info
    };
    env_logger::builder()
        .filter_level(level_filter)
        .parse_default_env()
        .format_timestamp(None)
        .format_target(false)
        .init();
}
