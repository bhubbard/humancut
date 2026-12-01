# Security Policy

## Local-first design

`humancut` runs **100% locally** on your machine. It makes zero network requests, collects no telemetry, and never sends your drafts, HTML files, or configuration to any external service.

## Supported versions

| Version | Supported |
|---|---|
| `1.1.x` | Yes |
| `1.0.x` | Security fixes only |
| `< 1.0` | No |

## Reporting a vulnerability

If you discover a security issue (for example, a regex denial-of-service vector, path traversal in directory walking or `--fix`, or an issue in generated skill/SARIF output):

1. **Do not** open a public GitHub issue with exploit details.
2. Use GitHub's private vulnerability reporting on the repository (`Security` -> `Advisories` -> `Report a vulnerability`), or contact the maintainer directly via GitHub (`@bhubbard`).
3. Include steps to reproduce, the affected version, and any suggested fix.

We will acknowledge reports within 72 hours and coordinate a fix and release.
