---
name: sigmaos-debian-mint-parity
description: Debian trixie and Linux Mint parity rules for SigmaOS-state-of-components (system, Rust).
---

# SigmaOS-state-of-components — Debian & Linux Mint Parity Skill

Apply this skill when aligning `SigmaOS-state-of-components` (`CLI Utilities, Coreutils, Developer Tools & Libraries`) with Debian `trixie` and Linux Mint (`LMDE`/`Wilma`) engineering quality while preserving strict SigmaOS identity.

## 1. Domain Parity Benchmarks (Internal Reference Only)

- **Debian Benchmark:** Debian `coreutils` / `util-linux` / `debianutils` and GNU (`gitGNU`) `binutils`/`gcc`/`gdb`/`make`/`autotools` POSIX/SUSv4 flag, exit-code, and manpage discipline
- **Linux Mint Benchmark:** Linux Mint clear human-readable diagnostics, `--help`/`--json` consistency, and safe defaults
- **Contract:** `provides`: `sigmaos-state-of-components` · `depends_on`: none

## 2. Packaging, FHS & Identity Rules

- Stream large inputs with bounded memory, decouple `lib.rs` from `main.rs`, and test invalid flags/pipes.
- Follow Debian Policy / `usrmerge` FHS paths (`/usr/bin`, `/usr/lib`, `/etc/sigmaos`) and support `SOURCE_DATE_EPOCH` for reproducible builds.
- Use `deb822` `.sources` with `signed-by=` keyrings (never `apt-key`) and pin `trixie` (never floating `stable`).
- **SigmaOS Identity Only:** Never emit external distro or upstream project names in shipped code, CLI `--help`/`--version`, UI, `README.md`, `STATUS.md`, or `wiki/Home.md`.
- Keep `COMPONENT.toml` and `tools-sigmaos.sh` synchronized with `SigmaOS/COMPONENTS.toml`.

## 3. Changelog format (Debian `debian/changelog` inspired)

SigmaOS components use a Keep-a-Changelog-style `CHANGELOG.md` with rolling (untagged) versions. The [`SigmaOS-changelog`](https://github.com/AaryanSinghChauhan09/SigmaOS-changelog) component renders rolling-release entries as Debian `debian/changelog` for package builds, validated against `dpkg-parsechangelog`:

- Package: lowercase start, `a-z0-9`, `+-` `.` allowed after first char
- Version: `epoch:upstream-revision`, upstream starts with a digit
- Distribution: no `\n` `\r` `;`, alphanumeric `+-` `.` tokens
- Urgency: `low`, `medium`, `high`, `critical`, `emergency`
- Maintainer: `Name <email>` with `@` in email

## 4. Reproducible builds

Export `SOURCE_DATE_EPOCH` and emit deterministic output so package-verification fixtures reproduce byte-for-byte. Load the `sigmaos-reproducible-builds` skill for the full standard.

## 5. Verification style (autopkgtest / piuparts / sbuild inspired)

- Isolated unit tests: `tests/` + `#[cfg(test)]` modules in `src/` (AAA + FIRST, offline, no network)
- Install/remove/purge lifecycle: CLI input-validation tests (missing/invalid files, flags, malformed TOML)
- Clean-room build: release profile `opt-level = 3`, `lto = true`, `codegen-units = 1`
- Regression watch: run differential tests on every Debian point release in CI; record results in `wiki/Regression-matrix.md`

Load the `sigmaos-autopkgtest-verification` skill for the full verification gate.
