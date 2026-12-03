# Deployment

OpenVM produces a static Vite build. The emulator and guest execute in the browser; no application server, database, Worker, or authentication service is required.

## Build locally

```bash
npm ci
npm run setup:vm
npm run build
```

Serve the resulting `dist/` directory with a static HTTP server. Opening `index.html` directly with a `file://` URL is unsupported.

Setup needs internet access to retrieve the pinned firmware and Linux image. Generated assets are intentionally excluded from Git and must be created before each clean build.

## Cloudflare Pages

Connect the GitHub repository and configure:

| Setting | Value |
| --- | --- |
| Build command | `npm ci && npm run setup:vm && npm run build` |
| Output directory | `dist` |
| Node.js version | 22 or newer |
| Optional build variable | `VITE_NETWORK_RELAY_URL` |

No bindings or secrets are needed. The guest ISO is split into files of at most 16 MiB. Vite copies these files, the manifest, license notices, and `public/_headers` into the build output.

The headers configure asset caching and basic response headers. Asset URLs include their SHA-256 digest, so a newly generated image does not reuse an older cached part.

## Internet access

Static hosting does not provide a network relay. The default public relay or a separately operated compatible relay is still required for guest internet access. See [networking](networking.md).

## Publishing checklist

- Run setup, the production build, asset verification, and the real-VM tests.
- Check that the host serves the generated `/vm/manifest.json` and every referenced asset.
- Keep third-party notices and guest licensing information with the deployment.
- Confirm the selected relay is reachable from the deployment's browser environment.
