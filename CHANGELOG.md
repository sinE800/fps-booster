# Changelog

All notable changes to FPS Booster are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/)
and this project adheres to [Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.1.0] - 2026-12-25

Experience and identity pass after a 50-expert review (5 teams of 10: product,
UX/accessibility, engineering, trust/release, brand/community).

### Highlights

- **Pick once.** Target game, options and Auto-boost are saved locally and
  restored at the next launch.
- **See the plan.** The Optimizations card lists what will change before the
  click, and the action bar shows the projected deterministic score gain.
- **A clearer identity.** App icon (Explorer, taskbar, window), header logo, arc
  score gauge, WCAG AA contrast on BOOST/RESTORE, always-visible action bar,
  Ctrl+B / Ctrl+R / F5 shortcuts and AccessKit exposure to UI Automation.

### Added

- `settings.txt` preferences in `%LOCALAPPDATA%\FPSBooster`: target game, option
  checkboxes and Auto-boost; 1 KiB bounded read, atomic write through
  `storage`, validated target name, defaults for an unsupported version or
  invalid values; save failures are logged as warnings.
- "What will change" plan preview in the Optimizations card (CPU priority,
  power plan, RAM cleanup) with localized rows.
- Deterministic score projection in the action bar: +15 for CPU priority, +20
  for the power plan; memory and process points are never projected;
  `projected_gain` and `projected_score` with unit tests.
- Sticky bottom action bar (button, hints, active chips) so BOOST/RESTORE stay
  visible while scrolling; tooltips on the buttons; disabled-BOOST hover
  explanations; shortcut hints.
- Keyboard shortcuts: Ctrl+B (boost), Ctrl+R (restore), F5 (refresh); ignored
  while a text field has focus or an operation is running.
- Application icon: `assets/app.ico` (16/32/48/256) embedded as an `ICON`
  resource with a `VERSIONINFO` block (company, product, version, MIT); window
  icon from `assets/icon_64.rgba`; header logo; `tools/make_icon.py` generates
  the icon files without third-party libraries.
- Arc gauge for the readiness score; the numeric score stays a real label for
  accessibility.
- AccessKit enabled for eframe: the main window exposes its controls to Windows
  UI Automation (not yet verified with Narrator or NVDA).
- `PRIVACY.md`, issue templates (bug, feature, protected game) and a pull
  request template; README "Why another game booster?", "Trust & verification"
  and an honest dated comparison; `SECURITY.md` privilege audit card of the
  Win32 calls and what is never called.
- CI: verify that the Windows dependency tree contains no HTTP/TLS/socket crate;
  the security audit ignores three unmaintained advisories for Linux-only
  AccessKit dependencies (`RUSTSEC-2026-0370`, `RUSTSEC-2026-0371`,
  `RUSTSEC-2026-0372`, not compiled on Windows).

### Changed

- BOOST and RESTORE colors darkened (`#15803D` / `#B45309`): white text
  contrast is about 5:1 (WCAG AA).
- Refresh tooltip mentions F5.
- Version 0.1.0 in `Cargo.toml`, `Cargo.lock`, manifest `0.1.0.0` and
  `VERSIONINFO`; `Cargo.lock` adds the AccessKit adapter crates for the enabled
  feature.
- README (English and four translations): v0.1.0 features, preferences, plan
  preview, shortcuts, accessibility, local files, project layout and CI.

### Documentation

- `CONTRIBUTING.md`: i18n key counts (123 UI / 100 messages), icon generation,
  settings file, CI network check and elevated smoke checklist (icon, gauge,
  sticky bar, remembered preferences, plan preview, shortcuts, screen reader).
- `README.fr.md`, `README.es.md`, `README.de.md`, `README.pt.md` aligned with the
  English README.

## [1.3.1] - 2026-12-24

Follow-up of a second expert review: single-instance guard, background sentinel
polling, safer restore point, release hardening and documentation fixes.

### Fixed

- Refuse a second instance with a named mutex (`Local\FPSBooster.SingleInstance`):
  a second window no longer restores the optimizations of the running instance.
- Show a Windows error dialog when the window cannot start (for example OpenGL
  unavailable) or when FPS Booster is already running, instead of exiting silently.
- Read the original CPU priority class before the change and save it in the first
  session log write. A crash right after the priority change can no longer restore
  `NORMAL_PRIORITY_CLASS` instead of the real class.
- Report processes already at real-time priority as “already at real-time priority”
  instead of “already at high priority”.
- Return “no process found” instead of a misleading “access denied” when every
  matching PID was reused by another process.
- Read process image paths up to 32,768 characters (extended paths) instead of 1,024.
- Refuse reserved Windows characters (`: * ? " < > |`) in process names.
- Local storage: open files with `FILE_FLAG_OPEN_REPARSE_POINT`, check the opened
  handle and re-check the target and folder just before renaming; session removal
  and quarantine now go through the same link checks (`remove_file_safe`,
  `rename_safe`).
- Sentinel polling runs in a short background thread (process list, score,
  diagnostic): no Win32 process or power calls on the UI thread every 1.2 s.
  Results collected for an old target or language are discarded.
- Closing the window requests worker cancellation and waits at most 3 seconds
  instead of blocking on a running RAM cleanup.

### Changed

- Game drop-down shows the executable name once (“cs2.exe — (2 processes)”).
- Header wraps under 900 px: badges move to their own row and the subtitle wraps.
- Disabled BOOST button uses a lighter text color for better contrast.
- Access-denied messages lead with “protected process (or higher privileges)” since
  the application already runs as administrator.
- French name of the Windows Balanced plan: “Équilibré” (was “Usage normal”).
- Portuguese message table uses European Portuguese consistently (“registo”,
  “guardado”).
- Manifest identity version is 1.3.1.0, aligned with the application version.

### CI and release

- Release workflow: manual dispatch is rejected outside `main`; the release
  existence check also applies to tag pushes; release notes are extracted from the
  matching `CHANGELOG.md` section instead of hard-coded text.
- CI: weekly schedule for the security audit, `checks: write` and `issues: write`
  for the audit job, concurrency group and job timeouts; the Windows job is skipped
  on scheduled runs.
- Dependabot groups Cargo and GitHub Actions updates.

### Documentation

- README (English and translations): report wording matches the code (result row
  only when nothing was applied; a language change affects the next copy);
  reproducibility note (verify with the published SHA-256 and the provenance
  attestation); release rules; CI description.
- `README.fr.md`: “Rapport de session quantifié”, “Processus système critiques”,
  “Équilibré”.
- `README.de.md`: English documentation link fixed.
- `SECURITY.md`: reply timing is best effort.
- `CONTRIBUTING.md`: language rules and manual elevated smoke checklist.

## [1.3.0] - 2026-12-24

Hardening, honest reporting and project quality pass after a 20-expert review
(Windows internals, Rust security, UX/accessibility/i18n, QA/release/docs).

### Security

- Verify the executable name with `QueryFullProcessImageNameW` after
  `OpenProcess`, so a reused PID cannot make FPS Booster modify another process.
- Refuse known protected games (Vanguard, Easy Anti-Cheat) before opening any
  process; add `eaanticheat.gameservicelauncher.exe`,
  `eaanticheat.gameserviceelevated.exe` and `start_protected_game.exe` to the
  anti-cheat component list.
- Write `session.txt` and `language.txt` atomically (temporary file in the same
  folder, `sync_all`, rename), refuse symbolic links and reparse points for the
  folder and the file, and bound reads (4 KiB for the session log, 16 bytes for
  the language file).
- Resolve `%LOCALAPPDATA%` with `SHGetKnownFolderPath(FOLDERID_LocalAppData)`;
  remove the `%TEMP%` fallback.
- Limit process names to 260 characters, reject names ending with a dot, and
  recognize Win32 errors only when they carry the `HRESULT_FROM_WIN32` prefix.
- CI: pin GitHub Actions by commit SHA, restrict `GITHUB_TOKEN` permissions,
  disable persisted checkout credentials, use `--locked` and Rust 1.95.0,
  run `cargo audit`, and attest build provenance for release assets.
- Add `[lints.rust] unsafe_op_in_unsafe_fn = "deny"` and
  `[lints.clippy] undocumented_unsafe_blocks = "warn"`.

### Recovery and restore

- Save the original CPU priority class (`IDLE`, `BELOW_NORMAL`, `NORMAL`,
  `ABOVE_NORMAL`) in the session log and restore it instead of always forcing
  `NORMAL_PRIORITY_CLASS`. `HIGH_PRIORITY_CLASS` and `REALTIME_PRIORITY_CLASS`
  are never restored from the log.
- Never downgrade a process already at High or Real-time priority.
- Session log format version 2, with backward-compatible reading of version 1.
- Write-ahead session log: the target and the original power plan are saved
  before each change; if the log cannot be written, the optimization is
  skipped. A failed step clears its entry.
- The active power plan must be readable before switching; there is no boost
  without a restore point. If the performance plan is already active, no
  change is made, nothing is counted and no state is owned.
- Unreadable, oversized or unsupported-version session logs are renamed
  `session.bad` (or `session.bad.<timestamp>`) instead of being deleted, and a
  warning banner is shown.
- A persistent access denial during RESTORE no longer blocks the interface:
  the target is released and a warning explains that the process keeps its
  current priority until it closes.
- Log failures to save the session or the language preference instead of
  ignoring them.

### Memory cleanup

- Rename the reported figure to trimmed working set and label it as an
  estimate. Report available physical memory before → after
  (`GlobalMemoryStatusEx`) in the log and the report.
- Skip processes under 64 MiB of working set and exclude interactive shells
  (`explorer.exe`, `StartMenuExperienceHost.exe`, `ShellExperienceHost.exe`,
  `SearchHost.exe`, `ApplicationFrameHost.exe`).

### Interface

- Language switch now updates the last boost report, the active-state chips and
  the recovery banner: outcomes and recovery results are stored as neutral data
  and localized when rendered. Log entries stay as recorded.
- Add **No target** to clear the game selection.
- Distinguish “no processes detected” from “no match” and show process-list
  errors inside the target card.
- Recovery banner uses a warning title and color for partial recovery or an
  invalid session log.
- Memory unit (`GiB` / `Gio`), percent spacing and date format follow the
  selected language.
- Singular/plural forms for process counts and denied-process notes in all
  five languages; remove the concatenated German “Prozess(e)” wording.
- Reword the subtitle and tips to “readiness points” so they cannot be read as
  FPS gains; reword memory cleanup as a working-set reduction estimate.
- Report 1.0: “Last boost report”, **Show report** button after hiding,
  language-aware timestamp, no report for RESTORE.
- Accessibility: informational text at 13 px or more; gray disabled BOOST
  button; document accessibility limits (egui, no UI Automation, dark only).
- Don't claim a CPU or power success when nothing was changed; the log shows
  the priority class before → after.

### Project and documentation

- Add MIT `LICENSE`, `license` and `repository` metadata in `Cargo.toml`.
- Commit `Cargo.lock`; add `.github/workflows/ci.yml` (fmt, clippy `-D
  warnings`, tests, release build, `cargo audit`) and weekly Dependabot.
- Add unit tests: score thresholds and tip ordering, session parse/serialize
  and load states, atomic storage, process name validation, priority classes,
  anti-cheat refusal before any Win32 call, power plan names, completeness and
  placeholders of the 5 language tables, localized report and recovery text.
- Release workflow reads the version from `Cargo.toml`, refuses mismatched
  tags and duplicate manual dispatches, and publishes an English release body.
- README rewritten around usage, verification commands, honest limits and
  accessibility; history moved to this changelog; README translated into
  French, Spanish, German and Portuguese.
- Add `SECURITY.md`, `CONTRIBUTING.md` and `.github/dependabot.yml`.

## [1.2.0] - 2026-12-23

### Added

- Interface, logs, errors, readiness tips, power plan names, session report
  and copied report in five languages: English, French, Spanish, German and
  Portuguese.
- Language selector in the header; immediate update; choice saved in
  `%LOCALAPPDATA%\FPSBooster\language.txt`.
- Automatic detection of the Windows display language with English fallback.
- English README with translated READMEs for the four other languages and an
  English repository description.

## [1.1.0] - 2026-12-23

### Added

- Readiness score out of 100 on five measured criteria, with tips sorted by
  potential gain.
- Auto-boost (sentinel): boost when the target game starts, restore when it
  closes.
- Exact restore of the original power plan GUID.
- Recovery after a forced shutdown through `%LOCALAPPDATA%\FPSBooster\session.txt`.
- Session report with **Copy report**.
- Presets: Competitive, CPU + RAM, Power only, RAM only.
- Anti-cheat diagnostics for Vanguard and Easy Anti-Cheat.

## [1.0.0] - 2026-12-23

### Added

- Initial release: CPU priority (`HIGH_PRIORITY_CLASS` only), power plan
  switch, background working-set cleanup, egui interface, UAC manifest and
  MSVC release workflow producing a portable Windows x64 executable with a
  SHA-256 checksum.

[0.1.0]: https://github.com/sinE800/fps-booster/releases/tag/v0.1.0
[1.3.1]: https://github.com/sinE800/fps-booster/compare/v1.3.0...v1.3.1
[1.3.0]: https://github.com/sinE800/fps-booster/compare/v1.2.0...v1.3.0
[1.2.0]: https://github.com/sinE800/fps-booster/compare/v1.1.0...v1.2.0
[1.1.0]: https://github.com/sinE800/fps-booster/compare/v1.0.0...v1.1.0
[1.0.0]: https://github.com/sinE800/fps-booster/releases/tag/v1.0.0
