# Security Policy

## Supported Versions

Security fixes target the latest released version of `nyx`.

## Reporting a Vulnerability

Please do not open a public issue for a vulnerability. Contact the maintainers privately through GitHub Security Advisories once the repository is public.

Include:

- Affected version or commit.
- Reproduction steps.
- Impact.
- Any relevant logs or terminal output.

## Scope

Security-sensitive areas include:

- Installer download and checksum verification.
- Release artifact integrity.
- Cache file handling.
- Parsing untrusted API responses.
- Terminal escape handling.

`nyx` does not execute model-provider responses as code.
