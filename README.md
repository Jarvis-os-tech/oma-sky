# oma-sky

Open-source, model-agnostic **voice and screen computer-use agent for Linux**, built first for **Omarchy** (Arch Linux + Hyprland + Quickshell + PipeWire).

Derived from the MIT-licensed brain, protocol, and Rust client architecture (`src/freefall`, `clients/core`, `clients/linux`). All macOS and Windows apps, installers, and assets have been removed so development is focused purely on Linux.

## Architecture

- **Rust Linux client (`clients/linux/`, `clients/core/`)**:
  - **Wayland (Hyprland / Omarchy)**: ScreenCast portal + PipeWire frame capture (SHM and linear DMA-BUF), `persist_mode = 2` with atomic `0o600`/`0o700` `restore_token` storage (`~/.freefall/portal-restore.kv`), and `GlobalShortcuts` stop shortcut support (with `FREEFALL_ALLOW_EMPTY_SHORTCUT_TRIGGER=1` opt-in for Hyprland manual binds).
  - **X11**: Root window capture, Private-mode Composite + Damage per-window capture, XTest drive input with `plan::Held` and synthetic `Shift_L` tracking, and XInput2 raw Escape monitor.
  - **Accessibility**: AT-SPI over D-Bus (`zbus`), Private-mode element actions (`press #N`, `type #N`, `focus #N`), password fields excluded.
  - **Safe launcher (`launch.rs`)**: Shell-free `open "..."` via `xdg-open --`, `gtk-launch`, or absolute `$PATH` lookup.
- **Python brain (`src/freefall/`)**:
  - Local loopback WebSocket server (`freefall serve`, `ws://127.0.0.1:8765/v1/session`).
  - Works with OpenAI, Anthropic, Google Gemini, OpenRouter, DeepSeek, Ollama, LM Studio, vLLM, or offline `fake:demo`.
  - Streaming line-by-line command parsing with overlapped safety gate checks and MCP server (`freefall mcp`).

## Quick Start on Omarchy (Arch Linux)

See [`clients/linux/packaging/omarchy/README.md`](clients/linux/packaging/omarchy/README.md) for full setup, Hyprland Lua keybinds, and troubleshooting.

```bash
# 1. Install system dependencies
sudo pacman -S --needed \
  pipewire libpipewire clang pkgconf base-devel \
  at-spi2-core xdg-desktop-portal xdg-desktop-portal-hyprland xdg-utils gtk3 \
  python uv rustup

# 2. Set up Python brain and build Rust Linux client
make venv
cargo build --locked --release --manifest-path clients/Cargo.toml -p freefall-linux --features pipewire

# 3. Install desktop entry for xdg-desktop-portal app ID matching
install -Dm644 clients/linux/packaging/ai.freefall.app.desktop ~/.local/share/applications/ai.freefall.app.desktop
install -Dm644 clients/linux/packaging/freefall.svg ~/.local/share/icons/hicolor/scalable/apps/freefall.svg
```

### Hyprland stop shortcut (required for Background mode)

```lua
hl.bind("SUPER + ESCAPE", hl.dsp.global("ai.freefall.app:freefall-stop"))
```

```bash
export FREEFALL_ALLOW_EMPTY_SHORTCUT_TRIGGER=1
```

### Arch Package (`PKGBUILD`)

```bash
(cd clients/linux/packaging/arch && makepkg -si)
```

## Smoke Tests & Development

```bash
# Environment check
.venv/bin/python -m freefall.cli doctor

# Rust checks (with PipeWire)
cargo clippy --locked --manifest-path clients/Cargo.toml -p freefall-client-core -p freefall-linux --all-targets --features freefall-linux/pipewire -- -D warnings
FREEFALL_PYTHON=$(pwd)/.venv/bin/python cargo test --locked --manifest-path clients/Cargo.toml -p freefall-client-core -p freefall-linux --features freefall-linux/pipewire

# Real X11 + AT-SPI + GTK3 end-to-end test
FREEFALL_PYTHON=$(pwd)/.venv/bin/python clients/linux/scripts/e2e.sh

# Fake-desktop dry run (Terminal 1 & Terminal 2)
.venv/bin/python -m freefall.cli serve --provider fake:demo --decider local
./clients/target/release/freefall-linux --fake --text "show me a dry run"
```

## License

MIT — see [`LICENSE`](LICENSE).
