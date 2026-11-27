# Ashkan Hub

🌐 **Live Portal & Directory**: https://hamidrezaashkiyan.github.io/ashkan-hub/

Unified **Windows & macOS** Desktop App Store + CLI to discover, install, update, uninstall, and inspect release changelogs for all [HamidRezaAshkiyan](https://github.com/HamidRezaAshkiyan) apps and tools in one place.

## Features

- **Windows & macOS Focused Catalog**: Desktop apps (`Aegis`, `Clop-rs`, `Folio`, `Ophiuchi-rs`, `PadDisplay`, `PomoPet`, `Umbra`, `Caps-Lang`, `Pomodoro Command Palette`, `Hafez`, `Persian But Better`), CLI & DevTools (`ashkan-card-dnx`, `notion-tui`, `open-fonts-installer`, `rtl-patch`, `agent-bridge`), and Obsidian plugins (`folio-obsidian`, `obsidian-persian-calendar`).
- **Android (QR Code Tab)**: Lightweight QR code viewer for mobile apps (`KartNegar`, `KharjNegar`, `Hafez Controller`) — scan with your phone to jump straight to GitHub Releases or the latest APK.
- **1-Click Install, Update & Uninstall**: Handles `.dmg`, `.pkg`, `.app.zip`, `.exe` installers, `.msi`, `.msix`, `.zip`, raw binaries, `.NET` tools, `pip` wheels, `npm` globals, and Obsidian vault plugins — with SHA256 verification when checksums are published.
- **Markdown Changelog Timeline**: Browse full GitHub Release notes across versions directly inside the app or via `ashkan-hub changelog <app>`.
- **Optional Private Releases Discovery**: Public repository stays 100% clean of private repo references; sign in via `gh` CLI or a Personal Access Token and enable **Auto-discover private GitHub releases** to manage private apps locally.
- **Shared GUI + CLI Ledger**: Both the Tauri desktop app and the `ashkan-hub` CLI share `~/.ashkan-hub/installed.json`, plus automatic detection of already-installed apps.

## Quick Install

### macOS (Bash)
```bash
curl -fsSL https://raw.githubusercontent.com/HamidRezaAshkiyan/ashkan-hub/main/scripts/install.sh | bash
```

### Windows (PowerShell 7)
```powershell
irm https://raw.githubusercontent.com/HamidRezaAshkiyan/ashkan-hub/main/scripts/install.ps1 | iex
```

## CLI Usage

```bash
# List Windows/macOS apps for your OS with installed vs. latest versions
ashkan-hub list

# Show all platforms & Android QR apps
ashkan-hub list --all-os

# Inspect all available installers for an app
ashkan-hub info folio

# Read release changelogs
ashkan-hub changelog aegis --limit 5

# Install, update, or uninstall
ashkan-hub install umbra
ashkan-hub update --all
ashkan-hub uninstall umbra

# Use your GitHub CLI token & enable private repo discovery
ashkan-hub auth use-gh
ashkan-hub auth private true
ashkan-hub sync
```

## Development

```bash
npm install
npm run build
cargo test --workspace

# Run desktop app in dev mode
npm run tauri:dev

# Run CLI locally
cargo run -p ashkan-hub-cli -- list
```

## License

MIT
