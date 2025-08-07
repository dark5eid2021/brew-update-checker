use anyhow::{Context, Result};
use colored::*;
use std::process;
use tokio::signal;
use tokio::time::{sleep, Duration};

use crate::{brew, config, scheduler};

pub async fn start_daemon() -> Result<()> {
    // Check if Homebrew is installed
    if !brew::is_brew_installed() {
        return Err(anyhow::anyhow!("Homebrew is not installed or not in PATH"));
    }
    
    // Check if daemon is already running
    let config = config::load_config().await?;
    if let Some(pid) = config.daemon_pid {
        if is_process_running(pid) {
            println!("{}", "Daemon is already running!".yellow());
            return Ok(());
        }
    }
    
    println!("{}", "Starting brew-checker daemon...".green());
    
    // Store daemon PID
    let pid = process::id();
    config::set_daemon_pid(Some(pid)).await?;
    
    // Set up signal handlers
    let mut sigint = signal::unix::signal(signal::unix::SignalKind::interrupt())
        .context("Failed to create SIGINT handler")?;
    let mut sigterm = signal::unix::signal(signal::unix::SignalKind::terminate())
        .context("Failed to create SIGTERM handler")?;
    
    println!("Daemon started with PID: {}", pid);
    println!("Press Ctrl+C to stop");
    
    // Start the scheduler
    let scheduler_handle = tokio::spawn(async move {
        if let Err(e) = scheduler::run_scheduler().await {
            eprintln!("Scheduler error: {}", e);
        }
    });
    
    // Wait for shutdown signals
    tokio::select! {
        _ = sigint.recv() => {
            println!("\nReceived SIGINT, shutting down...");
        }
        _ = sigterm.recv() => {
            println!("\nReceived SIGTERM, shutting down...");
        }
        _ = scheduler_handle => {
            println!("\nScheduler terminated");
        }
    }
    
    // Clean up
    config::set_daemon_pid(None).await?;
    println!("{}", "Daemon stopped".green());
    
    Ok(())
}

pub async fn stop_daemon() -> Result<()> {
    let config = config::load_config().await?;
    
    if let Some(pid) = config.daemon_pid {
        if is_process_running(pid) {
            // Send SIGTERM to the daemon process
            unsafe {
                libc::kill(pid as i32, libc::SIGTERM);
            }
            
            // Wait a moment for graceful shutdown
            sleep(Duration::from_secs(2)).await;
            
            if !is_process_running(pid) {
                println!("{}", "Daemon stopped successfully".green());
            } else {
                // Force kill if still running
                unsafe {
                    libc::kill(pid as i32, libc::SIGKILL);
                }
                println!("{}", "Daemon force stopped".yellow());
            }
        } else {
            println!("{}", "Daemon is not running".yellow());
        }
        
        // Clean up PID from config
        config::set_daemon_pid(None).await?;
    } else {
        println!("{}", "No daemon PID found in config".yellow());
    }
    
    Ok(())
}

pub async fn show_status() -> Result<()> {
    let config = config::load_config().await?;
    
    println!("Brew Checker Status:");
    
    if let Some(pid) = config.daemon_pid {
        if is_process_running(pid) {
            println!("  Status: {} (PID: {})", "Running".green(), pid);
        } else {
            println!("  Status: {} (stale PID: {})", "Not running".red(), pid);
            // Clean up stale PID
            config::set_daemon_pid(None).await?;
        }
    } else {
        println!("  Status: {}", "Not running".red());
    }
    
    println!("  Check interval: {} hours", config.check_interval_hours);
    
    if let Some(last_check) = config.last_check {
        println!("  Last check: {}", last_check.format("%Y-%m-%d %H:%M:%S UTC"));
        
        let now = chrono::Utc::now();
        let next_check = last_check + chrono::Duration::hours(config.check_interval_hours as i64);
        
        if next_check > now {
            let time_until = next_check - now;
            println!("  Next check: in {} hours", time_until.num_hours());
        } else {
            println!("  Next check: {}", "Due now".yellow());
        }
    } else {
        println!("  Last check: Never");
        println!("  Next check: {}", "Due now".yellow());
    }
    
    Ok(())
}

fn is_process_running(pid: u32) -> bool {
    unsafe {
        libc::kill(pid as i32, 0) == 0
    }
}