# SigmaOS-state-of-components — Development Plan

> **Last Updated:** 2027-01-02 · **Domain:** CLI Utilities, Coreutils, Developer Tools & Libraries · **Maturity:** `Beta`

## 1. Current State & Contract

- **Description:** Fleet health & parity-gap dashboard — registry status, publish backlog, drift, actionable planned, dangling consolidations
- **Language / Scope:** `Rust` (4 source files, 506 non-empty LOC, 0 test files)
- **Provides:** `sigmaos-state-of-components`
- **Depends On:** None declared
- **Test Evidence:** 5 tests green; e2e on live registry verified (4375 components, 10 pending publish, 0 drift)

## 2. Open-Source OS Parity Benchmarks

External distributions are referenced strictly as engineering benchmarks; shipped `SigmaOS-state-of-components` code and docs remain 100% SigmaOS-branded (`GPL-3.0-or-later`).

- **Fleet Domain Benchmarks:** GNU/BSD coreutils, ripgrep/fd (zero-alloc streaming), git/Jujutsu, cargo-nextest, POSIX/SUSv4.
- **Debian / Stable Baseline:** Debian `coreutils` / `util-linux` / `debianutils` and GNU (`gitGNU`) `binutils`/`gcc`/`gdb`/`make`/`autotools` POSIX/SUSv4 flag, exit-code, and manpage discipline
- **Cross-Distro Inspiration:** Linux Mint clear human-readable diagnostics, `--help`/`--json` consistency, and safe defaults
- **Domain Engineering Rule:** Stream large inputs with bounded memory, decouple `lib.rs` from `main.rs`, and test invalid flags/pipes.

## 3. Phased Development Roadmap

### Phase 1 — Active Milestone
- local-root checkout detection, --gh live fetch, per-family breakdown, CI integration

### Phase 2 — Open-Source OS Parity & Hardening
- Ensure `tests/` CLI integration tests cover `--help`, invalid flags, and edge cases.
- Keep `README.md`, `STATUS.md`, and `wiki/` aligned with implemented flags only.

### Phase 3 — Fleet Integration & Release Readiness
- Keep `COMPONENT.toml` (`provides`/`depends_on`) and `tools-sigmaos.sh` synced with `SigmaOS/COMPONENTS.toml`.
- Maintain AAA + FIRST unit and `tests/` CLI integration tests (including deterministic failure-path tests).
- Sync `STATUS.md`, `CHANGELOG.md`, and `wiki/` to `origin/main` and `<repo>.wiki.git`.

## 4. Verification Gate

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo build
cargo test
```

## 5. See Also

- [Home](Home.md)
- [README](../README.md) · [STATUS](../STATUS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [Future Plan: Linux & BSD Parity](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki/Future-Plan-Linux-and-BSD-Parity)
- [Competitor Parity & Gap Matrix](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki/Competitor-Parity-And-Gap-Matrix)
