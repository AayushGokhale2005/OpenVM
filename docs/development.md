# Architecture and VM assets

## Project structure

```text
src/
├── engine/       # React-independent VM contract, v86 implementation, instance owner
├── components/   # Native display container, toolbar, configuration, boot UI, navigation
├── config/       # Supported operating system registry
├── hooks/        # React subscription and lifecycle binding
└── pages/        # Homepage and full-viewport workspace
scripts/          # Verified asset setup and DSL wallpaper customization
assets/           # Original generated wallpaper, guest JPEG, and generation prompt
public/vm/        # Generated emulator, firmware, ISO parts, and manifest (Git-ignored)
public/licenses/  # Third-party notices
```

## Engine ownership

`VMEngine` defines the lifecycle independently of React. `V86Engine` owns asset fetching, integrity checks, initialization, execution, native input, scaling, and teardown. `VMManager` owns one engine per workspace; `useVM` subscribes to its event-driven snapshot.

`VMDisplay` supplies the text element and canvas required by v86's native screen adapter. React does not draw the guest desktop or copy its framebuffer. No React state updates occur for individual frames.

Initialization is guarded against duplicate instances. Teardown aborts pending downloads, waits for initialization to settle, destroys the emulator, and revokes temporary object URLs. Restart clears the old framebuffer and creates a clean emulator session.

## Pinned upstream assets

| Asset | Source |
| --- | --- |
| v86 JavaScript and WebAssembly | npm `v86@0.5.494` |
| BIOS files | v86 commit `3d290f2fcdde31e41a70374fc87fc6ba19bc6849` |
| Linux guest | DSL 4.11 RC2, 52,824,064-byte ISO used by the official v86 demo |

`scripts/vm-assets.lock.json` records SHA-256 values for the original assets. Setup fails if upstream content no longer matches. The explicit maintainer command below updates those trusted values; review both the source and changed digests before committing:

```bash
npm run setup:vm -- --update-lock
```

Normal development uses `npm run setup:vm` without that flag.

Setup splits the derived ISO into parts of at most 16 MiB and generates a manifest containing byte sizes and SHA-256 values. URLs include their digest to avoid stale cache entries. The browser verifies each asset before execution.

## Guest customization

`scripts/customize-dsl.mjs` reads the pinned ISO9660 and cloop layouts. It:

1. Decompresses the root filesystem.
2. Replaces the existing desktop wallpaper with `assets/openvm-wallpaper.jpg`.
3. Changes the root background color and suppresses the automatic help-browser window.
4. Recompresses only changed cloop blocks, retaining untouched blocks byte for byte.
5. Updates file lengths within their existing ISO allocations.

Setup also reduces the ISOLINUX timeout from 30 seconds to 1 second. DHCP remains enabled. Guest applications and the original window manager remain in place.

The customization intentionally checks the known image layout and available allocation sizes. A different ISO or a much larger wallpaper may require changes to the customization script rather than an unchecked replacement.

## Additional distributions

`src/config/operatingSystems.ts` is the supported OS registry. A future compatible Linux ISO can supply its own verified manifest without changing the workspace. Images requiring different boot media or hardware settings will also need an engine/configuration extension.

A future OpenVM Linux distribution based on Buildroot or Alpine is not implemented. The current guest remains Damn Small Linux.

## Validation

```bash
npm run build
node scripts/verify-vm-assets.mjs
npx playwright install chromium
npm run test
```

See [verification](../TESTING.md) for real-guest coverage and known limitations.
