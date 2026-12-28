# Resonance Trainer

<img src="assets/resonance.png" alt="Original Resonance Trainer icon" width="72" />

[Español](README.md) · **English**

[![Rust](https://img.shields.io/badge/Rust-2021-000000?style=flat-square&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![egui](https://img.shields.io/badge/eframe%20%2F%20egui-0.31.1-5573B3?style=flat-square)](https://github.com/emilk/egui)
[![Windows](https://img.shields.io/badge/Windows-x64-0078D4?style=flat-square&logo=windows&logoColor=white)](https://www.microsoft.com/windows/)
[![Steam](https://img.shields.io/badge/Steam-Build%2027109489-171A21?style=flat-square&logo=steam&logoColor=white)](https://store.steampowered.com/app/3259780/)
![Version](https://img.shields.io/badge/version-1.0.0-64748b?style=flat-square)
[![License GPL v3](https://img.shields.io/badge/license-GPL--3.0--only-blue?style=flat-square)](LICENSE)
![Languages](https://img.shields.io/badge/languages-ES%20%7C%20EN-5573B3?style=flat-square)
[![Windows CI](https://github.com/valtanders/ResonanceTrainer/actions/workflows/windows.yml/badge.svg?branch=main)](https://github.com/valtanders/ResonanceTrainer/actions/workflows/windows.yml)
![Status](https://img.shields.io/badge/status-stable-2EA043?style=flat-square)

**Standalone desktop trainer for FINAL FANTASY RESONANCE (Steam).**

Customize your own local game's progression with independent experience, Gil and mastery point multipliers. Written in Rust for Windows x64. No DLL injection, Cheat Engine dependency or modification to the installed game executable.

> Independent project, not affiliated with Square Enix or Valve.
> Back up your save and use only in your own local game.

- [Features](#features)
- [Compatibility](#compatibility)
- [Build and installation](#build-and-installation)
- [Usage](#usage)
- [Custom profiles](#custom-profiles)
- [Global hotkeys](#global-hotkeys)
- [Settings and diagnostics](#settings-and-diagnostics)
- [Architecture](#architecture)
- [Testing and development](#testing-and-development)
- [Limitations and safety](#limitations-and-safety)
- [License and source code](#license-and-source-code)
- [Credits](#credits)

## Features

| Feature | Description |
| :--- | :--- |
| EXP | Experience multiplier from ×1 to ×100. |
| Gil | Money multiplier from ×1 to ×100. |
| MRP | Mastery modifier, subject to the game's coefficient limit. |
| Presets | ×1, ×2, ×5, ×10, ×25, ×50 and ×100. |
| Custom profiles | Up to 32 named sets with independent values and checkboxes. |
| Compact view | Smaller window with vertically stacked controls. |
| Always on top | Keeps the trainer above ordinary desktop windows. |
| Channel status | Distinguishes selected, pending, armed and verified writes. |
| Preferences | Automatically saves choices, language, hotkeys and window options. |
| Auto reconnect | Detects a new process without automatically reactivating modifications. |
| Global hotkeys | Configurable F1–F11, A–Z and 0–9 with modifiers and independent registration status. |
| About | Product information, compatibility and repository links. |
| Languages | Spanish and English, switchable without restarting. |
| Diagnostics | Read-only validation, verified-write counters, copyable summary and local log. |
| History | Up to 200 completed sessions with duration and writes. |
| Updates | Manual public GitHub release check. |

### What's new in v1.0.0

- Exclusive instance lock for the same application data directory, released by the OS upon exit.
- Apply button and hotkey requests are revalidated when consumed; expired or no longer authorized requests are rejected.
- A recovered stale report requires fresh consent; a stopped worker is shown as unavailable.
- Bounded preference reads, preservation of unreadable/oversized/non-UTF-8 settings, and no redundant identical writes.
- Reduced idle UI refresh frequency; unchanged battle polling and reward engine.
- Stricter package checks, expanded tests and [security guidance](SECURITY.md).

This version is a stable release candidate until local regression tests and CI pass. The existing Steam build restriction still applies.

### What's new in v0.9.2

- The manual update check distinguishes an inaccessible stable release (HTTP 404) from a network failure, and offers a link to Releases in the browser.
- Handles HTTP 401/403/429, server errors and unexpected HTTP responses with localized messages.
- No changes to the reward engine, history, profiles, hotkeys or reconnection. No automatic downloads, installation or GitHub credentials.
- A publicly accessible stable release is required for a live version comparison.

### What's new in v0.9.1

- Local history of up to 200 completed sessions, including UTC date, duration, end reason, write counters and uncertain-restoration flag.
- Aggregated statistics for retained sessions, not inferred battle results or earned rewards.
- Profile import/export in the v0.9.0-compatible text format; merge without replacing existing profiles.
- Manual HTTPS check of the latest stable release, with no automatic download or installation.
- Copyable diagnostic summary without memory addresses, process IDs or save files.
- Reward engine, selection, consent and reconnection preserved; telemetry only observes session endings.

### What's new in v0.9.0

- Custom profiles: save, load, update (including renaming) and delete with confirmation.
- Up to 32 named profiles, preserving each EXP, Gil and MRP value and checkbox. Loading only changes selection.
- Separate `profiles.txt` storage, saved after each successful change; unreadable profile data is never overwritten.
- Expanded shortcuts: F1–F11 plus letters and digits with Ctrl or Alt, retaining F6–F11 defaults.
- Discard a hotkey draft and see the current assignments next to each action.
- No changes to reward signatures, calculation, session authorization, reconnection or the corrected v0.8.1 packager.

### What's new in v0.8.1

- GNU GPL version 3 license, declared as `GPL-3.0-only` in Cargo and displayed in About.
- License and upstream dependency license notices included in the Windows distribution.
- Separate source ZIP containing the exact built commit, Cargo.lock, vendored dependencies, offline Cargo configuration and build scripts.
- SHA-256 checksums for both ZIP files, tagged source links and bilingual release notes from `RELEASE_NOTES.md`.
- SmartScreen guidance; the executable is still not Authenticode-signed.
- No reward-engine, authorization, preference, reconnection or hotkey changes from v0.8.0.

### What's new in v0.8.0

- Original gold-and-blue application icon embedded in the Windows executable, window/taskbar and About dialog.
- Native Windows product and version information derived from the Cargo package version.
- Bilingual About dialog with links to GitHub, releases and issue reporting.
- Windows x64 CI: unit tests, release build, executable metadata verification, downloadable ZIP and SHA-256 checksum.
- A matching version tag on a commit in `main` prepares a **draft** GitHub Release for manual review and publication.
- Reward calculation, preferences, session authorization, reconnection and hotkeys remain unchanged from v0.7.1.

### What's new in v0.7.1

- Status dots are now solid circles painted directly by egui, independent of font glyph availability.
- Status colors, labels and meanings remain the same in Spanish and English.
- Visual-only correction; the v0.7.0 reward engine, authorization, settings, reconnection and hotkeys remain unchanged.

### What's new in v0.7.0

- Live language selection next to the window title.
- Localized controls, status, diagnostics, notifications and hotkey configuration.
- The chosen language is saved automatically; existing settings remain compatible and default to Spanish.
- Centralized translation catalog in `src/i18n.rs`, without additional dependencies.
- Spanish and English documentation, localization and migration tests.
- The reward engine, session authorization, reconnection and hotkeys remain unchanged from the user-validated v0.6.1.

See the [changelog](CHANGELOG.md) (Spanish) for earlier releases.

## Compatibility

| Item | Value |
| :--- | :--- |
| Platform | Windows x64 |
| Distribution | Steam |
| Steam App ID | 3259780 |
| Steam Build ID | 27109489 |
| In-game version | 1.0.2.0 |
| Process | `FFRS-Win64-Shipping.exe` |
| Trainer | 1.0.0 — stable candidate, pending validation |

Compatible executable SHA-256:

```text
B0B3829B3ACEEBA7767656B7EDE8AFF6EB4C6E4D565E543B3ED15A3488E84221
```

The trainer checks the executable hash and build signatures before connecting. Other builds are rejected; a Steam update may require a new compatibility profile.

## Build and installation

### Requirements

- Windows x64.
- [Current stable Rust / rustup](https://rustup.rs/). The instance-lock API requires Rust 1.89 or later; dependencies may require a newer release.
- [Microsoft C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with the Desktop development with C++ workload and Windows SDK.
- Git if working with the repository.

Clone the repository (or open your existing local clone):

```cmd
git clone https://github.com/valtanders/ResonanceTrainer.git
cd ResonanceTrainer
```

Use the `develop` branch for new features under validation if available.

```cmd
Compilar.bat
```

This runs the unit tests, builds for Windows x64 in release mode and copies the executable to the project root as `ResonanceTrainer.exe`. Do not run an older executable if the build fails. The Windows SDK must include `rc.exe` to embed the Windows resources.

The first v0.8.0 build adds the build-only `winresource` dependency. Keep and commit the generated `Cargo.lock`; CI requires it and builds with `--locked`.

Manual build:

```cmd
rustup target add x86_64-pc-windows-msvc
cargo test --target x86_64-pc-windows-msvc
cargo build --release --target x86_64-pc-windows-msvc
```

Manual build output: `target\x86_64-pc-windows-msvc\release\resonance-trainer.exe`.

Internet access is needed to download dependencies on the first build, not to use the trainer. If access to the game's process fails, run both programs at the same privilege level. Do not disable system protections.

### GitHub downloads

After a validated release is published, choose the matching files from [Releases](https://github.com/valtanders/ResonanceTrainer/releases):

| File | Contents |
| :--- | :--- |
| `ResonanceTrainer-v1.0.0-windows-x64.zip` | Standalone EXE, both READMEs, changelog, LICENSE, SECURITY, release notes, SOURCE.txt and dependency license notices. |
| `ResonanceTrainer-v1.0.0-source.zip` | Source at the exact built commit, Cargo.lock, scripts, LICENSE, vendor and offline Cargo configuration. |
| `SHA256SUMS.txt` | SHA-256 checksums for both ZIPs. |

Rust is not required to run the executable.

Compare the SHA-256 hash of the downloaded ZIP with its entry in `SHA256SUMS.txt`:

```powershell
Get-FileHash .\ResonanceTrainer-v1.0.0-windows-x64.zip -Algorithm SHA256
Get-FileHash .\ResonanceTrainer-v1.0.0-source.zip -Algorithm SHA256
Get-Content .\SHA256SUMS.txt
```

Compare each named entry. Do not run a file if its checksum does not match or its source cannot be verified. A checksum confirms integrity relative to its reference; it is not a digital signature or proof of origin on its own.

#### Microsoft Defender SmartScreen

The executable is not Authenticode-signed. SmartScreen may display an unknown-publisher warning for downloads without established reputation. This is not a guarantee of safety or a definitive malware finding. Download only from the official repository, verify checksums and scan with Windows protections. If in doubt, review and build the source yourself. Do not disable SmartScreen, Defender or other protections. See [Microsoft's documentation](https://learn.microsoft.com/windows/apps/package-and-deploy/smartscreen-reputation).

#### Offline source build

Extract the complete source ZIP. With stable Rust, the Windows x64 target and Windows SDK/MSVC already installed, run:

```cmd
cargo test --locked --offline --target x86_64-pc-windows-msvc
cargo build --locked --offline --release --target x86_64-pc-windows-msvc
```

The supplied `.cargo/config.toml` points to the vendored dependencies. Preserve those directories. First-time installation of the Rust toolchain or SDK is separate and may require Internet access.

## Usage

1. Start the game from Steam and load a test save.
2. Open `ResonanceTrainer.exe` and press **Detect game**.
3. Wait for **Game verified**.
4. Select a preset, load a custom profile, or adjust EXP, Gil and MRP individually.
5. Confirm the save backup for this session and press **Apply / update**.
6. Wait for each channel to become **Armed** as its source is validated. Complete a battle and check the actual rewards.
7. Press **Disable all** and **Disconnect** before closing the game.

**Save now** only saves preferences; it does not activate any multipliers. Even if a saved preference is ×5, a new session begins with all active multipliers at ×1 and requires a new backup confirmation and explicit Apply.

| Status | Meaning |
| :--- | :--- |
| Normal ×1 | No active multiplier for the channel. |
| Unapplied selection | The selection differs from the engine's last request. |
| Pending ×N | A factor has been requested but its source is not validated or activated yet. |
| Armed ×N | The engine has armed a multiplier; does not prove the final battle reward. |
| Unconfirmed state | No recent session report or disconnection in progress. |
| Verified writes | Read-back verified writes in this session, including restoration. |

For Compact view and Always on top, use windowed or borderless game mode. Exclusive full screen may prevent the native trainer window from remaining visible.

### Example rewards

Equivalent battles recorded in v0.3.1 on the target build:

| Reward | Normal | ×2 |
| :--- | ---: | ---: |
| EXP | 630 | 1260 |
| Gil | 660 | 1320 |
| MRP | 59 | 117 |

Enemy composition, difficulty, bonuses and rounding affect results. These values do not certify later releases or higher factors.

## Custom profiles

Under **Battle rewards**, expand **Custom profiles**.

1. Set the three multipliers and checkboxes, for example EXP ×5 enabled, Gil ×25 disabled and MRP ×2 enabled.
2. Enter a name and choose **Save as new**. Names accept 1–32 characters, no control characters, and are case-insensitively unique.
3. Choose a saved profile and click **Load profile**. Values and checkboxes are restored; the game remains unchanged until **Apply / update** or the configured apply shortcut.
4. **Update values** saves the current selections in the chosen profile; **Rename profile** changes only its name, preserving saved values. To remove one, click **Delete profile** and confirm.

Up to 32 profiles are supported. Each successful create, update or delete saves immediately; **Save now** still saves current preferences, not named profiles. Deletion does not change the current selection or armed rewards. Choosing a name does not load it automatically, and no profile is automatically activated on startup. `profiles.txt` is separate from `settings.txt`: a missing file starts with an empty list; an unreadable file blocks editing until fixed and reloaded. Version 1.0.0 prevents a second compatible instance using the same data directory. Do not run older trainers or other reward tools simultaneously.

Under **Import / export profiles**, enter an absolute path (the default is profiles-export.txt in the trainer folder). **Export profiles** creates a new file and refuses to overwrite an existing path. **Import profiles** merges entries: identical duplicates are skipped, but an existing name with different values, an invalid format or exceeding 32 profiles cancels the entire import. The current selection and consent are unchanged. Explorer copy-as-path with surrounding quotes is accepted.

## Global hotkeys

Enable Global hotkeys explicitly. Migration from versions before v0.6.0 keeps them disabled by default.

| Default key | Action |
| :---: | :--- |
| F6 | Toggle EXP selection |
| F7 | Toggle Gil selection |
| F8 | Toggle MRP selection |
| F9 | Apply the full selection |
| F10 | Disable all armed or pending multipliers |
| F11 | Minimize / restore the trainer |

**F6–F8 only toggle selection.** They keep the chosen factors and do not write or restore rewards themselves. F9 applies all three selections; unchecked channels request ×1. F10 stops the requested and armed channels while preserving preferences.

F9 requires a verified connection, current session backup confirmation and a recent report. Restarting the game invalidates that authorization. Repeated keydown events are not processed while the key is held.

Under Configure hotkeys, select F1–F11 with optional Ctrl, Alt and Shift modifiers, or A–Z and top-row 0–9 with Ctrl or Alt required (Shift optional). F12 and unmodified typing keys are excluded. Current assignments are shown beside each action. Discard changes cancels the draft; Reset hotkeys prepares F6–F11 and requires saving. Avoid global shortcuts used for editing or other applications, such as Ctrl+C and Ctrl+V. Duplicates are rejected and Windows registration conflicts are reported individually. Other registered hotkeys continue working. Save hotkey settings does not write to the game. Disable releases the global keys.

Hotkeys also work while minimized. F11 verifies the window state and requests foreground separately; Windows may restrict focus. If foreground cannot be confirmed, retry F11 or select the taskbar icon. Global shortcuts can conflict with other programs. The trainer does not record unrelated keystrokes.

## Settings and diagnostics

In **About**, **Check for updates** only contacts the public GitHub release endpoint when clicked, using the Windows PowerShell system component, HTTPS, no profiles or credentials, and an approximately 22-second timeout without blocking the interface. It only compares stable version numbers and offers the Releases link; it never downloads or installs updates. Network failures leave the trainer usable. HTTP 404 means no stable release is publicly accessible: the repository may be private or only have pre-releases. The dialog offers a Releases link in the browser, where users can use their own signed-in session. No GitHub tokens are requested or stored. Live version comparison requires a publicly accessible stable release. HTTP 401, 403, 429, server errors and other HTTP failures are reported separately from a transport failure.

**Session history** shows the last 200 completed validated connections, with pagination and aggregate counts. A new verified reconnection is a new session; Disable all does not end the session. Counts include restoration writes and are not battle or earned-reward totals. **Copy diagnostic summary** copies technical state without PID, addresses or save data.


The **About** dialog shows the version, license, compatible build and links to the tagged source and GitHub. Repository links open in the browser only when clicked; the dialog does not transmit gameplay data or change the game.

Select Español or English using **Language**. Language changes preserve the current session, selections and authorization. The UI translates the current stored notices and states; the underlying log stays in Spanish, and native OS error details may remain in the OS language.

Local files:

```text
%APPDATA%\ResonanceTrainer\
├── instance.lock
├── settings.txt
├── profiles.txt
├── session-history.txt
├── trainer.log
└── trainer.previous.log
```

- `session-history.txt`: up to 200 validated and completed connections, with UTC start time, duration, end reason and write counters. Saved by the worker at session end (including a normal trainer exit); forced termination may not be recorded. Unreadable history is not overwritten. No battle or earned reward totals.
- `profiles.txt`: named profiles, channel values and checkboxes. Saved upon creating, updating, renaming, deleting or importing profiles; no active requests or consent.
- `instance.lock`: retained OS lock file; its existence after shutdown is normal. Do not delete it while running.
- `settings.txt`: channel selections, hotkeys, window preferences and `language=es` or `language=en`. Saves automatically or with Save now; never persists active write requests. Reads are limited to 64 KiB. If the file cannot be read or decoded, move a backup aside with the trainer closed before recreating it. Legacy text parsing still uses safe defaults for unrecognized fields.
- `trainer.log`: connection events, requests, warnings and errors; rotates at about 512 KiB with one previous copy. No save files or memory dumps are recorded.

Diagnostics displays the combat class, base rewards per enemy, the original MRP coefficient and verified-write counters. Counters include restoration writes and do not certify final battle rewards.

## Architecture

| Technology | Role |
| :--- | :--- |
| Rust 2021 | Application and engine |
| eframe / egui 0.31.1 | Native desktop UI, Glow renderer |
| windows-sys 0.59 | Windows APIs |
| sha2 0.10 | Executable verification |
| winresource 0.1.34 | Build-time native PE metadata and icon |
| GitHub Actions | CI, packaging and draft releases |
| Cargo | Dependencies, tests and build |

```text
ResonanceTrainer/
├── Cargo.toml
├── build.rs           # Native Windows resources
├── assets/            # Original PNG, ICO and RGBA icon
├── .github/workflows/windows.yml
├── scripts/            # Packaging and distribution tests
├── LICENSE
├── RELEASE_NOTES.md
├── Compilar.bat
├── README.md
├── README.en.md
├── CHANGELOG.md
├── PRUEBAS.md
└── src/
    ├── main.rs          # UI and lifecycle
    ├── i18n.rs          # Language selection and translation catalog
    ├── branding.rs      # Product icon, links and About dialog
    ├── theme.rs         # Visual components
    ├── session.rs       # Worker and commands
    ├── session_view.rs  # Report freshness and consent
    ├── history.rs # Bounded history and statistics
    ├── history_ui.rs # History presentation
    ├── updates.rs # Manual version check
    ├── update_ui.rs # Asynchronous check state
    ├── saved_profiles.rs # Named profiles and storage
    ├── profiles_ui.rs # Profile editor
    ├── hotkey_config.rs # Key settings and validation
    ├── hotkey_state.rs  # Shared preferences and authorization
    ├── hotkeys.rs       # Native global hotkeys
    ├── window_toggle.rs # Verified asynchronous window restore
    ├── engine.rs        # Read, apply, restore
    ├── windows.rs       # Process and memory operations
    ├── profile.rs       # Compatibility profile
    ├── pattern.rs       # Signature resolution
    ├── rewards.rs       # Calculations and limits
    ├── reconnect.rs     # Controlled reconnection
    ├── settings.rs      # Preference persistence
    └── diagnostics.rs   # Rotating local log
```

The UI sends session commands over channels to the worker, which owns the engine and reports state. Translation occurs at the presentation boundary; the engine and its log retain the original diagnostics. To add another language, extend the `Language` enum, catalog, configuration codec and selector, then add coverage tests.

## Testing and development

Run:

```cmd
cargo test --target x86_64-pc-windows-msvc
```

Unit tests cover calculations, signatures, bounds, conflicts, presets, preferences, reconnection, session authorization, hotkeys, window transition decisions and localization.

| Release | Validation |
| :--- | :--- |
| v0.3.1 | EXP/Gil ×2 and MRP rounding verified |
| v0.4.0 | Build and preference persistence checked |
| v0.5.0 | Windows build succeeded; regressions reported |
| v0.5.1 | Regression tests passed on user's Windows PC |
| v0.6.0 | Hotkeys verified except F11 restore |
| v0.6.1 | All tests passed on user's Windows PC |
| v0.7.0 | Functional tests passed on user’s Windows PC; visual defect reported in status indicators |
| v0.7.1 | All tests passed on user’s Windows PC |
| v0.8.0 | Local regression, CI and draft release confirmed by user |
| v0.8.1 | User confirmed tests and publication, including ZIP fix |
| v0.9.0 | User confirmed 18/18 functional tests and release publication |
| v0.9.1 | 18/20 user checks passed; update check and offline test pending |
| v0.9.2 | 14/14 local user checks passed; pre-release published |
| v1.0.0 | Stable candidate; Windows regression and CI pending |

See [PRUEBAS.md](PRUEBAS.md) (Spanish) for the full regression plan. For this release, check the license and source links in About, both packages, third-party notices, offline source build and draft release notes. Recheck language switching, status dots, F6–F11 and reconnection.

Use `develop` for integration; promote to `main` only after successful testing. Keep compiled binaries, `target/` and local configuration out of commits.

### CI and draft releases

The [Windows workflow](.github/workflows/windows.yml) runs on pushes to `develop` and `main`, pull requests targeting those branches, and manual runs. It runs Rust and packaging tests, builds with the committed lockfile, verifies executable metadata, exports the exact commit, vendors the locked dependencies and checks offline dependency resolution. The Windows and source ZIPs, SHA-256 checksums and release notes are uploaded (14-day artifact retention, subject to repository settings).

Build locally, commit the generated lockfile, push to `develop`, and wait for CI to pass. After local validation, merge to `main` and push it. Create and push the tag matching Cargo:

```cmd
git tag -a v1.0.0 -m "Resonance Trainer v1.0.0"
git push origin v1.0.0
```

The tag must match the Cargo version and point to a commit in `main`. After successful CI, a draft release is created with both ZIPs, their checksums and the description from RELEASE_NOTES.md. Review the assets, source, third-party notices and release notes before publishing manually. For v1.0.0 publish as a normal release, not a pre-release, only after validation. A live comparison can then be checked from v0.9.2 if the repository is public. Update RELEASE_NOTES.md along with Cargo.toml for future versions. An existing release is never intentionally overwritten. If GitHub rejects creation, check repository Actions permissions.

## Limitations and safety

See [SECURITY.md](SECURITY.md) for local-use precautions and [REVIEW.md](REVIEW.md) for the release review.

- The installed executable and save files are not edited directly.
- EXP and Gil scale enemy base values; the game calculates the actual battle rewards.
- MRP scales the current difficulty coefficient, capped at 100. For original coefficient 1.5, ×100 is limited to approximately ×66.67 effective.
- The engine preserves original and last-written values and refuses to overwrite unexpected changes. Enemy reward safety bound: 100,000,000.
- Apply before defeating enemies. Very short battles may finish before the external polling detects reward sources.
- Do not change difficulty or combine reward trainers/mods while active. External reads and writes are not atomic relative to the game's own operations.
- Restoration is attempted on disabling, disconnecting and normal shutdown. An unconfirmed restoration requires restarting the game. Forced termination does not guarantee restoration. Restarting clears memory modifications but **does not reverse rewards already obtained**.
- Compatibility with future Steam builds is not guaranteed.

## License and source code

The project is distributed under the [GNU General Public License, version 3](LICENSE), SPDX identifier `GPL-3.0-only`. Distribution packages include LICENSE and dependency license notices. Third-party components retain their respective licenses.

- [Tagged v1.0.0 source](https://github.com/valtanders/ResonanceTrainer/tree/v1.0.0).
- Download the corresponding-source ZIP alongside the Windows ZIP on the [v1.0.0 release page](https://github.com/valtanders/ResonanceTrainer/releases/tag/v1.0.0).
- SOURCE.txt in the binary archive also points to the matching source package.

No game files, artwork or music are distributed.

## Credits

- Katzy: Cheat Engine table v1.36 for Steam 1.0.2.0 / build 27109489, used as a technical signature reference.
- neoru-droid: `FinalFantasyResonance_EN_v1.1.CT`, a reference for Unreal Engine structures and reward sources.
- [Rust](https://www.rust-lang.org/), [egui](https://github.com/emilk/egui) and dependencies.

Independent Rust implementation. Reference tables, their scripts and the game binaries are not redistributed.
