# Networking

Linux executes locally. Internet traffic is forwarded through a v86-compatible relay because browsers cannot open arbitrary guest TCP connections directly.

The default configuration uses v86's NE2000 adapter and the upstream Wisp preset:

```text
wisps://wisp.mercurywork.shop/v86/
```

This relay is operated by a third party. Guest internet traffic passes through its operator, and availability and bandwidth are outside OpenVM's control. No relay service is deployed as part of this application.

## Change the relay

Before launch, expand **Internet connection** in the VM configuration and enter a compatible relay URL. Supported schemes are `wisps://`, `wisp://`, `wss://`, and `ws://`. Use a secure transport when serving OpenVM over HTTPS.

To set a deployment default, configure this Vite build-time environment variable:

```dotenv
VITE_NETWORK_RELAY_URL=wisps://wisp.mercurywork.shop/v86/
```

Vite exposes this value to the browser. It is a public endpoint, not a secret. Rebuild the application after changing the deployment default.

See [v86's networking documentation](https://github.com/copy/v86/blob/3d290f2fcdde31e41a70374fc87fc6ba19bc6849/docs/networking.md) for compatible backends and self-hosted relay options.

## Verify connectivity

Inside a guest terminal:

```sh
wget -O /tmp/example.html http://example.com/
cat /tmp/example.html
```

The integration test fetches this page inside Linux and checks the returned `Example Domain` text through the emulated serial port.

## Limitations

- The Wisp backend used here forwards TCP and supplies emulated DHCP/DNS services. Arbitrary UDP and inbound guest servers are unsupported.
- DSL's old browsers have limited TLS and JavaScript support. A failed modern website is not necessarily a failed internet connection.
- The toolbar describes the configured relay mode; it is not an end-to-end connectivity monitor.
- Changing the relay applies to the next launch. Restart and shutdown still discard guest filesystem changes.
