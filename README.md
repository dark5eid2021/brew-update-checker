# Brew Update Checker

A Rust CLI tool that automatically checks for Homebrew package updates every 24 hours (configurable) and sends system notifications when updates are available.

## Features

- 🕐 **Scheduled Checks**: Automatically checks for updates every 24 hours (configurable)
- 🔔 **System Notifications**: Sends native notifications on macOS and Linux
- 🎨 **Colored Output**: Beautiful terminal output with colors
- 📋 **List Updates**: View currently outdated packages
- ⚙️ **Configurable**: Adjust check intervals to your preference
- 🔧 **Daemon Mode**: Runs in the background as a daemon

## Installation

### Prerequisites

- Rust (1.70+)
- Homebrew installed and in PATH

### Build from Source

```bash
git clone <repository-url>
cd brew-update-checker
cargo build --release
```

The binary will be available at `target/release/brew-checker`.

### Install to PATH

```bash
cargo install --path .
```

## Usage

### Start the daemon (checks every 24 hours)

```bash
brew-checker start
```

### Stop the daemon

```bash
brew-checker stop
```

### Check daemon status

```bash
brew-checker status
```

### Check for updates immediately

```bash
brew-checker check-now
```

### List outdated packages

```bash
brew-checker list
```

### Configure check interval

```bash
# Set check interval to 12 hours
brew-checker config --interval 12

# View current configuration
brew-checker config
```

### Backup and Rollback Features

```bash
# Create a backup of current package versions
brew-checker backup

# Show available versions for a package
brew-checker rollback git

# Rollback a specific package to a version
brew-checker rollback git 2.41.0

# Restore all packages from a backup
brew-checker restore backup-20240807-143022.json
```

## Configuration

The tool stores its configuration in `~/.config/brew-checker/config.json`. This includes:

- Check interval (in hours)
- Last check timestamp
- Daemon process ID

Backups are stored in `~/.config/brew-checker/backups/` as JSON files containing:

- Timestamp of backup creation
- List of all installed packages with their versions
- Package type (formula or cask)

## Example Output

```
📦 5 outdated packages found:

  git 2.41.0 → 2.42.0
  node 18.17.0 → 20.5.1
  python@3.11 3.11.4 → 3.11.5
  docker 4.21.1 → 4.22.0
  wget 1.21.3 → 1.21.4

Run 'brew upgrade' to update all packages
```

## System Notifications

The tool sends system notifications when updates are available:

- **macOS**: Uses `osascript` with `display notification`
- **Linux**: Uses `notify-send`
- **Fallback**: Console output if notifications fail

## Project Structure

```
src/
├── main.rs          # Entry point and command routing
├── cli.rs           # Command-line interface definitions
├── config.rs        # Configuration management
├── brew.rs          # Homebrew integration
├── daemon.rs        # Daemon lifecycle management
├── scheduler.rs     # Update checking scheduler
└── backup.rs        # Backup and rollback functionality
```

## License

MIT License - see LICENSE file for details.

## Contributing

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Add tests if applicable
5. Submit a pull request

## Troubleshooting

### Daemon won't start
- Ensure Homebrew is installed: `brew --version`
- Check if daemon is already running: `brew-checker status`

### No notifications on Linux
- Install `libnotify-bin`: `sudo apt install libnotify-bin`

### Permission issues
- Ensure the binary has execute permissions: `chmod +x brew-checker`