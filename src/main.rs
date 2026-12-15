use std::path::PathBuf;

use clap::{Parser, Subcommand};
use log::{LevelFilter, debug};

fn main() {
    let cli = Cli::parse();
    setup_logging(&cli);
    debug!("cli = {cli:?}");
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
