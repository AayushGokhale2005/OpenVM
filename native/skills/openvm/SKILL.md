---
name: openvm
description: Operate a disposable Ubuntu computer through the local OpenVM app, using its real graphical desktop or shell. Use for GUI interaction, screenshots, code execution, dependency installation, and experiments in an OpenVM-managed Linux session.
---

# OpenVM

Use `scripts/openvm.py` in this skill directory. It calls the installed Rust CLI, uses the app's private local endpoint configuration, and prints JSON. OpenVM must be running. No credentials are embedded in these instructions.

## System access

```bash
python3 <skill-directory>/scripts/openvm.py status
python3 <skill-directory>/scripts/openvm.py create --name experiment --memory 1024 --wait
python3 <skill-directory>/scripts/openvm.py exec <id> --command 'cat /etc/os-release; python3 --version'
python3 <skill-directory>/scripts/openvm.py exec <id> --timeout 300 --command 'sudo apt-get update && sudo apt-get install -y python3-venv'
```

Commands execute as `ubuntu` with passwordless sudo inside the VM, never as host shell commands. Check the returned exit code and stderr. Output is bounded and returned only when requested.

## GUI access to the same computer

```bash
python3 <skill-directory>/scripts/openvm.py desktop <id>
python3 <skill-directory>/scripts/openvm.py screenshot <id> --output /absolute/path/ubuntu.jpg
python3 <skill-directory>/scripts/openvm.py input <id> --kind click --x 120 --y 300
python3 <skill-directory>/scripts/openvm.py input <id> --kind key --key ctrl+alt+t
python3 <skill-directory>/scripts/openvm.py input <id> --kind text --text 'echo hello'
python3 <skill-directory>/scripts/openvm.py input <id> --kind key --key Return
```

`desktop` installs and starts real Xfce/X11 in Ubuntu on first use; allow several minutes for package installation. Agent-only sessions remain headless until this is requested. Screenshot coordinates are 1280 × 800. Read the screenshot before choosing coordinates, then capture again to verify the outcome. The guest framebuffer is real; do not infer a GUI result solely from a successful input response.

Mouse input supports `move`, `down`, `up`, and `click`, with buttons 1/2/3 for left/middle/right and 4/5 for scrolling. Use down → move → up for dragging. Key names follow X11/xdotool, such as `Return`, `Escape`, `Tab`, `BackSpace`, or `ctrl+s`. Type arbitrary text with `--kind text`; do not construct a key name from untrusted text. Add `--output /absolute/path/after.jpg` to an input command when an updated frame is wanted immediately. No continuous video stream is required.

GUI and shell share the same filesystem and processes. For example, create a text file through a graphical editor, then inspect it with a shell command. Use whichever interface fits the authorized task.

## Lifecycle and permissions

```bash
python3 <skill-directory>/scripts/openvm.py destroy <id>
```

Use a fresh session for an independent experiment. Default lifetime is one hour. Disk overlays, guest SSH keys, and RAM backing files are deleted on destruction/expiry. Preserve requested outputs before destroying the session; there is no automatic file-transfer bridge.

The skill does not expand the user's authorization or bypass normal agent permissions. Do not read unrelated host credentials, modify Codex settings, or expose the loopback API/token remotely. If the service stops, boot fails, or memory is insufficient, report it rather than claiming success.

Configured RAM, balloon target, actual guest memory, host QEMU RSS, and allocated RAM-file blocks are different metrics. Demand paging and ballooning do not make active working memory free and are not remote RAM streaming.
