# Testing — autopkgtest/piuparts/sbuild-inspired verification

> **Component:** `sigmaos-state-of-components` | **Inspiration:** Debian `autopkgtest`, `piuparts`, `sbuild` | **Standard:** AAA + FIRST

This page documents the testing and verification standard for `SigmaOS-state-of-components`, inspired by Debian's clean-room package QA while preserving SigmaOS identity.

## 1. Test design standards (AAA + FIRST)

Every test is structured with explicit **Arrange / Act / Assert** phases and kept **Fast, Isolated, Repeatable, Self-validating, and Timely** (offline, no network, no `gh` calls).

- Test happy paths and negative/failure paths: malformed TOML, missing files, invalid CLI flags, permission errors, boundary values
- Never add `todo!()`, `unimplemented!()`, or placeholder assertions; every check executes real implementation code
- No `unsafe` code (`#![forbid(unsafe_code)]` at crate root)
- No hardcoded secrets; read credentials from environment variables or `SigmaOS-secret-manager`

## 2. Verification gate (mandatory before commit)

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

## 3. Debian-style test categories

| Category | Debian inspiration | SigmaOS equivalent |
|----------|-------------------|--------------------|
| **Isolated unit tests** | `autopkgtest` (package-level, isolated) | `tests/` + `#[cfg(test)]` modules in `src/` |
| **Install/remove/purge** | `piuparts` (clean rootfs lifecycle) | CLI input-validation tests (missing/invalid files, flags) |
| **Clean-room build** | `sbuild`/`pbuilder` (chroot build) | Release profile: `opt-level=3`, `lto=true`, `codegen-units=1` |
| **Regression watch** | Debian point-release CI | [`Regression-matrix.md`](Regression-matrix.md) |

## 4. Current test evidence

- 5 tests green: registry parse, missing-status default, report bucketing, dangling-consolidation detection, JSON shape
- E2E on live `SigmaOS-meta/COMPONENTS.toml` + 4,023-repo published list: 4,375 total / 33 implemented / 62 archived / 10 pending publish / 0 drift / 3 dangling consolidations; `--json` validates

## 5. Negative-path coverage (to extend)

- Malformed `COMPONENTS.toml` → `LoadError::Parse` with non-zero exit code
- Missing registry file → `LoadError::Io` with non-zero exit code
- Unknown subcommand → exit code 2 + usage
- Missing `--registry` → exit code 2 + usage

## See also

- [Packaging](Packaging.md) — QA & `.deb` publishing
- [Regression-matrix](Regression-matrix.md) — regression results
- [Security](Security.md) — security hygiene