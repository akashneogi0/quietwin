# quietwin

A fast, reversible Windows background process manager written in Rust.

> **Why is there no `.exe` inside the ZIP?**  
> This download contains the Rust **source code** (compiled natively for Windows on your machine or via GitHub Actions). Follow either option below to produce `quietwin.exe`.

## Option 1 — One-click local build on Windows (Recommended)

1. Unzip this folder on your Windows PC.
2. Double-click **`build.bat`**.
   - If Rust isn't installed yet, it prompts to install it via `winget` or opens `https://rustup.rs/`.
   - Once Rust is installed, it compiles `cargo build --release` and copies **`quietwin.exe`** straight into this folder.

## Option 2 — Build in the cloud (no local Rust install)

1. Upload this unzipped folder to a new GitHub repository.
2. Open the **Actions** tab, select **Build Windows EXE**, and run it.
3. Download the compiled **`quietwin-windows-exe`** artifact containing `quietwin.exe`.

## Manual build via PowerShell

```powershell
cargo build --release
```

Output location: `target\release\quietwin.exe`

## Features

- Groups running background processes by application (e.g., Chrome, Edge, Steam, Adobe, Discord)
- Hardcoded Windows Core guardrails prevent killing `csrss.exe`, `lsass.exe`, `dwm.exe`, `explorer.exe`, or critical `svchost.exe` hosts
- Forcefully terminates process trees and disables persistence hooks so apps stay off across reboots
- Saves exact original states atomically to `%APPDATA%\quietwin\quietwin\config\state.json`
- One-click **Restore** (per app) and **Restore All** to undo everything cleanly

## Usage

- Double-click `quietwin.exe` to launch the native desktop interface.
- List running background apps: `quietwin.exe list`
- Kill & disable one app: `quietwin.exe kill steam`
- Kill & disable all safe apps: `quietwin.exe kill-all`
- Restore one app (and optionally relaunch): `quietwin.exe restore steam --relaunch`
- Restore everything back to normal: `quietwin.exe restore-all`

## Safety & Privileges

This build embeds a `requireAdministrator` manifest so Windows prompts for UAC elevation to pause HKLM Run keys, Services, and Scheduled Tasks.
