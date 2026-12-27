# Compatibility matrix — Debian field ↔ SigmaOS equivalent

> **Component:** `sigmaos-state-of-components` | **Reference:** Debian `debian/changelog` / `dpkg-parsechangelog` acceptance | **Purpose:** internal compatibility matrix with validation edge cases

This matrix maps Debian changelog/package fields to their SigmaOS equivalents and records validation edge cases. Internal reference only — shipped code and UI strings carry SigmaOS identity.

## 1. Field mapping

| Debian field | SigmaOS equivalent | Location | Notes |
|--------------|-------------------|----------|-------|
| `Package` | `component.name` | `COMPONENT.toml` `[component]` | lowercase start; `a-z0-9`, `+-` `.` allowed after first char |
| `Version` | `component.version` | `COMPONENT.toml` `[component]` | `epoch:upstream-revision`; upstream starts with a digit |
| `Distribution` | (suite pin) | `trixie`, never floating `stable` | no `\n` `\r` `;`; alphanumeric `+-` `.` tokens |
| `Urgency` | (release urgency) | internal | `low`, `medium`, `high`, `critical`, `emergency` |
| `Maintainer` | (project-level) | `AGENTS.md`, `CONTRIBUTING.md` | `Name <email>` with `@` in email |
| `Build-Depends` / `Depends` | `contract.depends_on` | `COMPONENT.toml` `[contract]` | must resolve to checked-out component dirs |
| `Provides` | `contract.provides` | `COMPONENT.toml` `[contract]` | capabilities provided by the component |
| `Description` | `component.description` | `COMPONENT.toml` `[component]` | must not be a placeholder |

## 2. Validation edge cases (enforced by `render_debian_changelog` in SigmaOS-changelog)

- **Package:** must start lowercase; only `a-z0-9` plus `+-` `.` after the first char
- **Version:** `epoch:upstream-revision` form; the upstream part must start with a digit
- **Distribution:** reject `\n`, `\r`, `;`; tokens must be alphanumeric `+-` `.`
- **Urgency:** one of `low`, `medium`, `high`, `critical`, `emergency`
- **Maintainer:** `Name <email>` form; email must contain `@`

## 3. Regression watch

Run `render-debian` output through `dpkg-parsechangelog` on every Debian point release in CI; record results in [`Regression-matrix.md`](Regression-matrix.md).

## See also

- [Packaging](Packaging.md) — QA & `.deb` publishing
- [Regression-matrix](Regression-matrix.md) — regression results