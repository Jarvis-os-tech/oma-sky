# Freefall on Omarchy (Arch Linux + Hyprland)

This guide covers building and running `freefall-linux` natively on **Omarchy** (Arch Linux + Hyprland + Quickshell + PipeWire).

## 1. Install dependencies

```bash
sudo pacman -S --needed \
  pipewire libpipewire clang pkgconf base-devel \
  at-spi2-core xdg-desktop-portal xdg-desktop-portal-hyprland xdg-utils gtk3 \
  python uv rustup
```

Install the Rust toolchain (MSRV is `1.85`; upstream CI pins `1.98.1`):

```bash
rustup toolchain install 1.98.1 --profile minimal --component clippy,rustfmt
```

## 2. Build the Python brain and Linux client

```bash
make venv
cargo build --locked --release --manifest-path clients/Cargo.toml -p freefall-linux --features pipewire
```

Install the desktop entry so `org.freedesktop.host.portal.Registry` matches `ai.freefall.app`:

```bash
install -Dm644 clients/linux/packaging/ai.freefall.app.desktop ~/.local/share/applications/ai.freefall.app.desktop
install -Dm644 clients/linux/packaging/freefall.svg ~/.local/share/icons/hicolor/scalable/apps/freefall.svg
```

Or build an Arch package with:

```bash
(cd clients/linux/packaging/arch && makepkg -si)
```

## 3. Configure the Hyprland stop shortcut (required for Background mode)

`xdg-desktop-portal-hyprland` registers `GlobalShortcuts` actions but returns an empty `trigger_description` string, because Hyprland owns the key binding in your compositor config.

Add this binding to your Hyprland config (Omarchy 4.x Lua config):

```lua
hl.bind("SUPER + ESCAPE", hl.dsp.global("ai.freefall.app:freefall-stop"))
```

*(For older hyprlang configs: `bind = SUPER, Escape, global, ai.freefall.app:freefall-stop`.)*

Then run `freefall-linux` with:

```bash
export FREEFALL_ALLOW_EMPTY_SHORTCUT_TRIGGER=1
```

Without this opt-in, `freefall-linux` stays fail-closed on empty `trigger_description` (preserving safety on GNOME/KDE where empty can mean an unconfirmed binding).

## 4. Wayland ScreenCast persistence & troubleshooting

- `freefall-linux` requests `persist_mode = 2` and stores `restore_token` values per capture slot in `~/.freefall/portal-restore.kv` (`0o600` inside `0o700` dir) so `hyprland-share-picker` does not prompt on every launch.
- To force the picker dialog again, set `FREEFALL_PORTAL_RESET=1`.
- If a stale restore token fails (e.g. monitor unplugged or window closed), `freefall-linux` automatically clears that slot and retries once.
- If PipeWire reports `no more input formats` on compressed GPU modifiers, enable `force_shm` in `xdg-desktop-portal-hyprland` config and run `systemctl --user restart xdg-desktop-portal-hyprland`.

## 5. Quick smoke tests

Check environment readiness:

```bash
.venv/bin/python -m freefall.cli doctor
```

Fake-desktop end-to-end test (no portals required):

```bash
# Terminal 1
.venv/bin/python -m freefall.cli serve --provider fake:demo --decider local

# Terminal 2
./clients/target/release/freefall-linux --fake --text "show me a dry run"
```

Real Wayland dry-run:

```bash
FREEFALL_ALLOW_EMPTY_SHORTCUT_TRIGGER=1 ./clients/target/release/freefall-linux --mode dry-run --text "describe what is on screen"
```

Private single-window Background mode (AT-SPI elements only):

```bash
FREEFALL_ALLOW_EMPTY_SHORTCUT_TRIGGER=1 ./clients/target/release/freefall-linux --mode background --private "<app>" --text "press Search"
```

## 6. Known Omarchy / Linux limitations (roadmap)

- **Drive mode on Hyprland**: `xdg-desktop-portal-hyprland` does not implement `org.freedesktop.portal.RemoteDesktop`, and `--mode drive` stays disabled by default in the headless CLI until native Wayland virtual input (`zwlr_virtual_pointer_manager_v1` / `zwp_virtual_keyboard_manager_v1`) and consent UI are wired. (`XTestInput` and `RemoteInput` now track `plan::Held` and release keys/buttons on stop/error.)
- **Voice & overlay**: Live microphone push-to-talk and a Quickshell / `wlr-layer-shell` companion overlay are planned follow-ups.
