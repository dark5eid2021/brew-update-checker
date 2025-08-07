use anyhow::{Context, Result};
use chrono::Utc;
use colored::*;
use serde::{Deserialize, Serialize};

use std::fs;
use std::path::PathBuf;
use tokio::process::Command;

#[derive(Serialize, Deserialize, Clone)]
pub struct PackageBackup {
    pub name: String,
    pub version: String,
    pub is_cask: bool,
}

#[derive(Serialize, Deserialize)]
pub struct Backup {
    pub timestamp: chrono::DateTime<Utc>,
    pub packages: Vec<PackageBackup>,
}

pub fn get_backup_dir() -> Result<PathBuf> {
    let mut path = dirs::home_dir()
        .context("Could not find home directory")?;
    path.push(".config");
    path.push("brew-checker");
    path.push("backups");
    
    if !path.exists() {
        fs::create_dir_all(&path)
            .context("Failed to create backup directory")?;
    }
    
    Ok(path)
}

pub async fn create_backup() -> Result<()> {
    println!("{}", "Creating backup of current package versions...".blue());
    
    // Get all installed formulae
    let formulae_output = Command::new("brew")
        .args(&["list", "--formula", "--versions"])
        .output()
        .await
        .context("Failed to get installed formulae")?;
    
    if !formulae_output.status.success() {
        let stderr = String::from_utf8_lossy(&formulae_output.stderr);
        return Err(anyhow::anyhow!("brew list formulae failed: {}", stderr));
    }
    
    // Get all installed casks
    let casks_output = Command::new("brew")
        .args(&["list", "--cask", "--versions"])
        .output()
        .await
        .context("Failed to get installed casks")?;
    
    if !casks_output.status.success() {
        let stderr = String::from_utf8_lossy(&casks_output.stderr);
        return Err(anyhow::anyhow!("brew list casks failed: {}", stderr));
    }
    
    let mut packages = Vec::new();
    
    // Parse formulae
    let formulae_text = String::from_utf8_lossy(&formulae_output.stdout);
    for line in formulae_text.lines() {
        if let Some((name, versions)) = line.split_once(' ') {
            // Take the last (most recent) version if multiple are installed
            if let Some(version) = versions.split_whitespace().last() {
                packages.push(PackageBackup {
                    name: name.to_string(),
                    version: version.to_string(),
                    is_cask: false,
                });
            }
        }
    }
    
    // Parse casks
    let casks_text = String::from_utf8_lossy(&casks_output.stdout);
    for line in casks_text.lines() {
        if let Some((name, versions)) = line.split_once(' ') {
            // Take the last (most recent) version if multiple are installed
            if let Some(version) = versions.split_whitespace().last() {
                packages.push(PackageBackup {
                    name: name.to_string(),
                    version: version.to_string(),
                    is_cask: true,
                });
            }
        }
    }
    
    let backup = Backup {
        timestamp: Utc::now(),
        packages,
    };
    
    // Save backup to file
    let backup_dir = get_backup_dir()?;
    let filename = format!("backup-{}.json", backup.timestamp.format("%Y%m%d-%H%M%S"));
    let backup_path = backup_dir.join(&filename);
    
    let backup_json = serde_json::to_string_pretty(&backup)
        .context("Failed to serialize backup")?;
    
    fs::write(&backup_path, backup_json)
        .context("Failed to write backup file")?;
    
    println!(
        "{} Backup created: {} ({} packages)",
        "✅".green(),
        filename.bold(),
        backup.packages.len()
    );
    
    // List recent backups
    list_recent_backups().await?;
    
    Ok(())
}

pub async fn rollback_package(package_name: &str, target_version: &str) -> Result<()> {
    println!(
        "{} Rolling back {} to version {}...",
        "🔄".yellow(),
        package_name.bold(),
        target_version.bold()
    );
    
    // First, check if the package is currently installed
    let current_info = get_package_info(package_name).await?;
    
    match current_info {
        Some((current_version, is_cask)) => {
            if current_version == target_version {
                println!("{} Package is already at version {}", "ℹ️".blue(), target_version);
                return Ok(());
            }
            
            println!("Current version: {}", current_version.yellow());
            
            // Create a backup before rolling back
            println!("Creating safety backup...");
            create_backup().await?;
            
            if is_cask {
                rollback_cask(package_name, target_version).await?;
            } else {
                rollback_formula(package_name, target_version).await?;
            }
        }
        None => {
            return Err(anyhow::anyhow!(
                "Package '{}' is not currently installed",
                package_name
            ));
        }
    }
    
    Ok(())
}

async fn rollback_formula(package_name: &str, target_version: &str) -> Result<()> {
    // For formulae, we can try to install a specific version
    let versioned_formula = format!("{}@{}", package_name, target_version);
    
    // First try the versioned formula
    let output = Command::new("brew")
        .args(&["install", &versioned_formula])
        .output()
        .await?;
    
    if output.status.success() {
        println!("{} Successfully installed {}", "✅".green(), versioned_formula.bold());
        return Ok(());
    }
    
    // If versioned formula doesn't exist, try to downgrade using extract
    println!("Versioned formula not available, attempting manual downgrade...");
    
    // This is more complex and requires finding the specific commit in Homebrew's history
    // For now, inform the user about limitations
    println!(
        "{} Automatic rollback failed. You may need to:",
        "⚠️".yellow()
    );
    println!("  1. Uninstall current version: brew uninstall {}", package_name);
    println!("  2. Find and install specific version manually");
    println!("  3. Check if versioned formula exists: brew search {}@", package_name);
    
    Err(anyhow::anyhow!("Automatic formula rollback not available for this package"))
}

async fn rollback_cask(package_name: &str, target_version: &str) -> Result<()> {
    println!(
        "{} Cask rollback is limited. You may need to manually:",
        "⚠️".yellow()
    );
    println!("  1. Uninstall: brew uninstall --cask {}", package_name);
    println!("  2. Download version {} from the vendor's website", target_version);
    println!("  3. Install manually or find archived version");
    
    // Homebrew casks typically don't support version-specific installs
    // Users need to handle this manually
    
    Ok(())
}

pub async fn show_available_versions(package_name: &str) -> Result<()> {
    println!("{} Checking available versions for {}...", "🔍".blue(), package_name.bold());
    
    // Check if it's a formula or cask
    let info = get_package_info(package_name).await?;
    
    match info {
        Some((current_version, is_cask)) => {
            println!("Currently installed: {}", current_version.green());
            
            if is_cask {
                println!("\n{} Casks typically don't have multiple versions available through Homebrew.", "ℹ️".blue());
                println!("You may need to check the vendor's website for older versions.");
            } else {
                // Check for versioned formulae
                let search_output = Command::new("brew")
                    .args(&["search", &format!("{}@", package_name)])
                    .output()
                    .await?;
                
                if search_output.status.success() {
                    let search_result = String::from_utf8_lossy(&search_output.stdout);
                    let versions: Vec<&str> = search_result
                        .lines()
                        .filter(|line| line.starts_with(&format!("{}@", package_name)))
                        .collect();
                    
                    if !versions.is_empty() {
                        println!("\n{} Available versioned formulae:", "📦".green());
                        for version in versions {
                            println!("  {}", version);
                        }
                    } else {
                        println!("\n{} No versioned formulae found.", "ℹ️".blue());
                    }
                }
            }
        }
        None => {
            println!("{} Package '{}' is not installed", "❌".red(), package_name);
        }
    }
    
    // Show available backups that contain this package
    show_backups_with_package(package_name).await?;
    
    Ok(())
}

pub async fn restore_from_backup(backup_filename: &str) -> Result<()> {
    let backup_dir = get_backup_dir()?;
    let backup_path = backup_dir.join(backup_filename);
    
    if !backup_path.exists() {
        return Err(anyhow::anyhow!("Backup file '{}' not found", backup_filename));
    }
    
    let backup_content = fs::read_to_string(&backup_path)
        .context("Failed to read backup file")?;
    
    let backup: Backup = serde_json::from_str(&backup_content)
        .context("Failed to parse backup file")?;
    
    println!(
        "{} Restoring from backup: {} ({} packages)",
        "🔄".yellow(),
        backup_filename.bold(),
        backup.packages.len()
    );
    
    println!("Backup created: {}", backup.timestamp.format("%Y-%m-%d %H:%M:%S UTC"));
    
    // Create a safety backup before restoring
    println!("\nCreating safety backup before restore...");
    create_backup().await?;
    
    let mut success_count = 0;
    let mut error_count = 0;
    
    for package in &backup.packages {
        print!("Restoring {}... ", package.name);
        
        match restore_package(package).await {
            Ok(_) => {
                println!("{}", "✅".green());
                success_count += 1;
            }
            Err(e) => {
                println!("{} {}", "❌".red(), e);
                error_count += 1;
            }
        }
    }
    
    println!(
        "\n{} Restore complete: {} successful, {} failed",
        "📊".blue(),
        success_count.to_string().green(),
        error_count.to_string().red()
    );
    
    Ok(())
}

async fn restore_package(package: &PackageBackup) -> Result<()> {
    // Check current status
    let current_info = get_package_info(&package.name).await?;
    
    match current_info {
        Some((current_version, _)) => {
            if current_version == package.version {
                return Ok(()); // Already at correct version
            }
            // Need to change version - this is the complex part
            return rollback_package(&package.name, &package.version).await;
        }
        None => {
            // Package not installed, install it
            let output = if package.is_cask {
                Command::new("brew")
                    .args(&["install", "--cask", &package.name])
                    .output()
                    .await?
            } else {
                // Try versioned formula first
                let versioned_formula = format!("{}@{}", package.name, package.version);
                Command::new("brew")
                    .args(&["install", &versioned_formula])
                    .output()
                    .await?
            };
            
            if !output.status.success() {
                let stderr = String::from_utf8_lossy(&output.stderr);
                return Err(anyhow::anyhow!("Installation failed: {}", stderr));
            }
        }
    }
    
    Ok(())
}

async fn get_package_info(package_name: &str) -> Result<Option<(String, bool)>> {
    // Check if it's a formula
    let formula_output = Command::new("brew")
        .args(&["list", "--formula", "--versions", package_name])
        .output()
        .await?;
    
    if formula_output.status.success() {
        let output_str = String::from_utf8_lossy(&formula_output.stdout);
        if let Some(line) = output_str.lines().next() {
            if let Some((_, versions)) = line.split_once(' ') {
                if let Some(version) = versions.split_whitespace().last() {
                    return Ok(Some((version.to_string(), false)));
                }
            }
        }
    }
    
    // Check if it's a cask
    let cask_output = Command::new("brew")
        .args(&["list", "--cask", "--versions", package_name])
        .output()
        .await?;
    
    if cask_output.status.success() {
        let output_str = String::from_utf8_lossy(&cask_output.stdout);
        if let Some(line) = output_str.lines().next() {
            if let Some((_, versions)) = line.split_once(' ') {
                if let Some(version) = versions.split_whitespace().last() {
                    return Ok(Some((version.to_string(), true)));
                }
            }
        }
    }
    
    Ok(None)
}

async fn list_recent_backups() -> Result<()> {
    let backup_dir = get_backup_dir()?;
    
    let mut entries: Vec<_> = fs::read_dir(&backup_dir)?
        .filter_map(|entry| entry.ok())
        .filter(|entry| {
            entry.path().extension()
                .map(|ext| ext == "json")
                .unwrap_or(false)
        })
        .collect();
    
    entries.sort_by_key(|entry| entry.metadata().unwrap().modified().unwrap());
    entries.reverse(); // Most recent first
    
    if entries.is_empty() {
        return Ok(());
    }
    
    println!("\n{} Recent backups:", "📋".blue());
    for (i, entry) in entries.iter().take(5).enumerate() {
        let filename = entry.file_name();
        let filename_str = filename.to_string_lossy();
        
        if let Ok(metadata) = entry.metadata() {
            if let Ok(modified) = metadata.modified() {
                let datetime: chrono::DateTime<Utc> = modified.into();
                println!(
                    "  {}. {} ({})",
                    i + 1,
                    filename_str.bold(),
                    datetime.format("%Y-%m-%d %H:%M")
                );
            }
        }
    }
    
    println!("\nUse: {} to restore from a backup", "brew-checker restore <backup-file>".italic());
    
    Ok(())
}

async fn show_backups_with_package(package_name: &str) -> Result<()> {
    let backup_dir = get_backup_dir()?;
    
    let entries: Vec<_> = fs::read_dir(&backup_dir)?
        .filter_map(|entry| entry.ok())
        .filter(|entry| {
            entry.path().extension()
                .map(|ext| ext == "json")
                .unwrap_or(false)
        })
        .collect();
    
    let mut found_backups = Vec::new();
    
    for entry in entries {
        let content = fs::read_to_string(entry.path()).ok();
        if let Some(content) = content {
            if let Ok(backup) = serde_json::from_str::<Backup>(&content) {
                for pkg in &backup.packages {
                    if pkg.name == package_name {
                        found_backups.push((
                            entry.file_name().to_string_lossy().to_string(),
                            backup.timestamp,
                            pkg.version.clone(),
                        ));
                        break;
                    }
                }
            }
        }
    }
    
    if !found_backups.is_empty() {
        println!("\n{} Backups containing {}:", "📦".green(), package_name.bold());
        found_backups.sort_by(|a, b| b.1.cmp(&a.1)); // Most recent first
        
        for (filename, timestamp, version) in found_backups.iter().take(5) {
            println!(
                "  {} - version {} ({})",
                filename.bold(),
                version.green(),
                timestamp.format("%Y-%m-%d %H:%M")
            );
        }
    }
    
    Ok(())
}