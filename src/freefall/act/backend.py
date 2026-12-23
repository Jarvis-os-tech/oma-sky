"""Choose the OS input backend: dry-run records events, live posts them."""

from __future__ import annotations

import sys

from .quartz import DryRunBackend


def live_backend():
    if sys.platform == "win32":
        from .windows import WindowsBackend

        return WindowsBackend()
    if sys.platform == "darwin":
        from .quartz import QuartzBackend

        return QuartzBackend()
    raise RuntimeError(
        "Direct Python --live input is not supported on Linux; use the freefall-linux Rust client "
        "(with `freefall serve`) or run with --dry-run."
    )


def make_input_backend(live: bool):
    return live_backend() if live else DryRunBackend()
