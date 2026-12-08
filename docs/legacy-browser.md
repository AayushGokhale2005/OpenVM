# Legacy browser demo

The original OpenVM implementation uses React, TypeScript, Vite, and v86 WebAssembly to run a graphical Damn Small Linux guest inside a browser. It is retained as a reference implementation. The primary product is now the [native Rust Ubuntu app](../README.md).

```bash
npm install
npm run setup:vm
npm run dev
```

This starts the old browser demo, not the new Ubuntu app. The guest is DSL 4.11 RC2 with a branded wallpaper and optional Wisp internet relay. Guest filesystem changes are discarded when its emulator session ends.

## Reference guides

- [Browser usage](usage.md)
- [Browser engine and asset customization](development.md)
- [Browser relay networking](networking.md)
- [Static deployment](deployment.md)
- [Legacy verification](../TESTING.md)
- [Legacy licenses](licenses.md)

The old guest has limited modern TLS/browser support. Those limitations do not describe the native Ubuntu guest.
