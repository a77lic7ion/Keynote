# Key Forge 🛡️

**The Open-Source, Privacy-First Input Platform for Windows.**

Key Forge is a high-performance input remapping engine designed to rival proprietary software like Razer Synapse or Corsair iCUE, but with an open ecosystem, zero kernel drivers, and complete privacy.

![License](https://img.shields.io/badge/license-MIT-blue.svg)
![Platform](https://img.shields.io/badge/platform-Windows-blue)
![Stack](https://img.shields.io/badge/built%20with-Rust%20%2B%20Tauri-orange)

## 🚀 Features (Milestone 1)

* **Raw Input Engine**: Direct low-latency capture of keyboard events via Windows API.
* **Device Discrimination**: Distinguishes between multiple keyboards (e.g., standard keyboard vs. programmable keypad).
* **Context Awareness**: Detects the active foreground window/process to enable per-app profiles.
* **Zero Kernel Drivers**: Uses strictly safe user-mode APIs (`WM_INPUT`, `RIDEV_INPUTSINK`) for maximum stability and security.
* **Event-Driven Architecture**: High-speed Rust backend bridged to a lightweight UI.

## 🏗️ Architecture

Key Forge follows a strict interaction flow to ensure performance and safety:

`HID Hardware` → `Raw Input (Rust)` → `Remap Engine` → `Plugin Host` → `UI Overlay`

* **Core**: Pure Rust engine for millisecond-level processing.
* **Frontend**: Tauri (HTML/CSS/JS) for a resource-efficient UI.
* **Security**: No keylogging to disk, no network transmission of keystrokes.

## 🛠️ Prerequisites

* **Rust**: [Install via Rustup](https://rustup.rs/) (Required for the backend).
* **Node.js**: [Install LTS](https://nodejs.org/) (Required for the frontend).
* **WebView2**: (Standard on Windows 10/11).

## ⚡ Quick Start

You can use the included `start.bat` for a one-click launch, or run manually:

1. **Clone the repository:**

    ```bash
    git clone https://github.com/yourusername/key-forge.git
    cd key-forge
    ```

2. **Install Frontend Dependencies:**

    ```bash
    cd apps/desktop
    npm install
    ```

3. **Run Development Mode:**

    ```bash
    npm run tauri dev
    ```

## 🤝 Contributing

We welcome contributions! Please see `docs/contributing.md` for details on the plugin API and core engine rules.

### Core Rules

* All Rust code must compile on stable.
* No new kernel drivers.
* Cloud features must be opt-in.

---
*Built with ❤️ by Antigravity*
