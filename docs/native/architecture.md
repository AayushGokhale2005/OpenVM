# Native architecture and memory model

## Components

```text
Rust egui desktop ─┐
                  ├─ authenticated loopback JSON API ─ Rust manager ─ QEMU ─ Ubuntu
Codex skill / CLI ┘                                         │
                                                          QMP + SSH
```

- `native/openvm-core`: verified Ubuntu acquisition, ISO9660 NoCloud seed generation, VM lifecycle, SSH execution, QMP memory operations, GUI operations, and the local API.
- `native/openvm`: JSON CLI used by agents and humans.
- `native/openvm-desktop`: Rust/egui control window and real guest screenshot viewer. It uses a native renderer rather than a WebView.
- `native/skills/openvm`: bundled Codex instructions and helper. The app installs this folder locally on request.

The local API binds to a random loopback port and requires a fresh per-service bearer token. Its discovery file is mode 0600 inside a mode-0700 data directory. Browser-origin requests are rejected; there is no permissive CORS policy. This is a local service, not a remotely exposed multi-user API.

## Ubuntu lifecycle

The base image is an official Ubuntu 24.04 LTS cloud image pinned to Canonical build `20261017`. SHA-256 values for arm64 and amd64 are in `image.rs`; cached images are verified before use. Each session receives a new qcow2 overlay, a private SSH key, a NoCloud seed, and an independent RAM backing file.

QEMU networking uses user-mode NAT with an ephemeral loopback-only SSH forward. No host directory is mounted into the guest. Ubuntu's standard repositories supply packages. Session SSH host keys are learned into that session's private known-hosts file, not the user's global SSH configuration.

Real SSH access and cloud-init completion determine readiness. The guest receives passwordless sudo only inside the VM. Commands are shell-quoted for the guest, time bounded, and captured with a 1 MiB cap per output stream. The host never interprets the guest command as a host shell command.

Sessions expire automatically, defaulting to one hour. Destruction stops the owned process, waits for exit, then removes its temporary files. Startup holds an exclusive service lock and checks stale QMP identities before cleaning old session directories; it refuses cleanup if an old matching VM is still alive.

This is not a hardened multi-tenant service. QEMU and the host kernel remain part of the isolation boundary, and guest internet access is enabled. Do not expose the local API or share its token.

## Demand-paged RAM

QEMU receives a file-backed memory object with `share=on`, `prealloc=off`, and `discard-data=on`. The backing file is temporary and sparse. The host can fault pages in as they are accessed and reclaim file-backed pages under pressure. Workloads and firmware can still touch a large fraction of guest capacity, and paging incurs disk I/O.

A virtio balloon device reports actual guest memory and available-memory statistics. After at least 60 seconds without active requests, maintenance computes a smaller target that respects the configured idle floor and leaves a 128 MiB reserve based on reported available memory. It requests reclamation only when at least 64 MiB can be reduced. When an agent makes an active request, the manager requests the full configured budget again.

This is a guest-aware heuristic, not perfect workload prediction. Background tasks can continue after a request returns; monitor real workload requirements and increase memory when needed. A manual memory request can affect guest behavior and should be used with care.

## Metrics are not interchangeable

| Metric | Meaning |
| --- | --- |
| Guest capacity | QEMU's configured maximum RAM for this session |
| Balloon target | Requested usable guest memory; application is asynchronous |
| Guest actual | QMP-reported usable memory after ballooning |
| QEMU resident RAM | Host process RSS sampled with `ps`; includes overhead and host residency decisions |
| RAM-file blocks | Allocated backing-file disk blocks, not physical RAM usage |

Do not subtract these fields to advertise an exact RAM-saving percentage. Resident usage depends on workload, host pressure, firmware, and the hypervisor. No remote RAM server, post-copy migration system, or custom network memory pager is implemented.

## On-demand GUI and system access

A headless session runs no desktop packages until requested. Graphical setup installs Xvfb, Xfce, a terminal, file manager, editor, screenshot tooling, and xdotool inside the guest. X11 listens on the guest's local Unix socket, not a public TCP port.

The screenshot endpoint captures a unique temporary JPEG from the actual X11 framebuffer, returns it only on request, and deletes the capture afterward. Input is delivered to that same guest X server. Inputs can optionally request an updated frame; there is no idle video encoder or continuous desktop stream.

The Rust app scales the frame without changing its aspect ratio and translates clicks back to guest coordinates. GUI and shell operations share the same filesystem and processes, so an agent can switch interfaces without changing computers.

## Workspace telemetry and pause

Authenticated API middleware records completed lifecycle, shell, desktop, input, image, memory and skill requests. The service retains 128 metadata-only entries in memory. GET `/v1/activity` uses the same bearer and browser-origin checks; command bodies, outputs, tokens, and image bytes are excluded. The GUI polls this metadata alongside status. It retains measured RSS samples for a 60-second graph while open; desktop images remain request-driven.

POST `/v1/sessions/{id}/pause` and `/resume` issue actual QMP `stop` and `cont`. The session lock serializes the state transition against new guest operations. Pausing requires a ready/paused VM with no active operations. Shell and desktop requests require the ready state. Session expiry continues while paused.
