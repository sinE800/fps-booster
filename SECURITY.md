# Security Policy

## Reporting a vulnerability

Please do **not** open a public issue for a security problem.

Use GitHub's private vulnerability reporting:
[Security Advisories](https://github.com/sinE800/fps-booster/security/advisories/new)
(Security tab → Report a vulnerability).

Include the affected version, Windows build, steps to reproduce, impact and any
suggested fix. Replies are best effort, usually within a few days; there is no
guaranteed response time.

We will confirm the report when possible, work on a fix in private and
coordinate disclosure with you. We aim to publish a fix or mitigation within
90 days, and sooner when the risk is high. Public disclosure before a fix is
available is discouraged. Credit is given in the release notes if you want it.

## Supported versions

| Version | Supported |
| --- | --- |
| 0.1.x | Yes |
| Other versions | No |

Only the latest release receives security fixes.

## Scope and design

FPS Booster runs as administrator (UAC `requireAdministrator`). Its security
model relies on strict limits:

- **No anti-cheat bypass.** Access denials are reported, never forced. Known
  protected games and anti-cheat components are refused before any process is
  opened.
- **No `REALTIME_PRIORITY_CLASS`.** The software can only apply
  `HIGH_PRIORITY_CLASS` and restore Idle, Below normal, Normal or Above normal.
- **No process is closed, no registry key is changed, no kernel driver, no
  network access, no telemetry.**
- **Process identity check.** After `OpenProcess`, the executable name is
  checked with `QueryFullProcessImageNameW`; a reused PID is skipped.
- **Local state files.** `%LOCALAPPDATA%\FPSBooster\session.txt` (target name,
  previous priority class, original power plan GUID),
  `%LOCALAPPDATA%\FPSBooster\settings.txt` (target name, optimization
  checkboxes, Auto-boost flag) and `%LOCALAPPDATA%\FPSBooster\language.txt`
  (two-letter language code) are written atomically, refuse symbolic
  links/reparse points, and are not encrypted or signed. The folder is resolved
  with `SHGetKnownFolderPath(FOLDERID_LocalAppData)`; there is no `%TEMP%`
  fallback. Editing `session.txt` can only request actions the app already
  performs (allowed priority classes, power plan switch) and grants no new
  rights. See [PRIVACY.md](PRIVACY.md).
- **Release integrity.** Releases are built by GitHub Actions from a tagged
  commit with locked dependencies and a pinned toolchain. Each release provides
  `SHA256SUMS.txt` and a build provenance attestation:

  ```powershell
  gh attestation verify .\fps-booster-windows-x64.exe --repo sinE800/fps-booster
  ```

## Privilege audit (Win32 API calls)

The application runs elevated, so every Win32 call in `src/` is listed here.
An audit covers the application code only; the interface also uses eframe,
winit, glow and (for UI Automation) AccessKit and its Windows dependencies,
which are part of the locked dependency tree.

| Win32 API | File | Reason |
| --- | --- | --- |
| `CreateToolhelp32Snapshot` | `src/optimizer/process.rs` | Take a read-only snapshot of running processes. |
| `Process32FirstW`, `Process32NextW` | `src/optimizer/process.rs` | Enumerate processes in the snapshot (names, PIDs, priority class). |
| `OpenProcess` | `src/optimizer/process.rs`, `src/optimizer/memory.rs` | Open a handle to read or change the priority of the target game (with `PROCESS_SET_INFORMATION`/query rights) or to trim background processes (query/set working-set rights). |
| `QueryFullProcessImageNameW` | `src/optimizer/process.rs` | Read the executable path/name after opening a handle, to detect a reused PID. |
| `GetPriorityClass` | `src/optimizer/process.rs` | Read the original priority class for exact restore and the readiness score. |
| `SetPriorityClass` | `src/optimizer/process.rs` | Set `HIGH_PRIORITY_CLASS` on the target game; restore the saved class (`IDLE`, `BELOW_NORMAL`, `NORMAL` or `ABOVE_NORMAL` only). |
| `CloseHandle` | `src/optimizer/mod.rs` (`OwnedHandle`) | Release snapshot, process and mutex handles automatically when they go out of scope (RAII). |
| `EmptyWorkingSet` | `src/optimizer/memory.rs` | Reduce the working set of eligible background processes; no process is closed or suspended. |
| `GetProcessMemoryInfo` | `src/optimizer/memory.rs` | Measure working set before/after RAM cleanup and available memory reporting. |
| `PowerEnumerate` | `src/optimizer/power.rs` | List installed power plans to find High performance or Ultimate performance. |
| `PowerGetActiveScheme` | `src/optimizer/power.rs` | Read the active power plan before any change (restore point) and for the readiness score. |
| `PowerSetActiveScheme` | `src/optimizer/power.rs` | Activate the performance plan and restore the original plan GUID. |
| `GlobalMemoryStatusEx` | `src/optimizer/diagnostic.rs`, `src/optimizer/memory.rs` | Read total and available physical memory. |
| `GetLocalTime` | `src/ui/style.rs` | Timestamp the boost report. |
| `GetUserDefaultUILanguage` | `src/i18n/mod.rs` | Pick the default interface language. |
| `SHGetKnownFolderPath` | `src/storage.rs` | Resolve `%LOCALAPPDATA%\FPSBooster` without environment variables. |
| `CoTaskMemFree` | `src/storage.rs` | Free the path allocated by `SHGetKnownFolderPath`. |
| `MessageBoxW` | `src/main.rs` | Show an error dialog when the window cannot start or FPS Booster is already running. |
| `CreateMutexW` | `src/main.rs` | Named mutex `Local\FPSBooster.SingleInstance` to allow only one instance. |

The `Win32_System_Registry` feature in `Cargo.toml` is enabled only because the
power-plan APIs require the `HKEY` type. The application never opens, creates
or writes registry keys.

**Never done by the application code:**

- requesting or restoring `REALTIME_PRIORITY_CLASS`;
- terminating, suspending or closing a process (`TerminateProcess` and similar
  calls are not used);
- creating, writing or deleting registry values, services or scheduled tasks;
- bypassing an access denial, an anti-cheat protection or UAC;
- network communication: no HTTP, TLS or socket crate is present in the
  Windows dependency tree, and a CI step verifies it with `cargo tree`.

## Known limits (not vulnerabilities)

- The executable is not Authenticode-signed; SmartScreen may warn on first run.
  Verify the checksum and the attestation before running it.
- The main window exposes its controls to Windows UI Automation through the
  AccessKit feature of eframe. Screen-reader use (Narrator, NVDA) has not yet
  been verified in this release, and the theme is dark only. Please report
  accessibility gaps as issues.
- The software is not a kernel driver and does not modify the scheduler, GPU
  drivers, game files or protected processes.
- A session log left active after a crash keeps the performance power plan
  active until the next launch of FPS Booster; this is documented in the README.
- The local state files are plain text and can be read or edited by any process
  running as the same user or as administrator. They grant no privilege beyond
  what the application already does.
