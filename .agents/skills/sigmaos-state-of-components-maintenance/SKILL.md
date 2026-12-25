---
name: sigmaos-state-of-components-maintenance
description: Maintenance rules, current status, competitor gap analysis, and verification gates for SigmaOS-state-of-components.
---

# SigmaOS-state-of-components — Component Maintenance Skill

Use this skill whenever modifying `SigmaOS-state-of-components` code, tests, manifests, or documentation.

## 1. Component Identity

| Field | Value |
|-------|-------|
| **Name** | `SigmaOS-state-of-components` |
| **Kebab** | `state-of-components` |
| **Description** | Fleet health & parity-gap dashboard — registry status, publish backlog, drift, actionable planned, dangling consolidations |
| **Version** | 0.1.0 |
| **Kind** | component |
| **Category** | Utilities |
| **Language** | rust |
| **License** | GPL-3.0-or-later |
| **Tier** | Tier 2 |
| **Provides** | "sigmaos-state-of-components" |
| **Depends on** | "SigmaOS-system" |

## 2. Current Status

- **Working State:** Working — CLI verified end-to-end on the live fleet registry
- **Maturity:** Beta
- **Test Evidence:** 5 tests green (registry parse, missing-status default, report bucketing, dangling-consolidation detection, JSON shape); e2e on real `SigmaOS-meta/COMPONENTS.toml` + 4,023-repo published list: correctly reports 4,375 total / 33 implemented / 62 archived / 10 pending publish / 0 drift / 3 dangling consolidations; `--json` validates with `json.load`
- **Next Milestone:** `--local-root` checkout detection, `--gh` live fetch mode, per-family breakdown, CI integration (`make fleet-report`)
- **CI Workflows:** scaffold workflows present; candidate for `cargo test` matrix
- **Git State:** Local commit; GitHub repo creation pending (rate limit)

## 3. Rules & Guidelines

### 3.1 Non-Negotiable Directives (all SigmaOS repos)

- **SigmaOS Identity Only:** No upstream distro names, trademarks, or project references in shipped code, CLI output, comments, or UI strings. Internal skills and gap matrices may name competitors for benchmarking only.
- **No Demo, No Stub:** Every scaffold, `todo!()`, `unimplemented!()`, or dummy output must be real, tested, production-ready code before the work is considered done.
- **No Unsafe Code:** Rust crates enforce `#![forbid(unsafe_code)]` at the crate root. Exceptions only for kernel/driver/FFI crates with explicit, justified, reviewed `unsafe` blocks.
- **GPL-3.0-or-later:** All SigmaOS components carry `GPL-3.0-or-later`. Never introduce an incompatible license or strip license headers.
- **Zero Hardcoded Secrets:** No API keys, tokens, passwords, or private keys in source, configuration files, or logs. Use environment variables or `SigmaOS-secret-manager`.

### 3.2 Component-Specific Rules

### Component-Specific Rules
- Keep `COMPONENT.toml` truthful (`description`, `provides`, `depends_on`) and run `make verify` in `sigmaos-work/SigmaOS/` when `[contract]` fields change.
- Load the domain skill matching this component's area (see §7) and treat the gates in `STATUS.md` §4.1/§4.1a as the definition of done.
- On the Debian edition, prefer apt/dpkg semantics, `--dry-run`-first destructive ops, UEFI+BIOS coverage, and preseed parity; on the Arch track, pacman/libalpm equivalents.


### 3.3 Build & Test Commands

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo build
cargo test
```

## 4. Competitor Gap Analysis

Compare this component against open-source operating system equivalents. Never surface competitor names in shipped code or UI — use them only in internal skills, gap matrices, and wiki benchmarks.

| Competitor OS | Equivalent Feature | SigmaOS Status | Gap | Action |
|---------------|-------------------|----------------|-----|--------|
| GNU coreutils | CLI utilities | Multiple repos exist | `--json` output, deterministic exit codes | Add `--json` to all CLI tools |

## 5. Verification Gate (before any commit)

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo build
cargo test
```

For `[contract]` (`provides` / `depends_on`) changes, also run:
```sh
make verify   # in sigmaos-work/SigmaOS/
```

## 6. Fleet Sync Requirements

- Keep `COMPONENT.toml` truthful: `description` must not be a placeholder, `provides` and `depends_on` must be accurate.
- Keep `AGENTS.md` current — must reference this skill and build/test commands.
- Keep `tools-sigmaos.sh` functional (`info`, `test`, `build`, `check`, `status` commands).
- Keep `wiki/` free of `$comp` placeholders; sync to GitHub Wiki (`SigmaOS.wiki.git`).
- Keep `STATUS.md` dated and accurate.
- Run `make verify` in `sigmaos-work/SigmaOS/` when `[contract]` fields change.

## 7. How to Apply This Skill

AI agents must load this skill before modifying `SigmaOS-state-of-components`:

```
Load: ~/.agents/skills/sigmaos-universal-component-maintenance/SKILL.md
Load: ~/.agents/skills/sigmaos-engineering-principles-extended/SKILL.md
Load: .agents/skills/sigmaos-state-of-components-maintenance/SKILL.md
Load: skills/sigmaos-state-of-components-maintenance/SKILL.md   (alternate path)
```

For domain-specific rules (Debian packaging, kernel development, desktop GUI, network protocols, security/auth, storage/filesystem), also load the matching domain skill from `~/.agents/skills/`.
