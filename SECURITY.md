# Security Policy

## Supported versions

Thermion is under active development. Security fixes are applied to the latest minor release on the default branch (`master`).

| Version | Supported |
| --- | --- |
| `0.3.x` (latest) | Yes |
| `< 0.3.0` | No |

## Security model

Thermion is designed to minimize privilege and attack surface:

- **No kernel driver or administrator privileges:** Thermion runs as a standard user and intentionally avoids shipping ring-0 drivers or writing fan speeds.
- **Strict Content Security Policy:** The Tauri WebView enforces `default-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; connect-src ipc: http://ipc.localhost`.
- **Loopback-only optional sensor bridge:** The optional LibreHardwareMonitor bridge connects strictly to `127.0.0.1:<port>` with bounded response sizes (4 MiB) and can be disabled completely by setting the port to `0`.
- **Safe system library loading:** On Windows, AMD ADL (`atiadlxx.dll`) is loaded strictly with `LOAD_LIBRARY_SEARCH_SYSTEM32` to prevent DLL hijacking from the working directory.
- **Release integrity:** Official builds strip builder home-directory paths and publish SHA-256 checksums (`SHA256SUMS.txt`). See [CODE_SIGNING.md](CODE_SIGNING.md) for current code-signing status and verification instructions.

## Reporting a vulnerability

Please **do not** open a public GitHub issue for security vulnerabilities.

Instead, report security issues privately using one of the following channels:

1. **GitHub Private Vulnerability Reporting (preferred):** Use the **Security → Advisories → Report a vulnerability** button on https://github.com/vctrchappot/Thermion/security *(Maintainer action: ensure Private Vulnerability Reporting is enabled in repository Settings → Code security).*
2. **Direct email:** `[MAINTAINER_EMAIL_REQUIRED]` *(Maintainer action: replace with your security contact email before publishing).*

### What to include

- A concise description of the issue and affected component (e.g., Rust sensor module, Tauri IPC command, build workflow, or installer)
- Steps to reproduce or proof of concept
- Thermion version, operating system, and hardware details if relevant

### Response expectations

As a solo-maintained open-source project, reports are handled on a best-effort basis:

- **Initial acknowledgement:** Within 5 business days
- **Triage and remediation:** Coordinated with the reporter prior to public disclosure
- **Credit:** Reporters may be credited in release notes upon request

### Reporting SignPath Foundation policy violations

Once Thermion distributes binaries signed with a SignPath Foundation certificate, any suspected violation of the [SignPath Foundation Code of Conduct](https://signpath.org/terms.html) (e.g., suspected malware or compromised signed binaries) may also be reported directly to `support@signpath.io`.
