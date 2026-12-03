# Code Signing Policy

> **Current signing status:** **Pending SignPath Foundation application & approval.**  
> Official Thermion releases (including `v0.2.0`) are currently distributed **unsigned** alongside SHA-256 checksums. Thermion does **not** claim active SignPath code signing until formal acceptance is granted and the signed release workflow has been successfully verified.

---

## Code signing attribution (upon activation)

Once Thermion is accepted into the [SignPath Foundation](https://signpath.org/) free open-source code signing program and signed releases are enabled, official Windows releases will be signed under the following attribution:

> Free code signing provided by [SignPath.io](https://signpath.io/), certificate by [SignPath Foundation](https://signpath.org/)

This attribution applies **only** to releases explicitly marked as signed after SignPath integration is activated.

---

## Team roles

Thermion is developed and maintained by a solo open-source maintainer with clear accountability for all code signing roles defined by the SignPath Foundation:

- **Committers and authors:** [dg-vctr (@vctrchappot)](https://github.com/vctrchappot) (repository owner)
- **Code reviewers:** [dg-vctr (@vctrchappot)](https://github.com/vctrchappot) — all external pull requests require explicit maintainer review and approval before merge, with special attention to build scripts (`scripts/`), dependency lockfiles (`package-lock.json`, `src-tauri/Cargo.lock`), Tauri configuration (`src-tauri/tauri.conf.json`), and CI workflows (`.github/workflows/`).
- **Release approvers:** [dg-vctr (@vctrchappot)](https://github.com/vctrchappot) — every production signing request requires explicit manual approval in SignPath before any release certificate is applied.

If additional contributors are ever granted commit, review, or approval rights, this document and the corresponding `/code-signing` webpage will be updated before permissions are granted.

---

## Multi-factor authentication (MFA)

All project members with commit, review, release, or signing permissions must enable multi-factor authentication (MFA) on both:

1. Their GitHub account
2. Their SignPath account

---

## Source code provenance and trusted builds

All signed Thermion binaries must originate from verifiable automated builds of this public repository (`https://github.com/vctrchappot/Thermion`):

1. **Automated CI builds:** Release binaries are built on GitHub-hosted Windows runners (`windows-latest`) directly from an immutable Git release tag (`vX.Y.Z`) on the protected default branch.
2. **Locked dependencies & checks:** Builds install locked dependencies (`npm ci` and `cargo --locked`), run TypeScript checking (`tsc --noEmit`), Vite bundling, Rust `cargo clippy`, and `cargo test` before packaging.
3. **Own binaries only:** Only binaries compiled directly from Thermion's own source code (`thermion.exe` / `Thermion-Portable.exe` and `Thermion-Setup.exe`) are submitted for signing. Third-party/upstream binaries or DLLs are never signed with Thermion's certificate.
4. **Enforced PE file metadata:** Signed binaries carry consistent Windows PE VersionInfo metadata (`ProductName = Thermion`, `ProductVersion = <release version>`) matching SignPath artifact configuration file metadata restrictions.
5. **No silent unsigned fallback:** The signed production release workflow (`.github/workflows/release-signed.yml`) fails immediately if SignPath signing or Authenticode verification fails and never silently publishes unsigned binaries as signed. Until SignPath is approved, ordinary unsigned releases use a separate workflow (`.github/workflows/release-unsigned.yml`) that explicitly labels artifacts as unsigned.

---

## Release approval and verification procedure

1. Bump the version consistently across `package.json`, `src-tauri/Cargo.toml`, and `src-tauri/tauri.conf.json`, commit to the default branch, and tag `vX.Y.Z`.
2. For signed releases (after SignPath activation), trigger the signed release workflow for tag `vX.Y.Z`:
   - Compiles and tests Thermion on `windows-latest`.
   - Submits the application executable (`thermion.exe`) to SignPath via `signpath/github-action-submit-signing-request` and awaits **manual approval** by a designated Approver.
   - Packages the signed application binary into the Windows NSIS installer (`Thermion-Setup.exe`) and copies the signed portable binary (`Thermion-Portable.exe`).
   - Submits the final NSIS installer to SignPath and awaits **manual approval** by a designated Approver.
   - Verifies valid Authenticode signatures on both `Thermion-Portable.exe` and `Thermion-Setup.exe` (`Get-AuthenticodeSignature`).
   - Computes `SHA256SUMS.txt` **after** signing completes.
   - Publishes the verified artifacts, checksums, and release notes to GitHub Releases.

Users can verify Authenticode signatures on Windows PowerShell:

```powershell
Get-AuthenticodeSignature .\Thermion-Setup.exe | Format-List Status, SignerCertificate, TimeStamperCertificate
Get-AuthenticodeSignature .\Thermion-Portable.exe | Format-List Status, SignerCertificate, TimeStamperCertificate
```

---

## Privacy policy

> This program will not transfer any information to other networked systems unless specifically requested by the user or the person installing or operating it.

Full desktop application and website privacy disclosures are published in [PRIVACY.md](PRIVACY.md) and on the website at `/privacy`.

---

## Security and vulnerability reporting

To report a security vulnerability or suspected integrity issue in Thermion, follow the private disclosure instructions in [SECURITY.md](SECURITY.md).

If you suspect that any binary signed with a SignPath Foundation certificate violates the [SignPath Foundation Code of Conduct](https://signpath.org/terms.html) (such as malware, spyware, or unauthorized modification), please report it directly to `support@signpath.io` with supporting details. The Thermion maintainer commits to investigating and assisting with root-cause analysis promptly.
