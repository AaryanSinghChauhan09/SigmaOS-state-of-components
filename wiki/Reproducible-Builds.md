# Reproducible builds — SOURCE_DATE_EPOCH & deterministic output

> **Component:** `sigmaos-state-of-components` | **Inspiration:** Debian Reproducible Builds, `SOURCE_DATE_EPOCH` | **Goal:** byte-identical output for deterministic package-verification fixtures

This page documents reproducible-build practices for `SigmaOS-state-of-components`, inspired by the Debian Reproducible Builds project while preserving SigmaOS identity.

## 1. Deterministic dates

Render all timestamps with `SOURCE_DATE_EPOCH`-aware date rendering so rebuilds at different wall-clock times produce identical output. Do not embed `System::now()` or local wall-clock time in generated artifacts.

## 2. Deterministic build profile

`Cargo.toml` uses a release profile optimized for determinism:

```toml
[profile.release]
opt-level = 3
lto = true
codegen-units = 1
```

## 3. Offline-first, credential-free

The tool takes the published list as an input file and makes no network or `gh` calls. Given the same `COMPONENTS.toml` and published list, the report output is deterministic — ideal for CI regression comparison and package-verification fixtures.

## 4. Verification

Rebuild from a clean checkout with `SOURCE_DATE_EPOCH` pinned and compare artifacts byte-for-byte against the reference build. Record results in [`Regression-matrix.md`](Regression-matrix.md).

## See also

- [Packaging](Packaging.md) — QA & `.deb` publishing
- [Testing](Testing.md) — verification gate
- [Regression-matrix](Regression-matrix.md) — regression results