"""Shared by the panel and the stream relay: config and the bind address."""

import os
import subprocess
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parent.parent


def load_config(name: str) -> dict:
    """A config file. With SPACEDUB_INSTANCE=dev set, system.yaml comes back
    with the private development engine's names and ports (see
    scripts/run-engine.sh)."""
    with open(ROOT / "config" / name) as f:
        cfg = yaml.safe_load(f) or {}
    inst = os.environ.get("SPACEDUB_INSTANCE", "")
    if name == "system.yaml" and inst and inst != "live":
        cfg["engine_client"] += "_" + inst
        for key in ("engine_osc_port", "panel_osc_port", "panel_port"):
            cfg[key] = int(cfg[key]) + 10
    return cfg


def load_local() -> dict:
    """config/local.yaml: where this machine finds things that are not the
    repo's business (config/local.example.yaml lists them). It is ignored
    by git, and without it the outside inputs are simply off."""
    try:
        with open(ROOT / "config" / "local.yaml") as f:
            return yaml.safe_load(f) or {}
    except OSError:
        return {}


def instance() -> str:
    return os.environ.get("SPACEDUB_INSTANCE", "") or "live"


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
