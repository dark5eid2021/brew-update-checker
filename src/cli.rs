use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "brew-checker")]
#[command(about = "A CLI tool to automatically check for Homebrew package updates")]
#[command(version = "0.1.0")]
pub struct Args {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    /// Start the background daemon to check for updates
    Start,
    
    /// Stop the background daemon
    Stop,
    
    /// Show daemon status
    Status,
    
    /// Check for updates immediately
    CheckNow,
    
    /// List currently outdated packages
    List,
    
    /// Configure the checker
    Config {
        /// Set check interval in hours (default: 24)
        #[arg(short, long)]
        interval: Option<u64>,
    },
    
    /// Create a backup of current package versions
    Backup,
    
    /// Rollback a package to a previous version
    Rollback {
        /// Package name to rollback
        package: String,
        /// Version to rollback to (optional, will show available versions if not provided)
        version: Option<String>,
    },
    
    /// Restore packages from a backup file
    Restore {
        /// Backup file name (from ~/.config/brew-checker/backups/)
        backup: String,
    },
}