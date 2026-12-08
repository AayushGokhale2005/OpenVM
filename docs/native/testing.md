# Native verification

## Automated checks

```bash
cargo fmt --all --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo build --workspace --release
python3 /path/to/skill-creator/scripts/quick_validate.py native/skills/openvm
```

Unit checks cover bounded configuration, ISO9660 seed structure, literal guest shell quoting, and preservation of unmanaged skills. They do not substitute for booting Ubuntu.

## Real guest acceptance

The development host is macOS Apple Silicon with QEMU 11.0.3 and HVF. Acceptance uses the official arm64 Ubuntu image and actual SSH, QMP, X11, screenshot, and input operations.

Verified during development:

- Ubuntu 24.04.5 LTS booted and completed cloud-init.
- Shell execution returned `/etc/os-release`, Python output `42`, and guest memory information.
- Guest Python completed an outbound HTTPS request to `https://example.com` with status 200; package installation also used the guest's internet connection.
- The guest installed real Xfce/X11 packages and started its desktop.
- An agent captured the desktop, clicked the terminal launcher, and sent text and a Return key.
- A GUI-typed command wrote `GUI_AGENT_OK` to a guest file; a separate system API call read that exact value back.
- The native Rust app opened the real Ubuntu desktop frame in its view.
- The skill frontmatter validator passed.

The packaged release was also exercised through its native interface: **Show desktop** opened a separate Ubuntu window, and text/Enter controls executed a command whose output appeared in the real guest terminal. Do not treat a successful input response as proof of a visible GUI outcome; inspect the next frame or verify a guest-side effect.

The subsequent appearance update was reviewed in both light and dark modes. Theme changes save to the local appearance file, dark remains the first-launch default, and the sidebar has been replaced by a top computer selector. The macOS bundle includes the matching cube icon, and its ad-hoc signature was verified.

## Current limits

Linux runtime behavior and packaging still need independent testing. Windows is not supported. This app uses on-demand frames, so it does not offer continuous high-frame-rate desktop playback. Package repository availability affects first-use desktop setup. Memory measurements are workload- and host-dependent; there is no validated universal RAM-saving percentage.

## Legacy browser tests

The previous v86/DSL browser tests remain available through `npm run test`; their historical results are in [the legacy verification record](../../TESTING.md). They do not verify the Rust Ubuntu implementation.

## Acceptance result — December 8, 2026

`native/tests/acceptance.py` passed against the optimized local service. It checked authentication, Ubuntu/Python execution, preservation of guest failure codes, fresh JPEG frames, GUI-typed file creation verified through shell access, temporary overlay/RAM/key cleanup, QEMU process termination, and a clean subsequent VM. The graphical session was left running for interactive review.

Run against a ready graphical session with:

```bash
python3 native/tests/acceptance.py --session <session-id>
```

Artifacts are in `artifacts/native/acceptance.json` and its before/after JPEGs. Unit tests also passed (four checks), and the bundled skill passed its frontmatter validator.

An idle sample from the real graphical guest recorded 1024 MiB configured capacity, 512 MiB balloon target/actual usable RAM, and 138 MiB QEMU RSS. The backing file had approximately 1023 MiB of allocated disk blocks. These values describe one idle, host-dependent sample—not a guaranteed workload footprint or a universal saving percentage. See `artifacts/native/idle-memory.json`.

## Compact workspace acceptance

The redesigned dashboard was reviewed in the packaged native app. Source review identified and fixed VM-target selection during asynchronous desktop setup, scrolling in the new-computer form, and terminal boot errors previously shown as loading. `native/tests/workspace.py` passed 11 real-Ubuntu checks for authenticated activity, actual QMP pause/resume, shell behavior after resume, rejection of pause during an active operation, activity privacy, failure outcomes, and the 128-record cap. Its report is `artifacts/native/workspace-acceptance.json`. This script creates and discards its own VM; use an isolated `OPENVM_DATA_DIR` when testing against a service whose activity history should remain untouched.
