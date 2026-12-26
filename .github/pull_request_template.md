## What changes

## Why

## Checklist

- [ ] `cargo fmt --all --check` passes
- [ ] `cargo clippy --locked --all-targets -- -D warnings` passes
- [ ] `cargo test --locked` passes
- [ ] No `REALTIME_PRIORITY_CLASS`, no anti-cheat bypass, no process closing, no registry change
- [ ] Every new priority or power change writes a restore point first (session log)
- [ ] Every new `unsafe` block has a `// SAFETY:` comment
- [ ] All user-visible text is in `src/i18n/` and present in the 5 languages
      (`en`/`fr`/`es`/`de`/`pt` tables, test counters `UiKey::ALL.len() == 123` and
      `MsgKey::ALL.len() == 100` updated)
- [ ] `CHANGELOG.md` updated under `Unreleased`
- [ ] `README.md` and the four translated READMEs updated if behavior, limits or
      commands change
- [ ] `PRIVACY.md` and `SECURITY.md` updated if local files or Win32 calls change
- [ ] No version bump in `Cargo.toml`
