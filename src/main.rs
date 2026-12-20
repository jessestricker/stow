use std::{io::stdout, path::PathBuf, process::ExitCode};

use clap::{Args, CommandFactory, Parser, Subcommand};
use clap_complete::{Shell, generate};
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
    match cli.action {
        Action::Add { args, file } => {
            args.into_stow()?.add(&file)?;
        }
        Action::Remove { args, file } => {
            args.into_stow()?.remove(&file)?;
        }
        Action::Sync { args, clean } => {
            let stow = args.into_stow()?;
            stow.sync()?;
            if clean {
                stow.clean()?;
            }
        }
        Action::Clean { args } => {
            args.into_stow()?.clean()?;
        }
        Action::Completions { shell } => {
            let mut command = Cli::command();
            let name = command.get_name().to_owned();
            generate(shell, &mut command, name, &mut stdout());
        }
    }

    Ok(())
}

#[derive(Parser, Debug)]
struct Cli {
    /// Enable debug logging.
    #[arg(short, long, global = true)]
    verbose: bool,

    #[command(subcommand)]
    action: Action,
}

#[derive(Args, Debug)]
struct StowArgs {
    /// The directory the links point into.
    #[arg(short = 'S', long)]
    stow_dir: PathBuf,

    /// The directory to create links in.
    #[arg(short = 'L', long)]
    link_dir: PathBuf,
}

impl StowArgs {
    fn into_stow(self) -> Result<Stow, anyhow::Error> {
        let stow = Stow::new(&self.stow_dir, self.link_dir)?;
        debug!("stow = {stow:?}");
        Ok(stow)
    }
}

#[derive(Subcommand, Debug)]
enum Action {
    /// Adds a new file to the stow directory.
    Add {
        #[command(flatten)]
        args: StowArgs,

        file: PathBuf,
    },
    /// Removes a file from the stow directory.
    Remove {
        #[command(flatten)]
        args: StowArgs,

        file: PathBuf,
    },
    /// Creates missing links to the stow directory.
    Sync {
        #[command(flatten)]
        args: StowArgs,

        /// Also remove dangling links to the stow directory.
        #[arg(short, long)]
        clean: bool,
    },
    /// Removes dangling links to the stow directory.
    Clean {
        #[command(flatten)]
        args: StowArgs,
    },
    /// Prints shell completion script to standard output.
    Completions { shell: Shell },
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
