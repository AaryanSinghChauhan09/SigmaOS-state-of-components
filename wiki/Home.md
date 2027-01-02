# SigmaOS-state-of-components

Fleet health & parity-gap dashboard — registry status, publish backlog, drift, actionable planned, dangling consolidations

**Status:** Beta · stability `beta` · rust · GPL-3.0-or-later

## Component Contract

- **Provides:** `sigmaos-state-of-components`
- **Depends on:** none declared
- **Test evidence:** `5 tests green; e2e on live registry verified (4375 components, 10 pending publish, 0 drift)`
- **Next milestone:** local-root checkout detection, --gh live fetch, per-family breakdown, CI integration

## Modules

- `model`
- `report`

## Overview

Fleet health & parity-gap dashboard for SigmaOS — reads a
`COMPONENTS.toml` registry plus a published-repo list and reports
exactly what needs doing next: publish backlog, registry drift,
actionable planned components, archived entries, and dangling
consolidations.

- **Category:** Utilities
- **Engine:** state_of
- **Language:** Rust
- **License:** GPL-3.0-or-later
- **Provides:** `sigmaos-state-of-components`

## What it reports

- **Status histogram** — counts per registry status
- **Publish backlog** — implemented components missing from GitHub
- **Registry drift** — published on GitHub but still marked `planned`
- **Actionable planned** — planned components with substantive
  (non-auto-generated) descriptions
- **Archived/consolidated** — count + entries
- **Dangling consolidations** — `consolidated_into` targets that are
  themselves unpublished

Offline-first: no network or `gh` calls. Supply the published list as
a file.

## Scope note

`SigmaOS-doctor` (published) checks **host** system health (boot,
display, network, audio, disk). This component checks **fleet**
registry health — which components exist, which are implemented vs
published vs consolidated. Different data, different purpose.

## Build & Test

```sh
cargo build
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --all -- --check
```

## Usage

```sh
# Refresh the published list first
gh repo list AaryanSinghChauhan09 --limit 10000 --json name -q '.[].name' | sort > /tmp/published.txt

sigmaos_state_of_components report \
    --registry ~/sigmaos-work/SigmaOS-meta/COMPONENTS.toml \
    --published /tmp/published.txt

# Machine-readable
sigmaos_state_of_components report --registry ... --published ... --json | jq .
```

## License

GPL-3.0-or-later — see [LICENSE](../LICENSE).

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector & registry
- [SigmaOS-meta](https://github.com/AaryanSinghChauhan09/SigmaOS-meta) — fleet status & agent guide
- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — bootable images + installers

## Links

- [Repository](https://github.com/AaryanSinghChauhan09/SigmaOS-state-of-components)
- [README](../README.md) · [AGENTS](../AGENTS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [SigmaOS Fleet Registry](https://github.com/AaryanSinghChauhan09/SigmaOS)
- [SigmaOS Documentation](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki)
