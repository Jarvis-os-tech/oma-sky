"""Linux display enumeration via mss (X11), with a safe fallback when unavailable."""

from __future__ import annotations

import os

from ..types import DisplayGeometry


def list_displays() -> list[DisplayGeometry]:
    if os.environ.get("WAYLAND_DISPLAY") and not os.environ.get("DISPLAY"):
        return []
    try:
        import mss
    except Exception:
        return []
    out: list[DisplayGeometry] = []
    try:
        with mss.MSS() as sct:
            # Index 0 is the combined virtual desktop; 1..N are physical monitors.
            monitors = list(sct.monitors)[1:] or list(sct.monitors)[:1]
            for idx, m in enumerate(monitors, start=1):
                out.append(
                    DisplayGeometry(
                        display_id=idx,
                        x=float(m.get("left", 0)),
                        y=float(m.get("top", 0)),
                        width_pt=float(m.get("width", 0)),
                        height_pt=float(m.get("height", 0)),
                        scale=1.0,
                        is_main=idx == 1,
                    )
                )
    except Exception:
        return []
    return out


def cursor_position() -> tuple[float, float]:
    return 0.0, 0.0
