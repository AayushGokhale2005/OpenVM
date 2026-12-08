# OpenVM

**Disposable Ubuntu computers for AI agents. A lightweight native Rust interface.**

OpenVM starts real Ubuntu 24.04 LTS virtual machines using QEMU and hardware acceleration where available. Agents can use **both the graphical desktop and the shell in the same session**: inspect a screenshot, move the mouse, type into an application, execute code, or install packages.

The application uses Rust and egui, with no Electron or browser runtime. Desktop frames and command results are transferred only when requested; there is no continuous video stream.

![An agent operating an actual Ubuntu Xfce terminal](artifacts/native/gui-system-proof.jpg)

## Run the native app

Requirements: **Rust 1.95+**, QEMU, and OpenSSH. macOS Apple Silicon is the exercised platform; Linux has a native backend but still needs runtime verification.

```bash
# macOS
brew install qemu
cargo build --workspace --release
./target/release/openvm-desktop
```

For a double-clickable macOS app:

```bash
./scripts/package-native-macos.sh
open native-dist/OpenVM.app
```

Select **New computer**, choose a name and RAM capacity, then **Create computer**. The first launch downloads the official, SHA-256-verified Ubuntu cloud image (approximately 588 MiB). The desktop app starts the local service automatically. It boots Ubuntu, then installs and opens a real Xfce desktop when ready. Initial graphical setup takes several minutes because packages are installed inside the disposable guest.

The compact workspace has Overview, Computers, AI agents, Activity, and Settings views. An active computer exposes Desktop, Terminal, Activity, Resources, and Configuration tabs. The desktop occupies the main workspace; **Open window** opens a separate native viewer. Appearance is a single setting in Settings.

Agent-created sessions remain headless until `desktop` is requested. This keeps terminal-only jobs smaller.

## Connect Codex

Open **AI agents** and click **Connect** (or **Update skill** when already installed). It installs the bundled `openvm` skill into `~/.agents/skills/openvm`, together with a helper pointing to this installation. It does not embed a token in the skill or alter unrelated Codex settings.

Use `$openvm` in Codex. The skill is available on the next turn; restart Codex if it does not appear. An unrelated existing skill with the same folder name is preserved rather than overwritten.

## Agent interfaces

```bash
# Headless service, if the desktop app is not running
./target/release/openvm serve

# Create a disposable computer
./target/release/openvm create --name experiment --memory 1024 --wait

# Use the system
./target/release/openvm exec <session-id> --command 'cat /etc/os-release; python3 --version'
./target/release/openvm exec <session-id> --timeout 300 \
  --command 'sudo apt-get update && sudo apt-get install -y python3-venv'

# Use the real GUI on the same computer
./target/release/openvm desktop <session-id>
./target/release/openvm screenshot <session-id> --output /tmp/ubuntu.jpg
./target/release/openvm input <session-id> --kind click --x 567 --y 777
./target/release/openvm input <session-id> --kind text --text 'echo hello'
./target/release/openvm input <session-id> --kind key --key Return

# Discard the computer
./target/release/openvm destroy <session-id>
```

Screenshots are actual guest frames at 1280 × 800. GUI and shell operations share files, applications, and processes. The API returns structured results and real exit codes.

## How memory efficiency works

- **Demand-paged RAM:** a sparse, file-backed QEMU memory region with preallocation disabled. The host manages page residency instead of eagerly allocating a separate application buffer for every guest byte.
- **Guest-aware ballooning:** after an idle period, OpenVM requests a smaller guest budget only when the guest reports enough available memory. Active requests restore the configured budget.
- **Copy-on-write storage:** each VM writes into its own temporary qcow2 overlay; the verified Ubuntu base is shared read-only.
- **On-demand interaction:** commands, screenshots, and input are discrete authenticated requests. A desktop is not installed or rendered for a headless agent unless requested.

This is **local virtualization with demand paging and memory reclamation**, not remote RAM streaming. Active working memory still needs physical RAM; paging trades RAM pressure for storage I/O and latency. Configured capacity, balloon target, actual guest memory, QEMU RSS, and RAM-file disk allocation are displayed separately.

## Documentation

| Guide | Contents |
| --- | --- |
| [Native app and agents](docs/native/usage.md) | GUI, CLI, Codex skill, and troubleshooting |
| [Architecture and memory](docs/native/architecture.md) | Lifecycle, RAM policy, API boundaries, and resource costs |
| [Verification](docs/native/testing.md) | Real Ubuntu and GUI/system acceptance checks |
| [Legacy browser demo](docs/legacy-browser.md) | Previous v86/DSL browser implementation |
| [Contributing](CONTRIBUTING.md) | Development workflow |

## Scope and limitations

The current native app targets macOS and Linux, not Windows. QEMU is an external dependency, and the application is not notarized. Linux runtime testing, packaging installers, and remote hosts remain future work.

Desktop interaction is deliberately request-driven: it is a screenshot-and-input interface, not a high-frame-rate remote-desktop stream. First-use desktop installation requires working Ubuntu package repositories. VM data, SSH keys, and RAM backing files are discarded on destruction/expiry; the verified base-image cache remains. Session lifetime defaults to one hour. There is no automatic file-export bridge.

The old React/v86 browser application remains in the repository as a legacy implementation; `npm run dev` starts that demo, **not** the new Rust Ubuntu app.

## License

OpenVM code is [MIT licensed](LICENSE). QEMU, Ubuntu packages, Rust crates, fonts, and legacy browser assets retain their own licenses. Bundled Inter and JetBrains Mono license files are in `assets/fonts/`; SF Pro is loaded from macOS and is not redistributed. Ubuntu images come from [Canonical's official cloud image release](https://cloud-images.ubuntu.com/releases/noble/release-20261017/); QEMU is supplied separately. See the [legacy notices](docs/licenses.md) for previously bundled components.
