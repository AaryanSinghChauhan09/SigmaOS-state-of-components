---
name: sigmaos-reproducible-builds
description: Reproducible-build standard (SOURCE_DATE_EPOCH, deterministic output) for SigmaOS components, inspired by the Debian Reproducible Builds project.
---

# SigmaOS-state-of-components — Reproducible Builds Skill

Apply this skill when ensuring `SigmaOS-state-of-components` builds and rendered artifacts are deterministic and byte-identical across rebuilds, inspired by the Debian Reproducible Builds project while preserving SigmaOS identity.

## 1. Deterministic dates

Render all timestamps with `SOURCE_DATE_EPOCH`-aware date rendering. Do not embed `System::now()` or local wall-clock time in generated artifacts, changelogs, or reports. Given the same inputs and the same `SOURCE_DATE_EPOCH`, output must be byte-identical.

## 2. Deterministic build profile

`Cargo.toml` must use a release profile optimized for deterministic, optimized output:

```toml
[profile.release]
opt-level = 3
lto = true
codegen-units = 1
```

## 3. Offline-first, credential-free determinism

The tool takes the published list as an input file and makes no network or `gh` calls. Given the same `COMPONENTS.toml` and published list, the report output is deterministic — ideal for CI regression comparison and package-verification fixtures.

## 4. Verification

Rebuild from a clean checkout with `SOURCE_DATE_EPOCH` pinned and compare artifacts byte-for-byte against the reference build:

```sh
export SOURCE_DATE_EPOCH=1798387200
cargo build --release
# compare sha256 of artifacts against the reference build
```

Record results in `wiki/Regression-matrix.md` under the `reproducible` category.

## 5. SigmaOS identity

Never emit external distro names in shipped code, CLI output, or UI strings. Internal skills and gap matrices may name Debian Reproducible Builds for benchmarking only.

## See also

- `wiki/Reproducible-Builds.md`
- `wiki/Packaging.md`
- `wiki/Regression-matrix.md`
- `sigmaos-debian-mint-parity` skill