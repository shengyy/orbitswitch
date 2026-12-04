<p align="center"><img src="assets/brand/app-icon.svg" width="104" alt=""></p>
<h1 align="center">OrbitSwitch</h1>

OrbitSwitch lives in the macOS menu bar or Windows system tray. Use it to switch between
**your own subscription accounts** and see how much coding quota each has left, when it resets,
and which client is signed in.

<picture><source media="(prefers-color-scheme: dark)" srcset="assets/screenshots/hero-dark.png"><img src="assets/screenshots/hero-light.png" width="640" alt="OrbitSwitch showing fictional subscription accounts and their remaining quota"></picture>

| Tab | Managed clients | Quota shown |
|---|---|---|
| Gemini | Antigravity desktop and `agy` CLI | Google's model groups |
| ChatGPT | Codex desktop and CLI | Codex usage windows and additional pools |
| Claude | Claude Desktop and Claude Code | Shared and model-specific windows |

A failed refresh leaves the last known numbers visible with a stale label. The bilingual
[website](https://shengyy.github.io/orbitswitch/) has an interactive demo.

## Download and use

Download the universal **.dmg** for macOS 26+ or the **-setup.exe** for Windows 10/11 x64 from
[GitHub Releases](https://github.com/shengyy/orbitswitch/releases/latest). On macOS, drag
OrbitSwitch to Applications. The app is ad-hoc signed and unnotarized. If macOS blocks first
launch, use **System Settings → Privacy & Security → Open Anyway**. The Windows installer is
unsigned and SmartScreen may ask for confirmation.

1. Install the official clients you want to manage. Adding a Codex or Claude account requires its CLI.
2. Open the tray or menu bar icon and choose a tab. **Import** saves the current sign-in.
   **Add account** opens an isolated sign-in and keeps your active session. For Gemini, use
   **Copy sign-in link** to finish in another browser on the same computer within five minutes.
3. To include Claude Desktop, sign in to the same account and workspace in Desktop and Claude Code,
   then import. OrbitSwitch verifies the pair.
4. Select an account, review the affected clients and confirm. OrbitSwitch closes their processes,
   writes and verifies the sign-in, and reopens the desktop app. Reopen CLI sessions yourself.
   If verification or writing fails, OrbitSwitch attempts to restore the previous credentials.

A confirmed Codex switch or **Restart** can recover local projects and chat memberships hidden by
an earlier switch. Cloud projects and remote memberships stay with their owners. On macOS,
Antigravity switching, Codex and Claude identity/quota reads, Claude Desktop binding, and local
project recovery after a Codex restart have been verified. End-to-end Codex/Claude switching,
sidebar expansion, isolated CLI browser enrollment and native Windows client behavior are unverified.

If upgrading from AgyOrbit or OrbitSwitch 0.2.1, close the older app first. Keep its data and
credential-store entries until OrbitSwitch has successfully migrated the saved accounts.

## Build from source

Install Git, [Bun](https://bun.sh), [Rust via rustup](https://rustup.rs) and the
[Tauri prerequisites](https://tauri.app/start/prerequisites/) for your platform
(Xcode Command Line Tools on macOS, MSVC build tools and WebView2 on Windows).
Run these commands in a terminal (Git Bash on Windows).

```sh
git clone https://github.com/shengyy/orbitswitch.git
cd orbitswitch
bun install --frozen-lockfile
bun run check
bun tauri build --config '{"bundle":{"createUpdaterArtifacts":false}}' --ci
```

Find the installer for your machine in `src-tauri/target/release/bundle/`.
The local build skips signing updater packages, which requires the release key.

## Local data and security

OrbitSwitch saves account names, emails, plans and credential fingerprints in `accounts.json`
under `~/Library/Application Support/io.github.shengyy.orbitswitch/` on macOS or
`%APPDATA%\io.github.shengyy.orbitswitch\` on Windows. The OS credential store holds saved
grants and sessions. The Rust backend handles tokens and paired Claude Desktop authentication
cookies. Quota snapshots stay in memory. Codex project recovery updates local desktop metadata
after confirmation and leaves chat content in place.

Sign-in, renewal and quota checks contact the provider. Claude Desktop binding sends its session
cookies to `claude.ai` to verify the account and organization. Updates use GitHub Releases and
verify the signed package before installation. OrbitSwitch has no account server or telemetry.

Report vulnerabilities privately with the version, platform and steps using fictional data.
[Private security report](https://github.com/shengyy/orbitswitch/security/advisories/new).

Independent of Google, OpenAI and Anthropic. [MIT license](LICENSE).
