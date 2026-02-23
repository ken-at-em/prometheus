use anyhow::Result;
use clap::Parser;
use prometheus::cli::Commands;

#[derive(Parser)]
#[command(name = "pm", about = "Feature tree manager")]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        None => prometheus::cli::handle(Commands::List),
        Some(cmd) => prometheus::cli::handle(cmd),
    }
}
