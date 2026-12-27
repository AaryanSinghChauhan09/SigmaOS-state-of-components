# AGENTS.md — SigmaOS-state-of-components

## Build & Test

```sh
cargo build
cargo test
cargo clippy --all-targets --all-features -- -D warnings
cargo fmt --all -- --check
```

## Rules

- No unsafe code (`#![forbid(unsafe_code)]`).
- No hardcoded secrets — env vars or secret manager only.
- GPL-3.0-or-later. SigmaOS identity only; no upstream project names in shipped code, comments, or UI strings.
- AAA tests. Single `main` branch; feature branches only for work needing tests.
- NO DEMO & NO STUB — real working code only.
- Component manifest: `COMPONENT.toml`. Interconnect: `tools-sigmaos.sh`.

## Repository Skill

- Read `.agents/skills/sigmaos-state-of-components-maintenance/SKILL.md` before changing code, tests, manifests, or documentation.
- Also load `~/.agents/skills/sigmaos-universal-component-maintenance/SKILL.md` and `~/.agents/skills/sigmaos-engineering-principles-extended/SKILL.md`.
- Also load `~/.agents/skills/sigmaos-fleet-and-wiki-sync/SKILL.md` for domain rules.
- Also load `.agents/skills/sigmaos-debian-mint-parity/SKILL.md`, `.agents/skills/sigmaos-testing-and-verification/SKILL.md`, `.agents/skills/sigmaos-docs-wiki-and-security/SKILL.md`, `.agents/skills/sigmaos-reproducible-builds/SKILL.md`, and `.agents/skills/sigmaos-autopkgtest-verification/SKILL.md`.

## Debian / Mint Track (Stability & Packaging)

- [ ] Signed .deb publish into trixie-sigmaos via SigmaOS-pkgs-deb/scripts/publish-deb.sh
- [ ] Installed-system verification on clean trixie: apt install sigmaos-state-of-components
- [ ] Output byte-identical to Debian reference implementation on trixie

Maintenance & R&D (Debian-like stability):

- Track Debian stable releases and backport safe semantics compatible with SigmaOS identity.
- Maintain a compatibility matrix: every flag/option vs. Debian reference behavior.
- Regression watch: run differential tests on every Debian point release in CI; record results in wiki/Regression-matrix.md.
