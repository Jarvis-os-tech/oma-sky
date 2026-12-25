# Freefall → oma-sky: Linux & Omarchy Roadmap

This roadmap tracks transforming **Freefall** (originally macOS Swift + Windows Rust) into **oma-sky** — a Linux-native voice and screen computer-use agent built first for **Omarchy** (Arch Linux + Hyprland + Quickshell + PipeWire).

```mermaid
flowchart LR
    P0["Phase 0 (Done)<br/>Repo & Portal Fixes"] --> P1["Phase 1<br/>Real Hyprland<br/>Validation"]
    P1 --> P2["Phase 2<br/>Native Wayland<br/>Drive Mode"]
    P2 --> P3["Phase 3<br/>Parallel Client<br/>Pipeline"]
    P2 --> P4["Phase 4<br/>Voice & Local<br/>STT on Linux"]
    P3 --> P5["Phase 5<br/>Quickshell UI &<br/>Guide Overlay"]
    P4 --> P5
    P5 --> P6["Phase 6<br/>Brain Parity &<br/>Arch/Omarchy Pkg"]
```

---

## Phase 0 — Foundation & Portal Fixes *(Completed in `oma-sky`)*

- [x] Created dedicated single-branch protected repo [`Jarvis-os-tech/oma-sky`](https://github.com/Jarvis-os-tech/oma-sky) (`main`).
- [x] Removed macOS (`app/`), Windows (`clients/windows/`), old website/SEO `docs/`, `assets/`, Homebrew cask, and Dependabot bloat.
- [x] Added Hyprland `GlobalShortcuts` manual-bind opt-in (`FREEFALL_ALLOW_EMPTY_SHORTCUT_TRIGGER=1`).
- [x] Added ScreenCast `persist_mode = 2` with atomic `0o600`/`0o700` `restore_token` storage (`~/.freefall/portal-restore.kv`), stale-token retry, and strict Private-mode `SOURCE_WINDOW` check.
- [x] Fixed desktop entry / portal app ID mismatch (`ai.freefall.app.desktop`).
- [x] Added safe shell-free `open "..."` launcher ([`clients/linux/src/launch.rs`](clients/linux/src/launch.rs)): `xdg-open --`, `gtk-launch`, absolute `$PATH` lookup.
- [x] Added `plan::Held`, `synthetic_shift`, and partial-release tracking to `XTestInput` and `RemoteInput`.
- [x] Fixed Linux runtime paths in Python brain ([`src/freefall/cli.py`](src/freefall/cli.py), [`src/freefall/capture/displays_linux.py`](src/freefall/capture/displays_linux.py), [`src/freefall/capture/backends.py`](src/freefall/capture/backends.py), [`src/freefall/act/backend.py`](src/freefall/act/backend.py)).
- [x] Added Arch [`PKGBUILD`](clients/linux/packaging/arch/PKGBUILD), [Omarchy setup guide](clients/linux/packaging/omarchy/README.md), and Linux-only CI workflow.

---

## Phase 1 — Real Hyprland / Omarchy Hardware Validation

> [!IMPORTANT]
> Wayland portals (`ScreenCast`, `PipeWire`, `GlobalShortcuts`) have unit tests and compile with `libpipewire`, but must be verified on a real Omarchy desktop (cannot be run inside a headless Linux VM or Android emulator).

- [ ] **ScreenCast & PipeWire capture** on `xdg-desktop-portal-hyprland` (XDPH):
  - Verify SHM vs. linear DMA-BUF (`MOD_LINEAR = 0`) negotiation across Intel, AMD, and NVIDIA GPUs.
  - Confirm `persist_mode = 2` skips `hyprland-share-picker` on the second launch and `FREEFALL_PORTAL_RESET=1` forces a re-pick.
  - Handle multi-monitor logical scaling / fractional scaling coordinate mapping accurately.
- [ ] **Hyprland stop shortcut**:
  - Verify `hl.bind("SUPER + ESCAPE", hl.dsp.global("ai.freefall.app:freefall-stop"))` triggers immediate stop in `Background` mode.
- [ ] **Private mode & AT-SPI audit on Omarchy apps**:
  - Test single-window capture + AT-SPI element tree on Chromium, Firefox, Ghostty/Foot/Alacritty, Neovim (via terminal), Obsidian, and GTK/Qt apps.
  - Document which apps require `GTK_MODULES` / `QT_LINUX_ACCESSIBILITY_ALWAYS_ON=1` / `--force-renderer-accessibility`.
- [ ] **Hyprland IPC integration** (optional helper via `$HYPRLAND_INSTANCE_SIGNATURE` socket):
  - Read active window class/title/geometry and workspace state without relying on X11 `_NET_WM_PID`.

---

## Phase 2 — Native Wayland Drive Mode (Critical Gap)

`xdg-desktop-portal-hyprland` does **not** implement `org.freedesktop.portal.RemoteDesktop`, and many terminal/TUI/Electron apps on Omarchy expose minimal AT-SPI trees. Drive mode is essential for full usability.

- [ ] **Implement native wlroots virtual input backend** (`clients/linux/src/wlr_input.rs`):
  - Pointer: `zwlr_virtual_pointer_manager_v1` (absolute motion mapped to output dimensions, button press/release, discrete/continuous axis scroll).
  - Keyboard: `zwp_virtual_keyboard_manager_v1` (XKB keymap + evdev keycodes + modifier tracking).
  - Keep `RemoteDesktop` portal backend for GNOME/KDE compatibility.
- [ ] **Fallback option**: optional `uinput` / `ydotool` backend only if compositor rejects virtual protocols.
- [ ] **Safety & Consent**:
  - Wire `plan::Held`, `let_go()`, and `release_all()` into the new backend (already done for XTest and RemoteDesktop).
  - Add an explicit CLI / interactive consent prompt (and `--allow-drive` flag) before lifting the unconditional `--mode drive` refusal in [`clients/core/src/runner.rs`](clients/core/src/runner.rs).
  - Keep `Esc twice` / `Super+Esc` stop monitoring mandatory for Drive mode.

---

## Phase 3 — True Parallel Perception & Action Pipeline

Today, the Python brain overlaps LLM streaming, safety checks, and dispatch via `asyncio`, while [`clients/core/src/runner.rs`](clients/core/src/runner.rs) in `freefall-linux` runs a single-threaded interleaved loop.

- [ ] **Split `freefall-linux` into dedicated threads with bounded channels**:
  - **Perception thread**: PipeWire/X11 capture → change-gate diffing → JPEG encode → ring buffer (latest frame wins, zero backpressure stall).
  - **Input/Safety monitor thread**: XInput2 / GlobalShortcuts / Hyprland IPC events → immediate atomic stop flag + channel.
  - **Transport thread**: Bidirectional WebSocket I/O (never blocks frame capture or stop detection).
  - **Action executor thread**: Serial ordered command execution (`click`, `type`, `press`, `open`) that checks the atomic stop flag before every event.
- [ ] **Latency instrumentation**: Measure capture-to-wire, safety-gate, and dispatch-to-feedback clocks on Linux (`freefall replay`).

---

## Phase 4 — Voice Input & Local Speech-to-Text (STT)

`freefall-linux` is currently `--text "..."` only; voice lives in the Python brain (`src/freefall/audio/`).

- [ ] **Push-to-talk audio capture on Linux**:
  - Capture 16 kHz mono PCM16 directly from **PipeWire** (or `sounddevice`/PortAudio) while the talk shortcut is held.
  - Add a Hyprland Lua global shortcut binding for push-to-talk press/release (e.g., `Super+Space` or `Alt+Space`).
- [ ] **Wire local & cloud STT**:
  - Verify `whisper-local` (`whisper.cpp` on `127.0.0.1:8178`) and ONNX models (`parakeet:v3`, `canary:180m-flash`, `whisper:small`/`turbo`) on Arch Linux (Python 3.12/3.13 + optional CUDA/ROCm).
  - Stream partial transcripts to the brain so planning starts while speaking (matching macOS behavior).
- [ ] **Optional spoken replies**: Support local TTS (`piper` / `espeak-ng`) or OpenAI voice, interruptible on Esc or talk key.

---

## Phase 5 — Omarchy-Native UI & Guide Overlay (Quickshell)

Replace the missing macOS Swift menu-bar app & floating companion with an Omarchy-native desktop shell integration.

- [ ] **Quickshell QML module** (fits Omarchy 4.x Quattro natively):
  - Top bar status indicator showing mode (`Dry-run`, `Background`, `Drive`, `Guide`), active model, and data-sharing state.
  - Compact popover to type commands, switch modes, view running tasks, and stop.
  - Confirmation pill (`Cancel` / `Now` with countdown) for risky actions (send, delete, pay, password, close window).
- [ ] **`wlr-layer-shell` transparent overlay** (for `Guide` mode):
  - Click-through overlay drawing cursor trail, labels, circles, highlights, and arrows on screen.
- [ ] **First-run onboarding & secret storage**:
  - Store API keys via `libsecret` / `secret-tool` (GNOME Keyring / KeePassXC / `org.freedesktop.secrets`) instead of macOS Keychain.
  - Re-theme automatically using Omarchy's active theme palette.

---

## Phase 6 — Full Python Brain Linux Parity & Clean Packaging

- [ ] **Fix `local_platform()` in [`src/freefall/platforms.py`](src/freefall/platforms.py)**:
  - Return `"linux"` when `sys.platform.startswith("linux")` (currently falls back to `"macos"` when `platform=None`).
  - Update the dependent test expectations (`test_platform.py`, `brain_host.py`).
- [ ] **Clean up leftover macOS/Windows test & wording artifacts**:
  - Prune or gate Windows/macOS-only tests that no longer apply to `oma-sky`.
  - Update remaining `"on this Mac"` strings in `src/freefall/cli.py`, `src/freefall/live/agent.py`, and `src/freefall/providers/gemini_computer_use.py`.
- [ ] **Rebrand & package cleanly**:
  - Complete optional rename from internal `freefall` CLI/package names to `oma-sky` (or keep `freefall` alias).
  - Add a **systemd user service** (`oma-sky-brain.service`) for running the brain automatically on login.
  - Publish a clean Arch/AUR `PKGBUILD` plus an `x86_64` tarball / AppImage release workflow in GitHub Actions.
  - Integrate with Omarchy's `omarchy` CLI / keybind setup script (one-command install & Hyprland Lua config snippet).

---

## Priority Order Summary

| Priority | Milestone | User Impact |
|---|---|---|
| **P0** | Phase 1 — Real Hyprland validation | Confirms capture, restore tokens, and stop shortcut on Omarchy |
| **P1** | Phase 2 — Wayland Drive mode (`wlr-virtual-pointer` / `virtual-keyboard`) | Unlocks real clicking/typing on **every** Omarchy app (terminals, browsers, TUIs) |
| **P2** | Phase 3 — Parallel `freefall-linux` pipeline | Makes perception, stop checks, and action feel instant |
| **P3** | Phase 4 — PipeWire mic + local STT | Restores "Talk, it clicks" voice control |
| **P4** | Phase 5 — Quickshell overlay & confirmation pill | Full visual parity with the macOS companion app |
| **P5** | Phase 6 — `local_platform() == "linux"`, `systemd`, AUR pkg | Clean standalone Omarchy distribution |
