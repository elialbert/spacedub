"""Shared by the panel and the stream relay: config and the bind address."""

import subprocess
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parent.parent


def load_config(name: str) -> dict:
    with open(ROOT / "config" / name) as f:
        return yaml.safe_load(f) or {}


def tailscale_ip() -> str:
    """The Tailscale IPv4 address. The panel and stream bind here and nowhere
    else. Raises if Tailscale is down, so the service fails and systemd
    retries; it never falls back to another address."""
    out = subprocess.run(
        ["tailscale", "ip", "-4"], capture_output=True, text=True, timeout=10
    )
    ip = out.stdout.strip().splitlines()[0] if out.stdout.strip() else ""
    if out.returncode != 0 or not ip.startswith("100."):
        raise RuntimeError(f"no Tailscale address: {out.stderr.strip() or out.stdout!r}")
    return ip
