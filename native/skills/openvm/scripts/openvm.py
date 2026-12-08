#!/usr/bin/env python3
"""Invoke the app-installed OpenVM CLI without shell interpolation."""
import json
import os
import pathlib
import subprocess
import sys

config = pathlib.Path(__file__).with_name("config.json")
try:
    settings = json.loads(config.read_text())
    cli = settings["cli"]
    environment = dict(os.environ, OPENVM_DATA_DIR=settings["data_dir"])
    result = subprocess.run([cli, *sys.argv[1:]], env=environment, check=False)
    raise SystemExit(result.returncode)
except (OSError, KeyError, ValueError) as error:
    print(f"OpenVM connection failed: {error}. Open the desktop app and reconnect the skill.", file=sys.stderr)
    raise SystemExit(1)
