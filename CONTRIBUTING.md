# Contributing to Thermion

Contributions, bug reports, and hardware compatibility feedback are welcome.

## Development setup

### Prerequisites

- [Node.js](https://nodejs.org/) 22 or newer
- [Rust](https://rustup.rs/) stable toolchain
- [Tauri v2 prerequisites](https://tauri.app/start/prerequisites/) for your OS (on Windows: Visual Studio Build Tools with C++ workload and Microsoft Edge WebView2 Runtime)

### Local workflow

```sh
npm ci
npm run tauri dev
```

### Verification checks

Run all frontend and Rust checks before opening a pull request:

```sh
npm run build
cd src-tauri
cargo check --locked
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

On a machine with real sensors, you can inspect raw readings with:

```sh
cd src-tauri
cargo test live_snapshot -- --ignored --nocapture
```

## Contribution guidelines

- **Keep it lightweight and local-only:** Do not introduce external telemetry, analytics, remote font/CDN loads, or unnecessary dependencies.
- **No kernel drivers or unsafe hardware writes:** Thermion intentionally remains user-mode only and read-only for fan curves.
- **Respect the design system:** Review [docs/design-system.md](docs/design-system.md) before changing UI tokens or layouts.
- **Keep lockfiles clean:** Avoid unrequested dependency upgrades in `package-lock.json` or `src-tauri/Cargo.lock`.
- **License compatibility:** All contributions are licensed under the project's [MIT License](LICENSE). Do not submit proprietary or non-OSI-approved code.

## Pull request & review process

1. Fork the repository and create a focused branch from `master`.
2. Ensure all automated CI checks pass.
3. Open a pull request explaining the change, motivation, and how it was tested (including OS and hardware if sensor code changed).
4. Every pull request is reviewed by the maintainer before merge. Changes to build scripts (`scripts/`), CI workflows (`.github/workflows/`), Tauri capabilities/config (`src-tauri/tauri.conf.json`), and dependency lockfiles receive strict security review in accordance with [CODE_SIGNING.md](CODE_SIGNING.md).

## Reporting security issues

Please follow [SECURITY.md](SECURITY.md) rather than opening public issues for security vulnerabilities.
