use anyhow::{Context, Result};
use colored::*;
use std::process::Command;
use tokio::process::Command as AsyncCommand;

pub struct Package {
    pub name: String,
    pub current_version: String,
    pub latest_version: String,
}

impl Package {
    pub fn new(name: String, current_version: String, latest_version: String) -> Self {
        Self {
            name,
            current_version,
            latest_version,
        }
    }
}

pub async fn check_updates(verbose: bool) -> Result<Vec<Package>> {
    if verbose {
        println!("{}", "Checking for Homebrew updates...".blue());
    }
    
    // Update Homebrew database first
    let update_output = AsyncCommand::new("brew")
        .arg("update")
        .output()
        .await
        .context("Failed to run 'brew update'")?;
    
    if !update_output.status.success() {
        let stderr = String::from_utf8_lossy(&update_output.stderr);
        return Err(anyhow::anyhow!("brew update failed: {}", stderr));
    }
    
    // Get outdated packages
    let outdated_output = AsyncCommand::new("brew")
        .arg("outdated")
        .arg("--json")
        .output()
        .await
        .context("Failed to run 'brew outdated'")?;
    
    if !outdated_output.status.success() {
        let stderr = String::from_utf8_lossy(&outdated_output.stderr);
        return Err(anyhow::anyhow!("brew outdated failed: {}", stderr));
    }
    
    let outdated_json = String::from_utf8_lossy(&outdated_output.stdout);
    let outdated_packages: serde_json::Value = serde_json::from_str(&outdated_json)
        .context("Failed to parse brew outdated JSON output")?;
    
    let mut packages = Vec::new();
    
    if let Some(formulae) = outdated_packages["formulae"].as_array() {
        for formula in formulae {
            if let (Some(name), Some(installed_versions), Some(current_version)) = (
                formula["name"].as_str(),
                formula["installed_versions"].as_array(),
                formula["current_version"].as_str(),
            ) {
                if let Some(installed_version) = installed_versions.first().and_then(|v| v.as_str()) {
                    packages.push(Package::new(
                        name.to_string(),
                        installed_version.to_string(),
                        current_version.to_string(),
                    ));
                }
            }
        }
    }
    
    if let Some(casks) = outdated_packages["casks"].as_array() {
        for cask in casks {
            if let (Some(name), Some(installed_versions), Some(current_version)) = (
                cask["name"].as_str(),
                cask["installed_versions"].as_array(),
                cask["current_version"].as_str(),
            ) {
                if let Some(installed_version) = installed_versions.first().and_then(|v| v.as_str()) {
                    packages.push(Package::new(
                        name.to_string(),
                        installed_version.to_string(),
                        current_version.to_string(),
                    ));
                }
            }
        }
    }
    
    if verbose {
        display_results(&packages);
    }
    
    // Update last check time
    crate::config::update_last_check().await?;
    
    Ok(packages)
}

pub async fn list_outdated() -> Result<()> {
    let packages = check_updates(false).await?;
    display_results(&packages);
    Ok(())
}

fn display_results(packages: &[Package]) {
    if packages.is_empty() {
        println!("{}", "✅ All packages are up to date!".green());
        return;
    }
    
    println!("{}", format!("📦 {} outdated packages found:", packages.len()).yellow());
    println!();
    
    for package in packages {
        println!(
            "  {} {} → {}",
            package.name.bold(),
            package.current_version.red(),
            package.latest_version.green()
        );
    }
    
    println!();
    println!("{}", "Run 'brew upgrade' to update all packages".blue());
}

pub fn is_brew_installed() -> bool {
    Command::new("which")
        .arg("brew")
        .output()
        .map(|output| output.status.success())
        .unwrap_or(false)
}