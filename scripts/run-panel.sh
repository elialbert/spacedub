#!/bin/sh
root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root/panel" && exec uv run --frozen python server.py
