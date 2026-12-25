# Security Policy — SigmaOS-state-of-components

## Reporting

Report suspected vulnerabilities privately to the repository maintainers via
GitHub Security Advisories on `AaryanSinghChauhan09/SigmaOS-state-of-components`.
Do not open public issues for unpatched security bugs.

## Scope

This component is part of the SigmaOS fleet. Input parsing,
privilege boundaries, and persistence handling are in scope.

## Practices

- No hardcoded secrets; credentials via env vars or the SigmaOS secret manager.
- Secure defaults: append-only or hash-chained journal where feasible, least-privilege log files (0600/0640), atomic writes.
- `#![forbid(unsafe_code)]` enforced at crate root.
