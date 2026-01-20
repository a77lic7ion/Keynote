# Setup Guide

It seems like **Rust** is missing from your environment or not in your PATH.

## 1. Install Rust

1. Visit [rustup.rs](https://rustup.rs/)
2. Download `rustup-init.exe`
3. Run it and follow the installation (Default options are fine)
4. **Restart your terminal** or computer.

## 2. Verify Installation

Run this to check:

```bash
cargo --version
```

## 3. Run the App

Once Rust is working:

```bash
cd apps/desktop
npm install
npm run tauri dev
```
