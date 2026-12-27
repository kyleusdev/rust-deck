# Security Policy

## Supported Versions

Security fixes are applied to the latest version on the `main` branch.

| Version | Supported |
| :--- | :--- |
| `3.0.x` | Yes |

## Security & Local Network Guarantees

- DeckDaemon is **100% self-hosted** on your Windows PC and local network with **zero telemetry** and no cloud relay.
- Sensitive host-only endpoints (such as native OS file/folder pickers and Studio administration) are bounded to loopback (`127.0.0.1` / `::1`).
- Remote LAN tablet/mobile connections support an optional **4–6 digit PIN** with session token validation (`x-deck-token`).
- Configuration, layouts, custom icons, and optional Discord OAuth tokens stay strictly inside `%APPDATA%\DeckDaemon\`, and `/api/setup/info` redacts secrets.

## Reporting a Vulnerability

If you discover a security vulnerability (such as PIN bypass, arbitrary remote command execution from LAN clients, path traversal in icon/backup handlers, or secret leakage):

1. **Do not** open a public GitHub issue with exploit details.
2. Report it privately using [**GitHub Private Vulnerability Reporting**](https://github.com/kyleusdev/rust-deck/security/advisories/new) on this repository.
3. Include steps to reproduce, affected version, and any relevant details.

We will acknowledge receipt promptly and coordinate a fix before public disclosure.
