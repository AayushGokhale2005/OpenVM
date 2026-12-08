# Native OpenVM: desktop and agents

## Start

Install QEMU and OpenSSH, build with `cargo build --workspace --release`, and run `target/release/openvm-desktop`. On macOS, `scripts/package-native-macos.sh` creates `native-dist/OpenVM.app` with the CLI beside the GUI executable.

The app icon uses the same cube geometry and blue accent as the manager logo. Its PNG and macOS ICNS assets are committed, so ordinary builds require no image tools. To regenerate them, run `python3 scripts/generate-app-icon.py` on macOS with Pillow installed; keep the geometry synchronized with `draw_logo` in the desktop source.

The desktop app connects to an existing local OpenVM service or starts its own. Closing a desktop that owns the service shuts down that service and its VMs. Closing a desktop connected to a separately started service leaves that service running for agents.

`openvm doctor` reports tool availability and the selected architecture. Apple Silicon uses the official arm64 image; x86-64 hosts use amd64. macOS uses HVF; Linux selects KVM when `/dev/kvm` exists, otherwise TCG. The accelerator actually selected is reported in session status.

Use **Light** or **Dark** in the header to change appearance. Dark is the initial default, and the choice is saved locally for the next launch. The manager has no sidebar; its top selector switches between running computers. Rounded controls and surfaces follow the selected theme.

## Open Ubuntu

1. Select **New computer**, choose RAM and a session name, then **Launch Ubuntu**.
2. Wait for the verified image download, hardware boot, and cloud-init readiness.
3. The desktop app requests graphical setup and opens the actual Ubuntu Xfce desktop. The first setup installs packages inside the VM and can take several minutes.
4. Select an existing ready session from the top computer selector and use **Show desktop** to reopen its separate native window. The **Console** tab embeds the same guest view; **System shell** opens command execution.

The desktop view supports clicks, right clicks, dragging, text input, common keys, and explicit frame refresh. Frames are captured from the guest X11 server, not recreated in Rust. The controls below the frame send text and key actions into the guest.

Agent-only CLI creation does not install a desktop. `openvm desktop <id>` requests it when needed.

## Connect Codex

**Connect agent to Codex** installs the local skill into `~/.agents/skills/openvm`. The helper stores the CLI path and data-directory path, not an API token. It reads the protected endpoint configuration when invoked.

The installed skill supports creation, shell execution, dependency installation, desktop setup, screenshots, clicks, keyboard input, and destruction. Invoke `$openvm` in Codex after installation. Installation does not grant an agent authority beyond the user's request or bypass normal permissions.

If an unmanaged skill already exists at that path, OpenVM refuses to overwrite it. A previously installed OpenVM-managed skill can be updated by pressing the button again.

## Command reference

| Command | Purpose |
| --- | --- |
| `openvm serve` | Run the authenticated loopback service |
| `openvm status` | Report verified image state and actual session metrics |
| `openvm prepare` | Download and verify the base image |
| `openvm create --wait` | Boot a session and wait for real SSH/cloud-init readiness |
| `openvm exec <id> --command '…'` | Execute inside Ubuntu; JSON includes stdout, stderr, exit code, and elapsed time |
| `openvm desktop <id>` | Install/start the guest Xfce environment |
| `openvm screenshot <id> --output /path/frame.jpg` | Save a requested JPEG frame |
| `openvm input <id> --kind click --x 10 --y 20` | Click at actual guest coordinates |
| `openvm input <id> --kind text --text 'hello'` | Type text into the focused guest application |
| `openvm input <id> --kind key --key ctrl+s` | Send an X11/xdotool key combination |
| `openvm memory <id> --mib 768` | Request a guest balloon budget within the configured capacity |
| `openvm destroy <id>` | Stop the guest and delete session files |
| `openvm connect-codex` | Install/update the same skill as the GUI button |

Mouse kinds include `move`, `down`, `up`, and `click`; buttons 1/2/3 mean left/middle/right, and 4/5 scroll. Add `--output /path/after.jpg` to capture after input. GUI coordinates are 1280 × 800. Agent flows should inspect a fresh screenshot before selecting coordinates and verify the result afterward.

## Runtime data

Default location: `~/.openvm`. Override with `OPENVM_DATA_DIR` for isolated development runs. This directory contains a protected endpoint file, base-image cache, and temporary per-session directories. Do not commit it.

`OPENVM_UEFI` overrides the AArch64 UEFI firmware path when it cannot be located in the usual QEMU directories. The normal Homebrew QEMU installation supplies the required firmware on Apple Silicon.

## Troubleshooting

- **No graphical desktop:** the session must be ready, then use **Show desktop** or `openvm desktop <id>`. Initial package installation is real work, not a simulated loading screen.
- **Missing QEMU/SSH:** run `openvm doctor` and install the missing tools. The desktop adds standard Homebrew paths when it launches its service.
- **Image verification fails:** do not bypass the digest. Check the pinned source and download integrity.
- **Service unavailable:** open the desktop app or run `openvm serve`. A skill points to the installation that created it; reconnect it after relocating the binaries.
- **A guest command fails:** read the exit code and stderr. Commands have bounded output and a 1–900 second timeout.
- **Desktop setup fails:** check the reported package error and the guest's network access. Destroying a session deletes any partially installed packages with its overlay.
