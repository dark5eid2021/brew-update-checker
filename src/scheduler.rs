use anyhow::Result;
use chrono::{Duration, Utc};
use tokio::time::{sleep, Duration as TokioDuration};

use crate::{brew, config};

pub async fn run_scheduler() -> Result<()> {
    loop {
        let config = config::load_config().await?;
        
        let should_check = if let Some(last_check) = config.last_check {
            let now = Utc::now();
            let next_check_time = last_check + Duration::hours(config.check_interval_hours as i64);
            now >= next_check_time
        } else {
            // Never checked before
            true
        };
        
        if should_check {
            println!("🔍 Performing scheduled check for outdated packages...");
            
            match brew::check_updates(false).await {
                Ok(packages) => {
                    if !packages.is_empty() {
                        send_notification(&packages).await;
                    }
                }
                Err(e) => {
                    eprintln!("Error checking for updates: {}", e);
                }
            }
        }
        
        // Sleep for 1 hour before checking again
        sleep(TokioDuration::from_secs(3600)).await;
    }
}

async fn send_notification(packages: &[brew::Package]) {
    let count = packages.len();
    let title = format!("Homebrew Updates Available ({})", count);
    
    let mut message = String::new();
    for (i, package) in packages.iter().enumerate() {
        if i < 5 {  // Show first 5 packages
            message.push_str(&format!(
                "{}: {} → {}\n", 
                package.name, 
                package.current_version, 
                package.latest_version
            ));
        }
    }
    
    if count > 5 {
        message.push_str(&format!("... and {} more packages", count - 5));
    }
    
    // Try to send system notification
    if let Err(e) = send_system_notification(&title, &message).await {
        // Fallback to console output
        println!("📬 {}", title);
        for package in packages {
            println!(
                "  {} {} → {}",
                package.name,
                package.current_version,
                package.latest_version
            );
        }
        eprintln!("Note: System notification failed: {}", e);
    }
}

async fn send_system_notification(title: &str, message: &str) -> Result<()> {
    // Try different notification systems based on OS
    #[cfg(target_os = "macos")]
    {
        use tokio::process::Command;
        
        let output = Command::new("osascript")
            .args(&[
                "-e",
                &format!(
                    "display notification \"{}\" with title \"{}\"",
                    message.replace('\n', "\\n"),
                    title
                ),
            ])
            .output()
            .await?;
        
        if !output.status.success() {
            return Err(anyhow::anyhow!("osascript notification failed"));
        }
    }
    
    #[cfg(target_os = "linux")]
    {
        use tokio::process::Command;
        
        let output = Command::new("notify-send")
            .args(&[title, message])
            .output()
            .await?;
        
        if !output.status.success() {
            return Err(anyhow::anyhow!("notify-send failed"));
        }
    }
    
    #[cfg(not(any(target_os = "macos", target_os = "linux")))]
    {
        return Err(anyhow::anyhow!("System notifications not supported on this platform"));
    }
    
    Ok(())
}