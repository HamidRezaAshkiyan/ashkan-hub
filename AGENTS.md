# AGENTS.md — Ashkan Hub

## Overview

**Ashkan Hub** (`ashkan-hub`) is a cross-platform (macOS & Windows) unified App Manager, Installer, and Changelog Viewer for HamidReza Ashkiyan's apps and tools. It combines a shared Rust core (`crates/core`), a standalone CLI (`crates/cli` → `ashkan-hub`), and a Tauri v2 + React 19 + Tailwind CSS 4 desktop app (`src-tauri` + `src/`).

## Tech Stack & Requirements

- **Backend & CLI (Rust, edition 2021)**: Cargo workspace (`crates/core`, `crates/cli`, `src-tauri`), `tokio`, `reqwest` (`rustls-tls`), `semver`, `sha2`, `zip`, `flate2`, `tar`, `clap`, `indicatif`, `comfy-table`, Tauri `2` (`tauri-plugin-opener`, `tauri-plugin-dialog`)
- **Frontend**: React `19.1`, TypeScript `5.8`, Vite `6.3` (port `1420`), Tailwind CSS `4.1`, Zustand `5`, `lucide-react`, `react-markdown`, `remark-gfm`, `qrcode.react`
- **Bootstrap Scripts**: `scripts/install.sh` (macOS/Linux) and `scripts/install.ps1` (Windows PowerShell 7 `#Requires -Version 7.0`)

## Repository Structure

```text
ashkan-hub/
├── Cargo.toml                 # Cargo workspace root
├── catalog.json               # Public Windows/macOS + Android QR catalog (never add private repos)
├── package.json               # Frontend & Tauri scripts
├── scripts/
│   ├── install.sh             # macOS/Linux bootstrapper
│   └── install.ps1            # Windows PowerShell 7 bootstrapper
├── crates/
│   ├── core/src/              # Shared catalog, GitHub API + ETag cache, detector, installer, storage
│   └── cli/src/main.rs        # Standalone `ashkan-hub` CLI
├── src-tauri/src/             # Tauri v2 IPC commands & event emitter
└── src/                       # React 19 + Tailwind 4 desktop UI
```

## Development & Verification Commands

```bash
# Install frontend deps & type-check/build
npm install
npm run build

# Run Rust workspace tests
cargo test --workspace

# Run CLI
cargo run -p ashkan-hub-cli -- list

# Run Desktop App in dev mode or build bundle
npm run tauri:dev
npm run tauri:build
```

## Conventions & Gotchas

- **Public Catalog Hygiene**: Never hardcode private repository names in `catalog.json`. Private releases are discovered dynamically at runtime via `GitHubClient::discover_private_apps` when `include_private_repos` is enabled and the user is authenticated (`gh auth token` or PAT).
- **Shared State**: Both GUI and CLI persist state in `~/.ashkan-hub/` (`installed.json`, `settings.json`, `cache.json`).
- **Android Apps**: Kept in the `android_qr` category so the desktop app renders a scannable QR code to GitHub Releases rather than attempting desktop installation.
