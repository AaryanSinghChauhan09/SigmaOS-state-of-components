# Security — Debian security-team-inspired hygiene

> **Component:** `sigmaos-state-of-components` | **Inspiration:** Debian Security Team, `debsums`, GPG-signed archives | **License:** GPL-3.0-or-later

This page documents security and git hygiene for `SigmaOS-state-of-components`, inspired by Debian security-team practices while preserving SigmaOS identity.

## 1. Reporting

Report suspected vulnerabilities privately to the repository maintainers via GitHub Security Advisories on `AaryanSinghChauhan09/SigmaOS-state-of-components`. Do not open public issues for unpatched security bugs.

## 2. Scope

Input parsing, privilege boundaries, and persistence handling are in scope. This component is offline-first (no network, no `gh` calls), which reduces the remote attack surface.

## 3. Practices

- **Zero hardcoded secrets:** never commit API keys, tokens, passwords, or private endpoints; read from environment variables or `SigmaOS-secret-manager`
- **No `unsafe` code:** `#![forbid(unsafe_code)]` enforced at crate root
- **Fail-fast errors:** invalid inputs return non-zero exit codes with clear messages; no silent fallbacks
- **Secure defaults:** least-privilege log files (0600/0640), atomic writes, append-only or hash-chained journals where feasible
- **Single `main` branch:** feature branches only for work needing tests, merged after tests pass; rolling-release model (no stale tags/releases)
- **Origin-leak audit:** `README.md`, `STATUS.md`, and `wiki/Home.md` contain SigmaOS-native descriptions only; no upstream distro names in shipped code, comments, or UI strings (internal skills and gap matrices may name competitors for benchmarking only)

## 4. GPG signing (Debian archive model)

Signed `.deb` publish into the `trixie-sigmaos` overlay uses GPG-signed `InRelease`/`Release` files (never `apt-key`; `deb822` `.sources` with `Signed-By:` keyrings). Signed publishes are pending maintainer GPG key custody.

## 5. Verification before commit

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo build
cargo test
```

## See also

- [CONTRIBUTING.md](../CONTRIBUTING.md)
- [SECURITY.md](../SECURITY.md)
- [Security-and-Encryption](https://github.com/AaryanSinghChauhan09/SigmaOS.wiki/wiki/Security-and-Encryption)