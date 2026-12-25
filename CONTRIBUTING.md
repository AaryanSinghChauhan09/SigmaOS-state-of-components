# Contributing to SigmaOS-state-of-components

SigmaOS is a sovereign, modular operating system. This repository is one
component of the fleet; the connector registry lives in `SigmaOS-meta`.

## Rules

- GPL-3.0-or-later; SigmaOS identity only — no upstream distro/project names in shipped code, comments, or UI strings.
- No `unsafe` code; AAA-pattern deterministic tests; fail-fast errors; secure defaults.
- Single `main` branch; conventional commits (`feat:`, `fix:`, `docs:`, `refactor:`, `test:`, `chore:`).
- Keep `COMPONENT.toml` truthful (`provides`, `depends_on`, maturity fields).

## Verification before commit

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo build
cargo test
```
