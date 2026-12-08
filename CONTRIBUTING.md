# Contributing

## Native Rust app

Use Rust 1.95 or newer. Install QEMU and OpenSSH for real VM tests.

```bash
cargo fmt --all --check
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo build --workspace --release --locked
```

See [native usage](docs/native/usage.md) and [architecture](docs/native/architecture.md). Test actual Ubuntu boot, GUI operations, shell execution, and cleanup when changing the manager, input, or memory policy. Record the host, accelerator, guest version, and measured metrics. Do not replace guest behavior with mocked UI or advertise unmeasured memory savings.

## Legacy browser app

The old browser demo uses Node.js 22+, npm, and Playwright:

```bash
npm ci
npm run setup:vm
npx playwright install chromium
npm run build
npm run test
```

## Changes and pull requests

Keep generated VM images, overlays, RAM files, SSH keys, tokens, build artifacts, and test results out of Git. Commit upstream source changes and integrity digests together. Do not disable checksum checks to accept an unexpected image.

Describe the problem, resulting behavior, and checks run. Include real screenshots for visible changes and guest-side evidence for GUI/system integration. Update documentation when changing setup, networking, controls, deployment, or compatibility.

## Reporting bugs

Include your host OS/architecture, QEMU version, actual accelerator, guest RAM, reproduction steps, and the visible error. Remove credentials and private guest data from reports. For desktop issues, distinguish boot readiness, first-use package installation, frame capture, and input delivery.
