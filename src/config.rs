use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Clone)]
pub struct Config {
    pub check_interval_hours: u64,
    pub last_check: Option<DateTime<Utc>>,
    pub daemon_pid: Option<u32>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            check_interval_hours: 24,
            last_check: None,
            daemon_pid: None,
        }
    }
}

pub fn get_config_path() -> Result<PathBuf> {
    let mut path = dirs::home_dir()
        .context("Could not find home directory")?;
    path.push(".config");
    path.push("brew-checker");
    
    if !path.exists() {
        fs::create_dir_all(&path)
            .context("Failed to create config directory")?;
    }
    
    path.push("config.json");
    Ok(path)
}

pub async fn load_config() -> Result<Config> {
    let config_path = get_config_path()?;
    
    if !config_path.exists() {
        return Ok(Config::default());
    }
    
    let content = fs::read_to_string(&config_path)
        .context("Failed to read config file")?;
    
    let config: Config = serde_json::from_str(&content)
        .context("Failed to parse config file")?;
    
    Ok(config)
}

pub async fn save_config(config: &Config) -> Result<()> {
    let config_path = get_config_path()?;
    let content = serde_json::to_string_pretty(config)
        .context("Failed to serialize config")?;
    
    fs::write(&config_path, content)
        .context("Failed to write config file")?;
    
    Ok(())
}

pub async fn set_check_interval(hours: u64) -> Result<()> {
    let mut config = load_config().await?;
    config.check_interval_hours = hours;
    save_config(&config).await
}

pub async fn update_last_check() -> Result<()> {
    let mut config = load_config().await?;
    config.last_check = Some(Utc::now());
    save_config(&config).await
}

pub async fn set_daemon_pid(pid: Option<u32>) -> Result<()> {
    let mut config = load_config().await?;
    config.daemon_pid = pid;
    save_config(&config).await
}

pub async fn show_config() -> Result<()> {
    let config = load_config().await?;
    
    println!("Current configuration:");
    println!("  Check interval: {} hours", config.check_interval_hours);
    
    if let Some(last_check) = config.last_check {
        println!("  Last check: {}", last_check.format("%Y-%m-%d %H:%M:%S UTC"));
    } else {
        println!("  Last check: Never");
    }
    
    if let Some(pid) = config.daemon_pid {
        println!("  Daemon PID: {}", pid);
    } else {
        println!("  Daemon: Not running");
    }
    
    Ok(())
}