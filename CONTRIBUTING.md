# Contributing

## Local setup

Follow the [quick start](README.md#quick-start). Use Node.js 22+ and install the Playwright browser before running the integration tests:

```bash
npx playwright install chromium
npm run build
node scripts/verify-vm-assets.mjs
npm run test
```

## Changes

Keep the emulator lifecycle independent of React. Render the guest through v86's native display adapter, preserve temporary storage, and use genuine guest behavior when validating VM changes.

Do not commit generated VM binaries, ISO parts, `node_modules`, build output, or test results. Commit changes to source asset URLs and integrity digests together. Explain any upstream version or guest-image change.

Update the relevant guide when changing setup, networking, controls, deployment, or compatibility. Keep known limitations explicit.

## Pull requests

Describe the problem, the resulting behavior, and the checks you ran. For VM or input changes, include the browser/version and the guest actions exercised. For visible interface changes, include a screenshot where useful.

## Reporting bugs

Include your browser and operating system, allocated guest RAM, steps to reproduce, and any visible error or console output. For networking problems, identify the relay and whether a simple guest HTTP request works. Do not include credentials or private guest data.
