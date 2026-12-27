# SigmaOS-state-of-components

> **Last Updated:** 2026-12-27 | **Component:** `sigmaos-state-of-components` | **Tier:** 2 | **Maturity:** Beta | **License:** GPL-3.0-or-later

Fleet health & parity-gap dashboard — registry status, publish backlog, drift, actionable planned, dangling consolidations.

`SigmaOS-state-of-components` is a SigmaOS component repository. It reads a `COMPONENTS.toml` registry plus a published-repo list and reports exactly what needs doing next: publish backlog, registry drift, actionable planned components, archived entries, and dangling consolidations.

It follows the fleet-wide engineering principles: single responsibility, fail-fast errors, secure defaults, AAA-tested code, and SigmaOS identity only. See `COMPONENT.toml` for the component contract and `STATUS.md` for the current implementation state.

## What it reports

| Report | What it shows |
|--------|---------------|
| **Status histogram** | Counts per registry status value (sorted keys). |
| **Publish backlog** | Implemented (or otherwise non-planned) components missing from GitHub. |
| **Registry drift** | Published on GitHub but registry still says `planned`/missing. |
| **Actionable planned** | Planned components with a substantive (non-auto-generated) description. |
| **Archived/consolidated** | Count + entries of archived components. |
| **Dangling consolidations** | `consolidated_into` targets that are themselves unpublished. |

Offline-first: no network or `gh` calls — supply the published list as a file (e.g. `gh repo list --limit 10000 --json name -q '.[].name' | sort > /tmp/published.txt`).

## Quick start

```sh
# Build
cargo build --release

# Run the verification gate (fmt, clippy, build, test)
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo build
cargo test

# Produce a fleet report
sigmaos-state-of-components report \
    --registry ~/sigmaos-work/SigmaOS-meta/COMPONENTS.toml \
    --published /tmp/published.txt

# Machine-readable output
sigmaos-state-of-components report --registry ... --published ... --json | jq .
```

## Component contract

See [`COMPONENT.toml`](../COMPONENT.toml) for the machine-readable contract (`provides`, `depends_on`, maturity). The wiki explains the contract but does not replace the manifest.

| Field | Value |
|-------|-------|
| Provides | `sigmaos-state-of-components` |
| Depends on | (none declared) |
| Language | Rust |
| License | GPL-3.0-or-later |
| Test evidence | 5 tests green; e2e on live registry verified |

## Debian / Mint track (stability & packaging)

Inspired by Debian stable (`trixie`) and Linux Mint engineering quality while preserving strict SigmaOS identity:

- Signed `.deb` publish into `trixie-sigmaos` overlay via `SigmaOS-pkgs-deb/scripts/publish-deb.sh`
- Installed-system verification on clean trixie: `apt install sigmaos-state-of-components`
- Output byte-identical to the Debian reference implementation on trixie
- Track Debian stable releases and backport safe semantics compatible with SigmaOS identity
- Maintain a compatibility matrix: every flag/option vs. Debian reference behavior
- Regression watch: run differential tests on every Debian point release in CI; record results in [`Regression-matrix.md`](Regression-matrix.md)

## Security

- No hardcoded secrets — environment variables or `SigmaOS-secret-manager` only
- `#![forbid(unsafe_code)]` enforced at crate root
- Secure defaults: least-privilege log files (0600/0640), atomic writes
- Report suspected vulnerabilities privately via GitHub Security Advisories

See [`Security.md`](Security.md) for full hygiene rules.

## Contributing

See [`CONTRIBUTING.md`](../CONTRIBUTING.md) and the [SigmaOS Contribution Guide](https://github.com/AaryanSinghChauhan09/SigmaOS.wiki/wiki/Contribution-Guide).

- Single `main` branch; feature branches only for work needing tests, merged after tests pass
- Conventional commits (`feat:`, `fix:`, `docs:`, `refactor:`, `test:`, `chore:`)
- Keep `COMPONENT.toml`, `README.md`, `tools-sigmaos.sh`, and `AGENTS.md` truthful and current
- Run the verification gate before every commit

## See also

- [Packaging](Packaging.md) — Debian-inspired packaging & QA
- [Testing](Testing.md) — autopkgtest/piuparts-inspired verification
- [Security](Security.md) — security & git hygiene
- [Reproducible-Builds](Reproducible-Builds.md) — SOURCE_DATE_EPOCH deterministic builds
- [Compatibility-Matrix](Compatibility-Matrix.md) — Debian field ↔ SigmaOS equivalents
- [Regression-matrix](Regression-matrix.md) — Debian point-release regression results
- [SigmaOS connector](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet registry and hub
- [SigmaOS-meta](https://github.com/AaryanSinghChauhan09/SigmaOS-meta) — fleet status & agent guide
- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — bootable images + installers
