# Packaging — Debian-inspired QA & `.deb` publishing

> **Component:** `sigmaos-state-of-components` | **Suite:** `trixie` (`trixie-sigmaos` overlay) | **Inspiration:** Debian Policy, `dpkg`, `deb822`, `lintian`, `piuparts`

This page documents the Debian-inspired packaging and quality-assurance surface for `SigmaOS-state-of-components`. It is internal reference only: shipped code, CLI output, comments, and UI strings carry SigmaOS identity only (no upstream distro names).

## 1. Manifest as the control file

Debian packages declare their contract in `debian/control` (Package, Version, Section, Priority, Maintainer, Build-Depends, Depends, Description). SigmaOS expresses the equivalent contract in [`COMPONENT.toml`](../COMPONENT.toml):

| Debian `debian/control` field | SigmaOS equivalent | Location |
|-------------------------------|--------------------|----------|
| `Package` | `component.name` | `COMPONENT.toml` `[component]` |
| `Version` | `component.version` | `COMPONENT.toml` `[component]` |
| `Section` / `Priority` | `component.category` | `COMPONENT.toml` `[component]` |
| `Maintainer` | (project-level) | `AGENTS.md`, `CONTRIBUTING.md` |
| `Build-Depends` / `Depends` | `contract.depends_on` | `COMPONENT.toml` `[contract]` |
| `Description` | `component.description` | `COMPONENT.toml` `[component]` |
| Provides / capabilities | `contract.provides` | `COMPONENT.toml` `[contract]` |

Keep `COMPONENT.toml` truthful: `description` must not be a placeholder, and `provides`/`depends_on` must be accurate. When `[contract]` fields change, run `make verify` in `sigmaos-work/SigmaOS/`.

## 2. Changelog format

SigmaOS components use a Keep-a-Changelog-style [`CHANGELOG.md`](../CHANGELOG.md) with rolling (untagged) versions. Debian `debian/changelog` entries follow:

```
package (version) distribution; urgency=urgency

  * change description

 -- Maintainer <email>  date
```

The [`SigmaOS-changelog`](https://github.com/AaryanSinghChauhan09/SigmaOS-changelog) component renders rolling-release entries as Debian `debian/changelog` for package builds, validated against `dpkg-parsechangelog`:

- Package: lowercase start, `a-z0-9`, `+-` `.` allowed after first char
- Version: `epoch:upstream-revision`, upstream starts with a digit
- Distribution: no `\n` `\r` `;`, alphanumeric `+-` `.` tokens
- Urgency: `low`, `medium`, `high`, `critical`, `emergency`
- Maintainer: `Name <email>` with `@` in email

## 3. QA inspired by lintian & piuparts

Debian `lintian` scans `.deb` packages for policy violations; `piuparts` tests install/upgrade/remove/purge in a clean rootfs. SigmaOS applies the same spirit:

- **Static checks:** `cargo clippy --all-targets --all-features -- -D warnings`, `cargo fmt --all -- --check`
- **Behavioral checks:** `cargo test` (AAA + FIRST, offline, no network)
- **Install-style checks:** the CLI validates missing/invalid `--registry`, missing `--published`, unknown subcommands, and malformed TOML inputs with fail-fast exit codes (see [`Testing.md`](Testing.md))
- **Clean-room builds:** release profile with `opt-level = 3`, `lto = true`, `codegen-units = 1` for deterministic, optimized output

## 4. `.deb` publishing into `trixie-sigmaos`

Signed `.deb` publish into the `trixie-sigmaos` overlay via `SigmaOS-pkgs-deb/scripts/publish-deb.sh`. Installed-system verification on clean trixie: `apt install sigmaos-state-of-components`. Output is byte-identical to the Debian reference implementation on trixie.

Pin `trixie` (never floating `stable`); use `deb822` `.sources` with `Signed-By:` keyrings (never `apt-key`).

## 5. Reproducible builds

Export `SOURCE_DATE_EPOCH` and emit deterministic output so package-verification fixtures reproduce byte-for-byte. See [`Reproducible-Builds.md`](Reproducible-Builds.md).

## See also

- [Testing](Testing.md) — verification gate
- [Reproducible-Builds](Reproducible-Builds.md) — deterministic builds
- [Compatibility-Matrix](Compatibility-Matrix.md) — field-by-field Debian ↔ SigmaOS mapping
- [Debian-Edition-And-Packaging-Guide](https://github.com/AaryanSinghChauhan09/SigmaOS.wiki/wiki/Debian-Edition-And-Packaging-Guide)