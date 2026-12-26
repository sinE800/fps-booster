# Privacy

FPS Booster does not collect, store or send personal data. It has no account,
no telemetry, no analytics, no crash reporting and no update checker. The
application makes no network connections: the Windows dependency tree is
checked in CI for HTTP, TLS and socket crates.

## Files stored on your PC

Everything stays in `%LOCALAPPDATA%\FPSBooster` (found with the Windows
`SHGetKnownFolderPath` API). The files are small plain-text files:

| File | Content | When it exists |
| --- | --- | --- |
| `language.txt` | The two-letter interface language code (`en`, `fr`, `es`, `de`, `pt`). | After you choose a language. |
| `settings.txt` | Target game executable name, the three optimization checkboxes (CPU priority, power plan, RAM cleanup) and the Auto-boost flag. | After you change one of these preferences. |
| `session.txt` | Restore point: format version, target executable name, previous CPU priority class, whether the power plan was changed and the GUID of the original power plan. | While a boost is active or while a restore is pending. Written before each change, deleted after a complete restore. |
| `session.bad` or `session.bad.<timestamp>` | An unreadable, oversized or unsupported session log, kept aside instead of being deleted. | Only if the restore point cannot be read. |

The active boost state is kept in `session.txt`, never in `settings.txt`. The
files are not encrypted or signed. Editing `session.txt` can only request
actions the application already performs (allowed priority classes, power plan
switch) and grants no new rights.

## Clipboard

The **Copy report** button puts the summary of the last boost on the Windows
clipboard. Nothing is copied at any other time.

## Removal

Close FPS Booster (a normal exit restores the changes it made), then delete the
folder `%LOCALAPPDATA%\FPSBooster`. If a boost is still active, click
**RESTORE** first so that the original priority class and power plan are put
back. The portable executable stores nothing outside this folder and writes no
registry values.

## GitHub and downloads

The application does not contact any server. When you download a release from
this repository, GitHub may record standard download statistics; this happens
outside the application and is governed by GitHub's privacy statement.

## Security reports and issues

Do not include personal information in public issues. Remove game or account
names you do not want to share. To report a vulnerability, use the private
reporting channel described in [SECURITY.md](SECURITY.md).
