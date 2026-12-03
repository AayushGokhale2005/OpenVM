# Verification

Host: macOS ARM64. Browser: Playwright Chromium 145.0.7632.6. No mocked emulator, OS response, desktop UI, or boot log is used.

The integration test observes the actual guest canvas, sends native keyboard/mouse input, and listens to the emulated serial port. Guest shell commands write their real results to `/dev/ttyS0` so assertions verify Linux execution and filesystem contents independently of React labels.

Coverage:

- Real DSL cold boot, original guest icons, taskbar and window manager.
- Generated OpenVM JPEG shown by the guest X11 wallpaper program, embedded in the compressed root filesystem.
- A guest terminal opened using mouse input; Linux commands executed using keyboard input.
- File created, opened and edited using the guest `vi` editor; saved contents checked over serial.
- emelFM file manager opened in the real guest, with a screenshot retained by the tests.
- Internet verified by guest `wget` fetching `http://example.com/`, then checking the returned Example Domain text over serial through the configured upstream Wisp relay.
- Pause/resume checked using actual execution state and the CPU instruction counter.
- Fullscreen and native/fit display modes, including viewport resizing.
- Clean restart, shutdown and a separate fresh launch; absence of the previous text file checked inside Linux.
- Homepage configuration, light/dark theme, documentation, mobile overflow and no VM asset requests before launch.

Additional manual browser probes verified the real application menu, window resizing and dragging in the guest. Screenshots were inspected at 1440px desktop width and 390px mobile width. Cold boot in these runs took around 30–90 seconds; it is not an instant-boot saved snapshot.

Limits:

- The guest's legacy Beaver GTK editor stalled during a scripted selection/edit attempt. File editing was verified using `vi`. Beaver is retained as part of the upstream image; restart the temporary VM if an old guest application stops responding.
- Pointer lock was rejected by the headless test document. The Capture mouse action uses v86's native API and reports browser failures. Ordinary mouse movement/buttons and guest window manipulation were exercised. Headed browser pointer lock and other browser families remain manual checks.
- Firefox, Edge and Safari have not been exercised in this environment. Compatibility is intended, not a claim of completed cross-browser QA.
- Wisp relay availability and bandwidth are outside this project. A custom relay can be set before launch. The old guest's TLS/JavaScript limitations mean that internet connectivity does not imply that every modern website works.

Run `npm run test` after `npm run setup:vm`. The integration test cold-boots three independent VM instances and can take several minutes. On failure Playwright saves a framebuffer screenshot. `node scripts/verify-vm-assets.mjs` validates every generated static asset against its manifest. `npm run build` performs TypeScript checks and the production bundle.

Final run (December 3, 2026): `npm run test` — 2 tests passed in 2.5 minutes. `npm run build` and generated asset integrity verification also passed.
