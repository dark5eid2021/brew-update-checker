mod brew;
mod cli;
mod config;
mod daemon;
mod scheduler;
mod backup;

use anyhow::Result;
use clap::Parser;
use cli::{Args, Command};

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();

    match args.command {
        Command::Start => {
            daemon::start_daemon().await?;
        }
        Command::Stop => {
            daemon::stop_daemon().await?;
        }
        Command::Status => {
            daemon::show_status().await?;
        }
        Command::CheckNow => {
            brew::check_updates(true).await?;
        }
        Command::List => {
            brew::list_outdated().await?;
        }
        Command::Config { interval } => {
            if let Some(hours) = interval {
                config::set_check_interval(hours).await?;
                println!("Check interval updated to {} hours", hours);
            } else {
                config::show_config().await?;
            }
        }
        Command::Backup => {
            backup::create_backup().await?;
        }
        Command::Rollback { package, version } => {
            if let Some(ver) = version {
                backup::rollback_package(&package, &ver).await?;
            } else {
                backup::show_available_versions(&package).await?;
            }
        }
        Command::Restore { backup: backup_file } => {
            backup::restore_from_backup(&backup_file).await?;
        }
    }

    Ok(())
}