# SigmaOS-state-of-components — Regression Matrix

Regression watch results for Debian point-release compatibility testing.

## Purpose

Track `SigmaOS-state-of-components` output compatibility with Debian reference behavior across Debian point releases. Results are recorded here after each CI run.

## Test matrix

| Debian point release | Flags tested | Byte-identical | Status | CI run | Notes |
|----------------------|--------------|----------------|--------|--------|-------|
| trixie 13.1 | default options | pending | — | — | baseline text + JSON renderers |
| trixie 13.2 | `-h`, `--help`, `--json` | pending | — | — | help + machine-readable output |
| trixie 13.3 | missing `--registry`, invalid flags | pending | — | — | fail-fast exit codes |
| trixie 13.4 | malformed TOML, missing published file | pending | — | — | `LoadError::Io` / `LoadError::Parse` |
| trixie 13.5 | `SOURCE_DATE_EPOCH` deterministic rebuild | pending | — | — | byte-identical artifacts |

## Validation categories

| Category | Description | Example input |
|----------|-------------|---------------|
| basic | Default behavior | `(no flags)` → usage, exit 0 |
| common | Commonly used options | `-h`, `--help`, `--json` |
| strict | Invalid flags / missing required args | unknown subcommand → exit 2 |
| robustness | Malformed TOML, missing files | `LoadError::Io` / `LoadError::Parse` → exit 2 |
| reproducible | `SOURCE_DATE_EPOCH` pinned rebuild | byte-identical output |

## How to record results

After each CI run against a Debian point release:

1. Run `cargo test` to verify differential behavior
2. Run `SigmaOS-state-of-components` against the Debian reference implementation and compare output byte-by-byte
3. Add a row to the Test Matrix above
4. Commit and push to `main`

## See also

- [Home](Home.md) — component overview
- [Testing](Testing.md) — verification gate
- [AGENTS.md](../AGENTS.md) — engineering rules
- [STATUS.md](../STATUS.md) — current state dashboard
