use clap::Parser;
use log::{LevelFilter, debug};

fn main() {
    let cli = Cli::parse();
    setup_logging(&cli);
    debug!("cli = {cli:?}");
}

#[derive(Parser, Debug)]
struct Cli {
    /// Enable debug logging.
    #[arg(short, long)]
    verbose: bool,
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
