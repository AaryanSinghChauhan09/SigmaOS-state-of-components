---
name: sigmaos-autopkgtest-verification
description: Isolated autopkgtest/piuparts/sbuild-inspired verification gate for SigmaOS-state-of-components (Rust), AAA + FIRST.
---

# SigmaOS-state-of-components — Autopkgtest-Style Verification Skill

Apply this skill before finalizing any code, config, or script change in `SigmaOS-state-of-components`, inspired by Debian `autopkgtest`, `piuparts`, and `sbuild` clean-room gates while preserving SigmaOS identity.

## 1. Test design standards (AAA + FIRST)

Structure every test with explicit **Arrange / Act / Assert** phases. Keep tests **Fast, Isolated, Repeatable, Self-validating, and Timely** (offline, no network, no `gh` calls).

- Test happy paths and negative/failure paths: malformed TOML, missing files, invalid CLI flags, permission errors, boundary values
- Never add `todo!()`, `unimplemented!()`, or placeholder assertions; every check executes real implementation code
- No `unsafe` code (`#![forbid(unsafe_code)]` at crate root)
- No hardcoded secrets; read credentials from environment variables or `SigmaOS-secret-manager`

## 2. Test categories (Debian-inspired)

| Category | Debian inspiration | SigmaOS equivalent |
|----------|-------------------|--------------------|
| Isolated unit tests | `autopkgtest` (package-level, isolated) | `tests/` + `#[cfg(test)]` modules in `src/` |
| Install/remove/purge lifecycle | `piuparts` (clean rootfs lifecycle) | CLI input-validation tests (missing/invalid files, flags) |
| Clean-room build | `sbuild`/`pbuilder` (chroot build) | Release profile: `opt-level=3`, `lto=true`, `codegen-units=1` |
| Regression watch | Debian point-release CI | `wiki/Regression-matrix.md` |

## 3. Mandatory verification gate

Run on the final tree before committing or reporting pass:

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo build
cargo test
```

When `[contract]` (`provides` / `depends_on`) fields change, also run:

```sh
make verify   # in sigmaos-work/SigmaOS/
```

## 4. Negative-path coverage (to extend)

- Malformed `COMPONENTS.toml` → `LoadError::Parse` with non-zero exit code
- Missing registry file → `LoadError::Io` with non-zero exit code
- Unknown subcommand → exit code 2 + usage
- Missing `--registry` → exit code 2 + usage

## 5. Current test evidence

- 5 tests green: registry parse, missing-status default, report bucketing, dangling-consolidation detection, JSON shape
- E2E on live `SigmaOS-meta/COMPONENTS.toml` + 4,023-repo published list: 4,375 total / 33 implemented / 62 archived / 10 pending publish / 0 drift / 3 dangling consolidations; `--json` validates

## SigmaOS identity

Shipped code, CLI output, comments, and UI strings carry SigmaOS identity only — no upstream distro names. Internal skills and gap matrices may name Debian `autopkgtest`/`piuparts`/`sbuild` for benchmarking only.

## See also

- `wiki/Testing.md`
- `wiki/Packaging.md`
- `wiki/Regression-matrix.md`
- `sigmaos-debian-mint-parity` skill
- `sigmaos-reproducible-builds` skill