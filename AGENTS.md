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
- Also load `.agents/skills/sigmaos-debian-mint-parity/SKILL.md`, `.agents/skills/sigmaos-testing-and-verification/SKILL.md`, and `.agents/skills/sigmaos-docs-wiki-and-security/SKILL.md`.
