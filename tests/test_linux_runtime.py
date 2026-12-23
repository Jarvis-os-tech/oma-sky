"""Linux-specific behavior checks for CLI doctor, capture backend, and live input guard."""

from __future__ import annotations

import pytest

from freefall import cli
from freefall.act import backend as act_backend
from freefall.capture import backends as capture_backends


def test_perm_checks_linux_reports_wayland_and_x11(monkeypatch):
    monkeypatch.setattr(cli.sys, "platform", "linux")
    monkeypatch.setenv("WAYLAND_DISPLAY", "wayland-1")
    monkeypatch.delenv("DISPLAY", raising=False)
    rows = cli._perm_checks()
    by_name = {name: (status, why) for name, status, why in rows}
    assert by_name["Display"][0] == "ok"
    assert "Wayland" in by_name["Display"][1]
    assert "PipeWire" in by_name
    assert "Accessibility" in by_name

    monkeypatch.delenv("WAYLAND_DISPLAY", raising=False)
    monkeypatch.setenv("DISPLAY", ":0")
    rows = cli._perm_checks()
    by_name = {name: (status, why) for name, status, why in rows}
    assert by_name["Display"] == ("ok", "X11 (:0)")
    assert "PipeWire" not in by_name

    monkeypatch.delenv("DISPLAY", raising=False)
    rows = cli._perm_checks()
    by_name = {name: (status, why) for name, status, why in rows}
    assert by_name["Display"][0] == "MISSING"


def test_macos_fixes_and_freefall_app_hints_skipped_on_linux(monkeypatch):
    monkeypatch.setattr(cli.sys, "platform", "linux")
    assert cli.terminal_permission_fixes([("Screen Recording", "MISSING", "capture")], "Foot") == []

    fixes: list[str] = []
    from freefall.config import Config

    cli._model_fixes(fixes, set(), set(), Config(provider="openrouter:test/model"), (None, None))
    assert fixes
    assert "Freefall.app" not in fixes[0]
    assert "OPENROUTER_API_KEY" in fixes[0]


def test_capture_and_live_input_guards_on_linux(monkeypatch):
    monkeypatch.setattr(capture_backends.sys, "platform", "linux")
    with pytest.raises(capture_backends.CaptureError, match="--exclude-app requires macOS"):
        capture_backends.make_backend(exclude_bundle_ids=["com.example.app"])
    with pytest.raises(capture_backends.CaptureError, match="sck is macOS-only"):
        capture_backends.make_backend(prefer="sck")

    monkeypatch.setenv("WAYLAND_DISPLAY", "wayland-1")
    monkeypatch.delenv("DISPLAY", raising=False)
    with pytest.raises(capture_backends.CaptureError, match="freefall-linux"):
        capture_backends.make_backend(prefer="auto")

    monkeypatch.setattr(act_backend.sys, "platform", "linux")
    with pytest.raises(RuntimeError, match="freefall-linux"):
        act_backend.live_backend()
