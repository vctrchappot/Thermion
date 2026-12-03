# SignPath Foundation Application Guide — Thermion

This document provides verified eligibility evidence and copy-paste-ready answers for applying to the [SignPath Foundation](https://signpath.org/) free open-source code signing program.

> **Important:** Do **not** submit this application until you have completed the pre-submission manual steps in Section 1 (deploying `website/` to Vercel, replacing `[MAINTAINER_EMAIL_REQUIRED]` with your contact email, enabling MFA, and protecting the `master` branch).

---

## Live Application Form Inspection Note

- **`https://signpath.org/terms.html`** was fetched and verified directly on **2026-12-03** (HTTP 200). All eligibility requirements, Code of Conduct clauses, website/policy requirements, and artifact metadata restrictions below are **verified directly** against the official terms and `https://docs.signpath.io/`.
- **`https://signpath.org/apply.html`** was fetched on **2026-12-03** (HTTP 200). The page embeds a dynamic HubSpot form (`region: eu1`, `portalId: 145110231`, `formId: bf62807d-bb72-4e45-9bde-1f3a53ba2472`, protected by reCAPTCHA Enterprise) whose live field schema could not be extracted via unauthenticated non-browser HTTP requests (`form: null`).
- Consequently, the table in Section 2 clearly distinguishes **Verified Requirements** (directly required by `signpath.org/terms.html`) from **Anticipated Form Fields** (standard fields requested by the SignPath Foundation application form).

---

## 1. Pre-Submission Checklist (Complete Before Applying)

| Item | Status | Action Required |
| --- | --- | --- |
| Public GitHub repository with OSI license (MIT) | Done | `https://github.com/vctrchappot/Thermion` |
| Already publicly released in target format (`v0.2.0`) | Done | `Thermion-Setup.exe` (NSIS) & `Thermion-Portable.exe` |
| Zero proprietary code / zero dual-licensing | Done | Verified across `Cargo.toml` and `package-lock.json` |
| PE metadata (`ProductName = Thermion`, consistent `ProductVersion`) | Done | Verified on `v0.2.0` + added `publisher` & `copyright` in `tauri.conf.json` |
| Static website (`website/`) with `/`, `/download`, `/privacy`, `/code-signing` | Ready to deploy | Deploy `website/` on Vercel free tier (Root Directory: `website`) |
| Contact email in `PRIVACY.md`, `SECURITY.md`, `website/privacy/index.html` | **Manual** | Replace `[MAINTAINER_EMAIL_REQUIRED]` with your real contact email |
| GitHub repository Homepage URL | **Manual** | Set repository About → Website to your deployed Vercel URL |
| GitHub Account MFA | **Manual** | Verify 2FA/MFA is enabled on `@vctrchappot` |
| Branch protection on `master` | **Manual** | Enable branch protection & require CI checks (`ci.yml`) |
| GitHub Private Vulnerability Reporting | **Manual** | Enable in Repo → Settings → Code security |
| Push commits & run CI (`ci.yml`) + automated release build | **Manual** | Push changes so SignPath reviewers see passing GitHub Actions runs |

---

## 2. Copy-Paste-Ready Application Answers

Replace `<WEBSITE_URL>` with your deployed Vercel URL (for example, `https://thermion.vercel.app`) and `<YOUR_EMAIL>` with your maintainer email address.

### Project & Maintainer Identity

| Field | Classification | Recommended Answer | Supporting URL / Evidence | Manual Input? |
| --- | --- | --- | --- | --- |
| **Project name** | Verified requirement | `Thermion` | `src-tauri/tauri.conf.json` (`productName: "Thermion"`) | No |
| **Project handle / slug** | Anticipated field | `thermion` | `package.json` (`name: "thermion"`), `src-tauri/Cargo.toml` | No |
| **Maintainer name** | Anticipated field | `dg-vctr` *(or your full legal name if requested by the form)* | GitHub profile `https://github.com/vctrchappot`, `LICENSE` | **Yes** — confirm legal name if form requires it |
| **Maintainer GitHub handle** | Verified requirement | `vctrchappot` | `https://github.com/vctrchappot` | No |
| **Contact email** | Anticipated field | `<YOUR_EMAIL>` | Must match an email you monitor for SignPath review | **Yes** — insert your email |
| **Project description** | Verified requirement | `Thermion is a lightweight, dark, open-source desktop hardware monitor built with Tauri 2, Rust, and React. It monitors CPU, GPU, memory, storage, and network locally using standard user-mode OS and vendor driver APIs, with an always-on-top glance bar, sustained threshold alerts, read-only fan curve previews, and local CSV/JSON session export. It ships no kernel driver and performs no remote telemetry.` | `README.md`, `<WEBSITE_URL>` | No |

### Public URLs

| Field | Classification | Recommended Answer | Supporting URL / Evidence | Manual Input? |
| --- | --- | --- | --- | --- |
| **Official website / homepage URL** | Verified requirement | `<WEBSITE_URL>` | Deployed from `website/` on Vercel | **Yes** — insert final Vercel/custom URL |
| **Source code repository URL** | Verified requirement | `https://github.com/vctrchappot/Thermion` | Public GitHub repository | No |
| **Download page URL** | Verified requirement | `<WEBSITE_URL>/download` *(and GitHub Releases: `https://github.com/vctrchappot/Thermion/releases`)* | `website/download/index.html` | **Yes** — insert final domain |
| **Privacy policy URL** | Verified requirement | `<WEBSITE_URL>/privacy` *(repository mirror: `https://github.com/vctrchappot/Thermion/blob/master/PRIVACY.md`)* | `website/privacy/index.html`, `PRIVACY.md` | **Yes** — insert final domain |
| **Code signing policy URL** | Verified requirement | `<WEBSITE_URL>/code-signing` *(repository mirror: `https://github.com/vctrchappot/Thermion/blob/master/CODE_SIGNING.md`)* | `website/code-signing/index.html`, `CODE_SIGNING.md` | **Yes** — insert final domain |
| **Security policy URL** | Anticipated field | `https://github.com/vctrchappot/Thermion/blob/master/SECURITY.md` | `SECURITY.md` | No |

### Licensing, Build System & Artifacts

| Field | Classification | Recommended Answer | Supporting URL / Evidence | Manual Input? |
| --- | --- | --- | --- | --- |
| **Open-source license** | Verified requirement | `MIT License (OSI-approved, no commercial dual-licensing, no proprietary components)` | `https://github.com/vctrchappot/Thermion/blob/master/LICENSE` | No |
| **Build system & CI provider** | Verified requirement | `GitHub Actions (GitHub-hosted windows-latest runners) building Tauri v2 (Rust stable + Node.js 22 / React / Vite) with locked dependencies (package-lock.json, src-tauri/Cargo.lock) and NSIS installer packaging.` | `.github/workflows/ci.yml`, `.github/workflows/release-signed.yml`, `.signpath/artifact-configurations/` | No |
| **Supported operating systems** | Anticipated field | `Windows 10 and Windows 11 (64-bit x64) for prebuilt signed binaries. Source code also supports compiling on Linux and macOS.` | `README.md`, `<WEBSITE_URL>/download` | No |
| **Artifact types & filenames to sign** | Verified requirement | `1) Application PE executable: thermion.exe (distributed as Thermion-Portable.exe and bundled inside the installer). 2) Windows NSIS installer PE executable: Thermion-Setup.exe. Both carry ProductName="Thermion" and matching ProductVersion metadata. No upstream third-party DLLs or binaries are signed.` | `.signpath/artifact-configurations/app-binary.xml`, `.signpath/artifact-configurations/nsis-installer.xml` | No |

### Governance, Team Roles & Security / Privacy Statements

| Field | Classification | Recommended Answer | Supporting URL / Evidence | Manual Input? |
| --- | --- | --- | --- | --- |
| **Maintainer & approval roles** | Verified requirement | `Solo-maintained project. Committers/Authors: @vctrchappot; Code Reviewers: @vctrchappot (all external PRs require explicit review, with strict review of build scripts, lockfiles, and workflows); Release Approvers: @vctrchappot (manual approval required in SignPath for every production signing request). MFA is enabled for GitHub and will be enabled for SignPath.` | `CODE_SIGNING.md`, `<WEBSITE_URL>/code-signing` | No |
| **Privacy statement** | Verified requirement | `This program will not transfer any information to other networked systems unless specifically requested by the user or the person installing or operating it. The desktop app has no analytics, no telemetry, no crash reporter, and no auto-updater. Its only socket is an optional loopback read of LibreHardwareMonitor on 127.0.0.1 (disableable via port 0). The Windows NSIS installer uses Tauri's standard WebView2 bootstrapper only if Microsoft Edge WebView2 Runtime is missing.` | `PRIVACY.md`, `<WEBSITE_URL>/privacy` | No |
| **Security & compliance statement** | Verified requirement | `Thermion contains no malware, spyware, PUPs, or hacking/security-scanning tools. It ships no kernel/ring-0 driver, runs without administrator privileges, never modifies fan speeds (read-only cooling curves), loads vendor AMD ADL strictly from System32, enforces a strict WebView CSP, and provides standard Windows uninstallation via Settings → Apps.` | `SECURITY.md`, `src-tauri/tauri.conf.json`, `src-tauri/src/sensors/adl.rs` | No |
| **Project reputation & verifiable evidence** | Verified requirement (high scrutiny) | `Thermion is a newly published open-source project (initial public repository and v0.2.0 Windows release published on 2026-12-02) with a clean, self-contained Rust/TypeScript codebase, automated unit tests, reproducible GitHub Actions builds, complete documentation, and transparent privacy and code signing policies. There are no fabricated metrics; verifiable evidence consists of the public Git history, v0.2.0 GitHub Release artifacts, CI runs, and maintainer GitHub account (@vctrchappot).` | `https://github.com/vctrchappot/Thermion`, `https://github.com/vctrchappot/Thermion/releases/tag/v0.2.0` | **Yes** — add any real external links if you publish Thermion on forums, Hacker News, Reddit, or package managers (e.g. winget) before applying |

---

## 3. Honest Assessment of Eligibility & Reputation Risk

SignPath Foundation explicitly notes in its [Terms](https://signpath.org/terms.html):

> *"For executable programs that may be downloaded and executed based on our signature, we require a certain verifiable reputation."*

**Current risk for Thermion:**
- The GitHub repository `vctrchappot/Thermion` was created on **2026-12-02** (currently 1 star, 0 forks, 1 release `v0.2.0`).
- All technical, licensing, privacy, build-provenance, and policy requirements are met once you deploy the website and fill in your contact email.
- However, because the project is brand-new, SignPath Foundation **may defer or decline an immediate application** until the project demonstrates a track record of public releases, community visibility, or external adoption (for example, additional releases built via GitHub Actions, GitHub community activity, or a `winget` manifest).
- **Never exaggerate or fabricate** download counts, users, or contributor numbers. If SignPath defers the application, continue publishing clean CI-built unsigned releases via `.github/workflows/release-unsigned.yml` and reapply once the repository has a longer public history.

---

## 4. Post-Approval SignPath & GitHub Configuration

Once SignPath Foundation approves Thermion and provisions your organization:

### Step A — Configure SignPath.io

1. Enable **MFA** on your SignPath account.
2. Connect GitHub Actions as a **Trusted Build System** pointing strictly to `https://github.com/vctrchappot/Thermion`.
3. Create project slug `thermion` (or note the assigned slug).
4. Upload the two artifact configurations from this repository:
   - Slug `app-binary` ← `.signpath/artifact-configurations/app-binary.xml`
   - Slug `nsis-installer` ← `.signpath/artifact-configurations/nsis-installer.xml`
5. Verify your signing policy (e.g. `release-signing`) requires **manual approval** by your Approver account and uses the SignPath Foundation certificate.
6. Create a CI user in SignPath with permission to **submit signing requests** for `thermion` (not approve them!) and generate its API token.

### Step B — Configure GitHub Repository Secrets & Variables

In `https://github.com/vctrchappot/Thermion/settings/secrets/actions`:

- **Repository Secret:**
  - `SIGNPATH_API_TOKEN` = SignPath CI submitter API token
- **Repository Variables:**
  - `SIGNPATH_ORGANIZATION_ID` = Your SignPath Organization ID (UUID)
  - `SIGNPATH_PROJECT_SLUG` = `thermion` (exact project slug from SignPath)
  - `SIGNPATH_SIGNING_POLICY_SLUG` = `release-signing` (exact signing policy slug from SignPath)

*(Optionally scope these to a protected GitHub Environment such as `release` requiring manual deployment review.)*

### Step C — Activate Signed Releases & Update Status Notices

1. Run `.github/workflows/release-signed.yml` manually (`draft_release: true`) against a release tag and approve both signing requests (`app-binary` and `nsis-installer`) in SignPath.
2. Verify both downloaded release assets (`Thermion-Setup.exe` and `Thermion-Portable.exe`) show a valid Authenticode signature from **SignPath Foundation**.
3. Only **after** the first signed release succeeds:
   - Uncomment the `push: tags: ["v*.*.*"]` trigger in `.github/workflows/release-signed.yml`.
   - Update the signing status notices in `CODE_SIGNING.md`, `website/code-signing/index.html`, `website/download/index.html`, `website/index.html`, and `README.md` from **pending/unsigned** to **active SignPath Foundation code signing** with the required attribution:
     `Free code signing provided by SignPath.io, certificate by SignPath Foundation`
