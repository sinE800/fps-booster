# FPS Booster

**The game booster that shows its work.**

[![Latest release](https://img.shields.io/github/v/release/sinE800/fps-booster?label=release&color=38bdf8)](https://github.com/sinE800/fps-booster/releases/latest)
[![CI](https://img.shields.io/github/actions/workflow/status/sinE800/fps-booster/ci.yml?branch=main&label=CI)](https://github.com/sinE800/fps-booster/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/github/license/sinE800/fps-booster?color=34d399)](LICENSE)
![Windows 10/11 x64](https://img.shields.io/badge/platform-Windows%2010%2F11%20x64-0078D6)
![No telemetry](https://img.shields.io/badge/telemetry-none-34d399)

**English** · [Français](README.fr.md) · [Español](README.es.md) · [Deutsch](README.de.md) · [Português](README.pt.md)

[![Download fps-booster-windows-x64.exe](https://img.shields.io/badge/Download-Windows%20x64%20.exe-16a34a?style=for-the-badge&logo=windows&logoColor=white)](https://github.com/sinE800/fps-booster/releases/latest/download/fps-booster-windows-x64.exe)

<img src="assets/icon_256.png" width="88" height="88" alt="FPS Booster icon">

A transparent readiness score, an automatic boost when your game starts, and exact restore of every change — even after a crash. Portable, open source (MIT), 5-language interface. No telemetry, no registry changes, no apps closed, no invented FPS.

Game performance optimizer for **Windows 10/11**, written in **Rust** with the Win32 API (`windows`) and an **egui/eframe** interface.

> **Receipts, not promises.**

## Why another game booster?

Most boosters promise "more FPS" and change a lot behind a green button: they close apps, stop services, tweak system settings — and rarely show how to undo it. FPS Booster takes the opposite bet: **fewer actions, fully explained, always reversible.**

| What FPS Booster guarantees | What it means for you |
| --- | --- |
| **A score you can check** | The readiness index out of 100 comes from 5 measured criteria. Every point is explained; no FPS number is invented. |
| **A plan before the click** | The Optimizations card lists what will change, and the action bar projects only the deterministic score gain (+15 priority, +20 power plan). |
| **Exact restore** | Before each change, the original CPU priority class and power plan are saved. RESTORE puts them back unchanged. |
| **Crash recovery** | The restore point is written before the change. If FPS Booster or Windows is killed, the next launch restores the original state automatically. |
| **A boost that stays in its lane** | No app is closed or paused, no registry key is changed, no Real-time priority, no anti-cheat bypass, no telemetry, no network access. |
| **Pick once, boost every time** | Your target game, options and Auto-boost are remembered between launches. |
| **Source code you can audit** | MIT licensed, built in public on GitHub Actions with locked dependencies, a SHA-256 checksum, a build provenance attestation and a CI check that no network crate enters the Windows build. |

**Receipts, not promises:** after each boost, the report shows what changed, before → after. Want proof of the recovery promise? Start a boost, kill FPS Booster in Task Manager, launch it again: the recovery banner restores your original state.

### New in v0.1.0

- **Pick once.** Target game, options and Auto-boost are saved in `settings.txt` and restored at the next launch.
- **See the plan.** A "What will change" panel lists the exact operations before you click, and the score projection counts only deterministic criteria.
- **A clearer identity.** App icon in Explorer, taskbar and window, header logo, arc score gauge, WCAG AA contrast on the main buttons.
- **Always within reach.** The BOOST/RESTORE bar stays visible while you scroll. `Ctrl+B` boosts, `Ctrl+R` restores, `F5` refreshes.
- **More accessible.** The main window exposes its controls to Windows UI Automation through AccessKit (not yet verified with a screen reader).

## Features

| Feature | FPS Booster v0.1.0 |
| --- | --- |
| **Transparent readiness score** | Score out of 100 computed from 5 measured criteria (game running, CPU priority, power plan, available memory, process count). No invented FPS: every point is explained. |
| **Plan before boost** | A compact panel lists what will change (CPU priority, power plan, RAM cleanup) and the action bar shows the projected deterministic gain. |
| **Auto-boost (sentinel)** | Pick your game once. FPS Booster watches it, applies the boost as soon as it starts and restores as soon as it closes. |
| **Preferences remembered** | Target game, option checkboxes and Auto-boost state are saved locally (`settings.txt`) and restored at the next launch. |
| **Exact restore** | The original CPU priority class (Idle, Below normal, Normal or Above normal) and the original active power plan are saved before the boost and put back unchanged. |
| **Recovery after a forced shutdown** | The session log is written before each change. If the app is killed, crashes or loses power, the original state is restored automatically on the next launch. |
| **Quantified session report** | After each boost: target, score before/after, priority class, power plan, working set trimmed and available memory. One click copies the report to the clipboard. |
| **5-language interface** | English, French, Spanish, German and Portuguese. Detected from Windows, switchable in the header and remembered between launches. |
| **Built for daily use** | App icon, header logo, arc gauge, always-visible action bar, Ctrl+B / Ctrl+R / F5 shortcuts, AccessKit exposure to Windows UI Automation. |
| **Safety by design** | No process is closed, no registry change, no Real-time mode, no anti-cheat bypass. |

## Download and verify

The Windows x64 executable is built natively (MSVC) by GitHub Actions and published in [Releases](https://github.com/sinE800/fps-booster/releases/latest):

- [fps-booster-windows-x64.exe](https://github.com/sinE800/fps-booster/releases/latest/download/fps-booster-windows-x64.exe) — portable app;
- [SHA256SUMS.txt](https://github.com/sinE800/fps-booster/releases/latest/download/SHA256SUMS.txt) — SHA-256 checksum.

```powershell
# 1. Check the checksum (compare with SHA256SUMS.txt)
Get-FileHash .\fps-booster-windows-x64.exe -Algorithm SHA256
certutil -hashfile .\fps-booster-windows-x64.exe SHA256

# 2. Check the build provenance (GitHub CLI 2.50 or newer)
gh attestation verify .\fps-booster-windows-x64.exe --repo sinE800/fps-booster
```

1. Download `fps-booster-windows-x64.exe`.
2. Double-click the file and accept the UAC prompt (administrator).
3. Select the game process, check the options and click **BOOST**.
4. For sentinel mode, check **Auto-boost (sentinel)**: the boost will start by itself on the next launch of the game.

The binary is not code-signed: Windows SmartScreen may show a warning (“More info” → “Run anyway”). The checksum and the provenance attestation let you confirm that the file was built by this repository's release workflow.

Dependencies are locked in `Cargo.lock`, but a rebuild is not guaranteed to be byte-for-byte identical. Use the published SHA-256 checksum and the provenance attestation as the trust anchor.

To publish a new version, raise `version` in `Cargo.toml`, push a `v*` tag or run the **Windows Release** workflow from the Actions tab on `main`. The workflow refuses a tag that does not match `Cargo.toml`, a manual run outside `main`, and any run when the release already exists; the release notes come from the matching `CHANGELOG.md` section. It runs format, lint and tests first, builds the executable, computes its checksum, attests the build provenance and creates the Release.

## Trust & verification

GitHub Releases of `sinE800/fps-booster` is the only official download channel. Other projects with the same name exist and are not related to this repository.

| Claim | How you can check it |
| --- | --- |
| Open source under MIT | Read `src/` and [LICENSE](LICENSE). |
| Built by this repository's workflow | Run `gh attestation verify` and compare the SHA-256 with `SHA256SUMS.txt` (see above). |
| No network access | The application uses no network library; CI lists the Windows dependency tree (`cargo tree`) and fails if an HTTP/TLS/socket crate appears. |
| Local data only | [PRIVACY.md](PRIVACY.md) lists the small text files in `%LOCALAPPDATA%\FPSBooster`. |
| No registry change, no process closed, no Real-time priority, no anti-cheat bypass | The guarantees are described below; the Win32 calls and what is never called are listed in [SECURITY.md](SECURITY.md). |
| Not code-signed | The binary is unsigned: SmartScreen may warn. There is no certificate to verify. |

## How FPS Booster compares

Checked in December 2026 against vendor pages and public documentation. "Not documented" means we found no public guarantee — it does not prove the feature is absent. Vendors change features and prices: check before you choose.

| | FPS Booster v0.1.0 | Process Lasso | Razer Cortex | Smart Game Booster | Wise Game Booster | ISLC |
| --- | --- | --- | --- | --- | --- | --- |
| License / price | Free, MIT (open source) | Free for home use; Pro one-time payment | Free (closed source) | Free tier; paid VIP/SVIP tiers | Free (closed source) | Free (closed source) |
| Open source | Yes | No | No | No | No | No |
| Main job | Narrow, reversible boost + transparent score | Per-process CPU rules, affinities, ProBalance | Automatic game boost, game launcher, clips | All-in-one boosting, driver updates, network tools | One-click cleanup: ends apps, stops services | Clears the standby memory list |
| Closes or pauses background apps | Never | No | Yes (stops non-essential processes while gaming) | Yes (premium feature) | Yes | No |
| Automatic boost when the game starts | Yes (target game; restores on exit) | Per-process rules + ProBalance (always active) | Yes (auto-boost at game launch) | Not documented | No | Runs continuously with thresholds |
| Score out of 100 with explanations | Yes (5 measured criteria) | No | No | No | No | No |
| Exact restore of original priority class + power plan | Yes, saved before the change | Not documented | Auto-restore when gaming ends (details not documented) | Not documented | Not documented | Not applicable |
| Recovery on next launch after a crash or forced shutdown | Yes (write-ahead log) | Not documented | Not documented | Not documented | Not documented | Not applicable |

### Which tool for which job

- **Per-process CPU affinity, priority rules and ProBalance:** Process Lasso.
- **Game launcher, automatic stop of background apps and game clips:** Razer Cortex.
- **All-in-one suite with driver updates and network tools:** Smart Game Booster (paid tiers).
- **Standby memory list cleaning:** ISLC.
- **A small auditable tool that scores readiness, shows its plan, boosts your target game automatically and gives back exactly what it changed:** FPS Booster.

FPS Booster never closes apps or changes the registry, and it restores only its own changes. Many players can use it alongside the tools above.

Sources: [Razer Cortex Booster](https://www.razer.com/cortex/booster), [Process Lasso free vs Pro](https://processlasso.org/help/free-vs-pro), [Smart Game Booster manual](https://www.itopsoftware.com/user-manual/sgb), [Wise Game Booster](https://www.wisecleaner.com/wise-game-booster.html), [Wagnardsoft ISLC](https://www.wagnardsoft.com/).

---

## Interface languages

The interface, logs, error messages, readiness tips, power plan names, session report and copied report are available in:

- **English** (`en`)
- **Français** (`fr`)
- **Español** (`es`)
- **Deutsch** (`de`)
- **Português** (`pt`)

How it works:

- On first launch, FPS Booster reads the Windows display language (`GetUserDefaultUILanguage`); unsupported languages fall back to English.
- Change the language at any time with the selector next to the version in the header. Labels, the readiness score, the last boost report, the active-state chips and the recovery banner update immediately. Log entries already written stay as they were recorded. A log entry confirms the change.
- The choice is saved in `%LOCALAPPDATA%\FPSBooster\language.txt` and restored at the next launch. If the preference cannot be saved, a warning is logged instead of failing silently.
- Documentation on GitHub is available in English (this file) and in the four other languages: [Français](README.fr.md), [Español](README.es.md), [Deutsch](README.de.md), [Português](README.pt.md).

---

## How the optimizations work

### Readiness score (`src/optimizer/diagnostic.rs`)

The **Readiness score** card shows a rating out of **100 points** and five detailed chips:

| Criterion | Max points | Scale |
| --- | ---: | --- |
| Target game running | 25 | 25 if at least one process of the target game is active |
| Game CPU priority | 15 | 15 if the target game runs in `HIGH_PRIORITY_CLASS` (0 without a running target or for a listed anti-cheat game) |
| Power plan | 20 | 20 if “High performance” or “Ultimate performance” is active |
| Available memory | 25 | 25 from 50 % free, 18 from 35 %, 10 from 20 %, otherwise 3; 0 if memory cannot be read |
| Process count | 15 | 15 from 1 to 120 processes, 10 up to 180, 5 up to 260, otherwise 2; 0 if the list is empty |

- Tips sorted by potential gain explain what to do to improve the score; the four best tips are shown.
- Physical memory is read with `GlobalMemoryStatusEx`, the active power plan with `PowerGetActiveScheme`.
- CPU priority is read from the process list already collected: no extra snapshot during a refresh or an Auto-boost tick.
- The score is an indicator of the system state. It is not an in-game FPS measurement and does not guarantee an FPS gain.
- A game protected by Vanguard or Easy Anti-Cheat is reported: CPU priority is not forced and no bypass is attempted.

### CPU priority (`src/optimizer/process.rs`)

- Processes are listed with `CreateToolhelp32Snapshot`, `Process32FirstW` and `Process32NextW`.
- `set_high_priority("game.exe")` applies **`HIGH_PRIORITY_CLASS`**. A process already at High or Real-time priority is left untouched (never downgraded).
- Known protected games (Vanguard, Easy Anti-Cheat) are refused **before** any process is opened. Known anti-cheat components (`vgc.exe`, `EasyAntiCheat.exe`, etc.) are refused before any call.
- After `OpenProcess`, the executable name is checked again with `QueryFullProcessImageNameW`: if Windows reused the PID for another process, that process is skipped.
- The original priority class (Idle, Below normal, Normal or Above normal) is saved in the session log and restored by **RESTORE**, on exit or during recovery. If the class is unknown, restore uses `NORMAL_PRIORITY_CLASS`.
- **`REALTIME_PRIORITY_CLASS` is never used**: no public function allows requesting or restoring it.
- Win32 handles are closed automatically (`OwnedHandle`, RAII).
- On `ERROR_ACCESS_DENIED` (code 5), the software attempts no bypass: the denial is classified and reported.
- Readiness score and sentinel reuse one process snapshot per tick.

### Power (`src/optimizer/power.rs`)

- The active power plan is read with `PowerGetActiveScheme` **before** any change. If it cannot be read, the change is refused (no boost without a restore point).
- `best_performance_plan()` lists installed plans (`PowerEnumerate`) then chooses:
  1. **High performance** (`8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c`) if installed;
  2. otherwise **Ultimate performance** (`e9a42b02-d5df-448d-aa00-03f14749eb61`) if installed;
  3. otherwise returns a clear error (`PowerPlanUnavailable`).
- If the performance plan is already active, nothing is changed, nothing is counted as applied and the plan is not “owned” by FPS Booster.
- Otherwise the original GUID is written to the session log before activation, then **RESTORE**, exit or recovery re-enables that exact plan (even a custom plan). Old session logs without a GUID fall back to **Balanced**.
- No plan is created, duplicated or deleted by the software.

> On some laptops (Modern Standby), “High performance” is not offered. You can create “Ultimate performance” once with `powercfg -duplicatescheme e9a42b02-d5df-448d-aa00-03f14749eb61`, then restart FPS Booster.

### Memory cleanup (`src/optimizer/memory.rs`)

- `clean_background_memory(exclude_exe)` reduces the working set of background processes with **`EmptyWorkingSet`**, without ever closing a process.
- Only processes with at least **64 MiB** of working set are trimmed: below that, there is nothing measurable to gain.
- Always ignored: the target game, FPS Booster itself, critical system processes (`System`, `Registry`, `csrss.exe`, `lsass.exe`, `dwm.exe`, etc.), interactive shells (`explorer.exe`, `StartMenuExperienceHost.exe`, `ShellExperienceHost.exe`, `SearchHost.exe`, `ApplicationFrameHost.exe`) and anti-cheat components.
- The executable name is checked after opening each process (PID reuse).
- **The gain is an estimate.** The displayed value is the sum of working-set reductions measured before/after with `GetProcessMemoryInfo`. Shared pages can be counted in several processes, and Windows may reload pages from the standby list or the pagefile. The report also shows **available physical memory before → after** (`GlobalMemoryStatusEx`), which you can check in Task Manager.
- Denied accesses are counted; other accessible processes are handled normally. An error is returned only when nothing could be trimmed, some accesses were denied and no process was skipped for being small.

### Recovery after a forced shutdown (`src/optimizer/session.rs`)

- The minimal state is written **before** each change (write-ahead) to `%LOCALAPPDATA%\FPSBooster\session.txt`. If the log cannot be written, the optimization is skipped: no change is made without a restore point.
- The file contains only: version, target process name, previous priority class, active-power flag and the GUID of the original power plan. The current format is version 2; version 1 logs are still read.
- Writes are atomic: a temporary file in the same folder, `sync_all`, then rename. Symbolic links and reparse points are refused for the folder and for the file. The data folder is found with `SHGetKnownFolderPath(FOLDERID_LocalAppData)`; there is no fallback to `%TEMP%`.
- After a complete restore, the file is deleted.
- **On the next launch after a forced shutdown** (Task Manager, crash, power loss), FPS Booster detects the file and:
  1. re-enables the original power plan;
  2. restores the original priority class if the target is still running (otherwise the priority is considered restored);
  3. shows the recovery banner and logs the operation;
  4. deletes the file if everything succeeded. On partial failure, the file is kept to retry on the next launch and the banner is shown as a warning.
- A file that is unreadable, too large or from an unsupported version is **not deleted**: it is renamed `session.bad` (or `session.bad.<timestamp>` if that name already exists) and a warning is shown. No automatic restore is done from an invalid file.
- The file stays local to the machine and is never sent over the network.

### Session report

- After each boost, a **Last boost report** card summarizes: target, readiness score before → after, CPU priority, power plan (with the previous plan), working set trimmed with available memory before → after; a result row appears when nothing was applied.
- The report is built from neutral data, so switching the language re-renders it; the next **Copy report** uses the new language.
- The **Copy report** button puts shareable text in the clipboard. **Hide** collapses the card; **Show report** brings it back. The report covers the last boost only (RESTORE does not create one).
- The report states the guarantees: no process closed, no registry change, exact restore available.

### Presets

Four buttons fill the checkboxes in one click:

- **Competitive**: CPU priority + power plan + RAM cleanup;
- **CPU + RAM**: CPU priority + RAM cleanup, without touching the power plan;
- **Power only**: high-performance power plan only;
- **RAM only**: working set reduction only.

Options stay locked during an operation and while a boost is active, to avoid any inconsistent state.

### Preferences remembered (`src/settings.rs`)

- Target game, the three option checkboxes and Auto-boost are saved in `%LOCALAPPDATA%\FPSBooster\settings.txt` (format `key=value`, `version=1`).
- The file is read with a 1 KiB limit and written atomically (temporary file, `sync_all`, rename) through the same safe storage as the session log; links and reparse points are refused.
- An unsupported or missing version gives the defaults (CPU, power plan and RAM cleanup checked; Auto-boost off). Invalid values are ignored, and a saved target is validated like any process name.
- If the file cannot be written, a warning is logged and the app keeps the choices of the current session.
- Only preferences are stored: the active boost state stays in `session.txt`, which drives exact restore.

### Plan preview and projected score

- While idle, the Optimizations card shows **What will change**: CPU priority (`target → high priority`, already high, or skipped for a protected game), power plan (switch, already optimized, or skipped when no performance plan is installed) and RAM cleanup (estimate, no app closed).
- The action bar shows **After boost: X / 100 points (+N)** only for deterministic criteria: `+15` when the target game is running, not protected and not already at high priority, and `+20` when a performance plan is installed and not active. Memory and process-count points are never projected.
- Keyboard shortcuts: `Ctrl+B` boosts, `Ctrl+R` restores, `F5` refreshes. They are ignored while a text field has focus or an operation is running. Hovering a disabled BOOST button explains what is missing.

---

## Usage

### Manual boost

1. Start the game.
2. Start FPS Booster and accept the UAC prompt.
3. In the header, pick your language if needed.
4. Find and select the game process (for example `cs2.exe`). Use **No target** to clear the selection.
5. Check the desired optimizations (or click a preset). The "What will change" panel and the projected score update; click **BOOST** (or press `Ctrl+B`).
6. Read the readiness score and the session report: each step shows `OK` or `ERROR` in the log.
7. Click **RESTORE** (or press `Ctrl+R`) or close the app to return to the original priority class and power plan.

### Automatic boost (sentinel)

1. Select the target game and check the desired options.
2. Check **Auto-boost (sentinel)**. The log confirms monitoring. Target, options and Auto-boost are saved and restored at the next launch.
3. Start the game: the boost is applied automatically.
4. Close the game: FPS Booster automatically restores the original priority class and power plan.
5. To stop monitoring, restore if needed, then uncheck Auto-boost.

Auto-boost polls the process list about every 1.2 s only when the checkbox is checked. One attempt is made per game launch: a failure (for example anti-cheat) does not loop.

---

## Safety, privacy and limits

- **No anti-cheat bypass.** An access denial is logged, not forced. The lists of games protected by Vanguard/Easy Anti-Cheat are **not exhaustive**; they only improve error messages and early refusal. An unlisted game stays protected the same way: access denial is simply reported without an anti-cheat name.
- **No Real-time mode, no process closing, no registry change.**
- RAM cleanup is a one-time action: Windows reloads pages as needed. Critical system processes, interactive shells and the target game are never touched. The reported figure is a working-set estimate; check available memory before → after for a verifiable value.
- The power plan and CPU priority class are restored on normal exit. After a forced shutdown, the session log restores them automatically on the next launch. If that next launch does not happen, the high-performance plan may stay active in the meantime: you can also set “Balanced” manually in Windows.
- If the original power plan was deleted in the meantime, restore fails cleanly, the session log is kept and the recovery banner reports the failure.
- If a priority restore is persistently refused (access denied), the target is no longer tracked and a warning explains that the process keeps its current priority until it closes. This prevents RESTORE from being stuck.
- The readiness score is an indicator of the system state (target, priority, power, memory, processes). It is not an in-game FPS measurement and does not guarantee an FPS gain.
- **Local files:** `%LOCALAPPDATA%\FPSBooster\session.txt` contains the target process name, the previous priority class and the power plan GUID; `language.txt` contains the two-letter language code; `settings.txt` contains the target game, the option checkboxes and the Auto-boost flag. None of these files is encrypted or signed. Editing `session.txt` can only request actions the app already performs as administrator (a priority class below High, a power plan switch); editing `settings.txt` only preselects options. All files are recreated safely; invalid session logs are quarantined as `session.bad`. See [PRIVACY.md](PRIVACY.md).
- **No telemetry, no network access.**

### Accessibility limits

- The main window is exposed to **Windows UI Automation through AccessKit** (the `accesskit` feature of eframe): screen readers can discover its labels and controls. This has **not yet been verified with Narrator or NVDA**; reports are welcome.
- The BOOST and RESTORE buttons use dark green/orange fills with white text (contrast ≈ 5:1, WCAG AA). Informative text uses 13 px or more; the disabled BOOST button is gray with gray text instead of bright green.
- The theme is dark only; there is no light theme and no high-contrast theme.
- Keyboard: Tab moves between widgets, Enter/Space activates them; `Ctrl+B`, `Ctrl+R` and `F5` trigger boost, restore and refresh. Full keyboard navigation and focus outlines are not custom-designed.

---

## Build and test

Requirements: Rust **1.95 or newer** (the project's MSRV, also required by eframe 0.38.1) and, on Windows, the MSVC build tools (Visual Studio Build Tools with the Windows SDK).

```powershell
cargo fmt --all --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo run --locked --release
```

The executable is produced in `target\release\fps-booster.exe`. Windows shows a UAC elevation prompt at launch.

Dependencies are locked in `Cargo.lock` (committed); CI builds with `--locked` and Rust 1.95.0. Main dependencies (`Cargo.toml`):

```powershell
cargo add eframe@0.38.1 --no-default-features -F glow,default_fonts,accesskit
cargo add windows@0.101.0 -F Win32_Foundation,Win32_Security,Win32_System_Threading,Win32_System_Diagnostics_ToolHelp,Win32_System_ProcessStatus,Win32_System_Power,Win32_System_Registry,Win32_System_SystemInformation,Win32_System_Com,Win32_UI_Shell,Win32_UI_WindowsAndMessaging,Win32_Globalization
cargo add --build embed-resource@3.0.12
```

Unit tests run on Windows (they call Win32 APIs and write to a temporary folder): score thresholds, projected gain and projected score, tip sorting, session and settings parsing/serialization, atomic storage, process name validation and priority classes, anti-cheat refusal, power plan names, completeness and placeholders of the 5 language tables, localized report/recovery rendering.

### Continuous integration

- `.github/workflows/ci.yml` runs on pushes to `main`, pull requests, manual dispatch and a weekly schedule (security audit only):
  - Windows job: `cargo fmt --all --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked`, release build, then a network-stack check (`cargo tree -e normal` for `x86_64-pc-windows-msvc`, fails if an HTTP/TLS/socket crate appears).
  - Audit job: `cargo audit` through `rustsec/audit-check`, with `checks: write` and `issues: write`.
- `.github/workflows/windows-release.yml` runs format, lint and tests, builds with `--locked --release`, creates `SHA256SUMS.txt`, attests build provenance, uploads the artifact and publishes the Release from the matching `CHANGELOG.md` section; manual dispatch is allowed from `main` only.
- Workflows pin GitHub Actions by commit SHA, use `persist-credentials: false` on checkout, keep `contents: read` at workflow level and grant `contents: write` only to the release job. Dependabot watches Cargo and GitHub Actions weekly, grouped.
- Runner: `windows-2022` (pin) with Rust `1.95.0`.

### Administrator elevation (UAC)

- [`assets/app.manifest`](assets/app.manifest) declares `requestedExecutionLevel level="requireAdministrator"`, Windows 10/11 compatibility and DPI awareness.
- [`assets/app.rc`](assets/app.rc) references this manifest as an `RT_MANIFEST` resource (ID 1).
- [`build.rs`](build.rs) compiles and links this resource with `embed-resource`.

On a Windows host, a manifest embedding failure stops the build: no binary without a UAC request is produced. When cross-compiling from Linux without `windres`/`llvm-rc`, the build only prints a warning (see “Cross-checking”).

### Cross-checking (Linux)

```bash
rustup target add x86_64-pc-windows-gnu
cargo check --locked --target x86_64-pc-windows-gnu
cargo clippy --locked --target x86_64-pc-windows-gnu --all-targets -- -D warnings
cargo build --locked --release --target x86_64-pc-windows-gnu
```

Without `x86_64-w64-mingw32-windres` or `llvm-rc`, the manifest is not embedded during cross-compilation and `build.rs` prints a warning. With a resource tool (for example llvm-mingw in `PATH`), the manifest is compiled and a full build can produce the `.exe`. Unit tests need a Windows host (or Wine); they run in CI on `windows-2022`.

---

## Project layout

```text
fps-booster/
├── .github/
│   ├── dependabot.yml        # Weekly Cargo and GitHub Actions updates
│   ├── ISSUE_TEMPLATE/       # Bug report, feature request, protected game forms
│   ├── pull_request_template.md
│   └── workflows/
│       ├── ci.yml            # fmt, clippy, tests, build, no-network check, cargo audit
│       └── windows-release.yml  # MSVC build, checksum, provenance, Release
├── assets/
│   ├── app.manifest          # UAC requireAdministrator, DPI, Windows 10/11
│   ├── app.ico               # Multi-size application icon (16, 32, 48, 256)
│   ├── app.rc                # RT_MANIFEST, ICON and VERSIONINFO resources
│   ├── icon_64.rgba          # Raw 64x64 RGBA for the window icon and header logo
│   └── icon_256.png          # Icon preview used in the README
├── src/
│   ├── main.rs               # eframe entry point, single instance, window icon
│   ├── settings.rs           # Remembered target, options and Auto-boost
│   ├── storage.rs            # Known folder, atomic writes, bounded reads, link refusal
│   ├── i18n/                 # Language enum, keys (+ ALL lists), preference file, 5 tables
│   │   └── mod.rs, keys.rs, en_ui.rs, en_msg.rs, fr_ui.rs, fr_msg.rs,
│   │       es_ui.rs, es_msg.rs, de_ui.rs, de_msg.rs, pt_ui.rs, pt_msg.rs
│   ├── ui/
│   │   ├── mod.rs            # eframe::App implementation and panels
│   │   ├── app.rs            # State, recovery, Auto-boost, orchestration
│   │   ├── cards.rs          # Header, recovery banner, target game, readiness score
│   │   ├── options.rs        # Presets, options and Auto-boost
│   │   ├── controls.rs       # Action button, active chips, report and log
│   │   ├── model.rs          # Neutral outcomes, report/recovery rendering, formatting
│   │   ├── style.rs          # Styles and visual components
│   │   └── worker.rs         # Worker thread (write-ahead session, priority, power, RAM)
│   └── optimizer/
│       ├── mod.rs            # Localized typed errors, RAII, Win32 conversions
│       ├── diagnostic.rs     # Readiness score (pure scoring functions + tests)
│       ├── process.rs        # Processes, priority classes, image check, anti-cheat
│       ├── power.rs          # Power plans, saved original GUID
│       ├── memory.rs         # Working set reduction and available memory before/after
│       └── session.rs        # Versioned session log, atomic storage, quarantine
├── build.rs                  # UAC manifest, icon and version resources integration
├── tools/
│   └── make_icon.py          # Generates the icon files (no third-party library)
├── Cargo.toml / Cargo.lock   # Dependencies locked (Rust 1.95)
├── CHANGELOG.md              # Version history
├── SECURITY.md               # Private vulnerability reporting, API audit card
├── PRIVACY.md                # No data collection, list of local files
├── CONTRIBUTING.md           # Build, checks, i18n rules
├── LICENSE                   # MIT
├── README.md                 # English
├── README.fr.md              # Français
├── README.es.md              # Español
├── README.de.md              # Deutsch
└── README.pt.md              # Português
```

## Changelog and license

- [CHANGELOG.md](CHANGELOG.md) lists the changes in v0.1.0, v1.3.1, v1.3.0, v1.2.0, v1.1.0 and v1.0.0.
- Security issues: see [SECURITY.md](SECURITY.md). Do not open a public issue for a vulnerability.
- Contributions: see [CONTRIBUTING.md](CONTRIBUTING.md).
- License: [MIT](LICENSE).
