use clap::{Parser, Subcommand};
use std::path::PathBuf;

mod scanner;
mod history;
mod patterns;

#[derive(Parser)]
#[command(name = "ash-key")]
#[command(about = "Aggressively locates and wipes leaked private keys from local environments.", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Scans and wipes keys from local files in the current directory
    ScrubLocal {
        /// Path to scan (defaults to current directory)
        #[arg(short, long, default_value = ".")]
        path: PathBuf,
    },
    /// Clears sensitive credential exports from bash/zsh history
    ScrubHistory,
}

fn main() {
    let cli = Cli::parse();

    match &cli.command {
        Commands::ScrubLocal { path } => {
            println!("🔍 Initiating local scrub in: {:?}", path);
            scanner::scrub_directory(path);
            println!("✅ Local directory scrub complete.");
        }
        Commands::ScrubHistory => {
            println!("🔍 Scanning shell history for leaked credentials...");
            history::scrub_shell_history();
            println!("✅ Shell history scrub complete.");
        }
    }
}