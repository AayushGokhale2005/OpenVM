# OpenVM

**A real Linux desktop, running in your browser.**

OpenVM uses [v86](https://github.com/copy/v86) to emulate a 32-bit x86 computer with WebAssembly. The desktop, applications, terminal, and filesystem belong to the Linux guest. React provides the surrounding controls.

No accounts or remote compute. Guest changes are discarded when the session ends. Internet traffic uses a configurable network relay; computation stays on your device.

![OpenVM running Damn Small Linux with its branded desktop wallpaper](artifacts/openvm-desktop.png)

## Quick start

Requires **Node.js 22+**, npm, and a desktop browser.

```bash
git clone https://github.com/AayushGokhale2005/OpenVM.git
cd OpenVM
npm install
npm run setup:vm
npm run dev
```

Open the local URL printed by Vite. Setup downloads and verifies approximately 53 MB of emulator, firmware, and Linux assets. These generated files are excluded from Git.

Choose your memory allocation, name the session, and select **Launch Linux**. Cold boot usually takes **30–90 seconds**, depending on your device. The BIOS and Linux boot output are real; no saved VM snapshot is used.

## What you can do

- Run Damn Small Linux 4.11 RC2 with its original X11 desktop and applications.
- Use a terminal, file manager, text editors, and the guest filesystem.
- Allocate 128, 256, or 512 MB of guest RAM, with 16 MB of video memory.
- Pause, resume, restart, enter fullscreen, or switch between native and fitted display modes.
- Access the internet through a public or self-hosted v86-compatible relay.
- Start a fresh session without retaining changes from the previous guest.

## Controls

| Action | Control |
| --- | --- |
| Send keyboard input | Click the guest display |
| Capture relative mouse movement | **Capture mouse** in the toolbar |
| Release mouse capture | **Escape** |
| Release keyboard and mouse focus | **Ctrl + Alt + Escape** |
| Continue a paused guest | **Resume** |
| Discard changes and boot again | **Restart** |
| Discard the session and return home | **Shutdown** |

Browser and operating system shortcuts may remain reserved. A hardware keyboard and mouse are recommended.

## Development commands

```bash
npm run setup:vm                       # Download, customize, and verify VM assets
npm run dev                            # Start the local development server
npm run build                          # Check TypeScript and build dist/
npx playwright install chromium        # Install the test browser once
npm run test                           # Run homepage and real-VM integration tests
node scripts/verify-vm-assets.mjs       # Verify generated assets against their manifest
```

Tests cold-boot real VMs and can take several minutes. They do not mock Linux or the emulator.

## Documentation

| Guide | Contents |
| --- | --- |
| [Using OpenVM](docs/usage.md) | Desktop applications, controls, temporary storage, and troubleshooting |
| [Networking](docs/networking.md) | Relay configuration, internet access, and browser limitations |
| [Architecture and VM assets](docs/development.md) | Engine ownership, asset integrity, image customization, and future distributions |
| [Deployment](docs/deployment.md) | Static hosting and Cloudflare Pages configuration |
| [Verification](TESTING.md) | Test coverage, results, and remaining compatibility checks |
| [Licenses and attribution](docs/licenses.md) | Application, emulator, firmware, Linux image, and wallpaper sources |
| [Contributing](CONTRIBUTING.md) | Local workflow and pull request guidance |

## Current limitations

OpenVM runs a legacy Linux distribution. Its browsers cannot render every modern HTTPS or JavaScript-heavy website, even when networking works. Emulation is slower than native execution, and total browser memory exceeds the configured guest RAM.

Chromium is tested. Firefox, Edge, Safari, and headed pointer capture still need compatibility verification. The bundled Beaver editor stalled during scripted editing; file editing is verified with `vi`. See [verification notes](TESTING.md) for details.

## License

OpenVM application code is [MIT licensed](LICENSE). Third-party software, firmware, fonts, and the guest image retain their own licenses. See [licenses and attribution](docs/licenses.md).
