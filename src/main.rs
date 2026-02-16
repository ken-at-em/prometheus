mod agent;
mod claude_runner;
mod cli;
mod orchestrator;
mod tree;
mod tui;

use anyhow::Result;
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "prometheus", about = "Feature tree orchestration system")]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Launch the interactive TUI
    Ui,
    /// List all features in the tree
    #[command(alias = "ls")]
    List,
    /// Show details of a specific feature
    Show {
        /// Feature path (e.g. "auth" or "auth/oauth2")
        path: String,
    },
    /// Add a new feature to the tree
    Add {
        /// Parent feature path (omit for root-level)
        #[arg(long)]
        parent: Option<String>,
        /// Feature title
        #[arg(long)]
        title: String,
        /// Feature description/intent
        #[arg(long)]
        intent: Option<String>,
    },
    /// Set a feature's status
    Set {
        /// Feature path
        path: String,
        /// New status: pending, in_progress, done, failing
        #[arg(long)]
        status: Option<String>,
    },
    /// Add a principle to a feature (or root for project-wide)
    AddPrinciple {
        /// Feature path ("root" for project-wide)
        path: String,
        /// The principle to add
        principle: String,
    },
    /// Add a non-functional requirement to a feature
    AddNfr {
        /// Feature path ("root" for project-wide)
        path: String,
        /// The NFR to add
        nfr: String,
    },
    /// Add a functional requirement to a feature
    AddFr {
        /// Feature path
        path: String,
        /// The functional requirement to add
        fr: String,
    },
    /// Remove a feature from the tree
    #[command(alias = "rm")]
    Remove {
        /// Feature path to remove
        path: String,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Some(Commands::Ui) | None => tui::run().await,
        Some(cmd) => cli::handle(cmd).await,
    }
}
