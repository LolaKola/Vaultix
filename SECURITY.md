# Security Policy

## Project status

Vaultix is under active development. Its security architecture and implementation are not yet
complete, and the project has not yet undergone an independent security audit.

**Do not use Vaultix to store real passwords, recovery codes, API keys, financial credentials,
or other sensitive production data until the security implementation has been completed and
independently reviewed.**

Features and cryptographic protections described in project plans or documentation must not be
assumed to exist in a released build unless they are implemented, tested, and documented as such.

## Supported versions

Security fixes are currently intended for the latest code on the `main` branch and the latest
published release, once releases are available.

Older development builds may not receive security updates.

## Reporting a vulnerability

Please do not disclose suspected vulnerabilities in public GitHub issues, pull requests,
discussions, or social media.

Use GitHub's **Private vulnerability reporting** feature for this repository, if it is enabled:

1. Open the repository on GitHub.
2. Select the **Security** tab.
3. Open **Advisories**.
4. Select **Report a vulnerability** and submit the report privately.

If private vulnerability reporting is unavailable, contact the repository owner through a
private channel and ask for a secure reporting method. Do not include exploit details in a
public issue while arranging contact.

Please include, where possible:

- A concise description of the vulnerability and its potential impact.
- The affected version, release tag, or commit.
- The affected component and relevant configuration.
- Reproduction steps or a proof of concept that does not access other people's data.
- Any suggested mitigation.

Do not attach real vault files, master passwords, recovery phrases, private keys, or personal data.
Use synthetic test data.

## What to report

Examples of in-scope security issues include:

- Authentication or vault-unlock bypasses.
- Unauthorized access to vault entries or data belonging to another user or process.
- Cryptographic misuse, nonce reuse, key derivation weaknesses, or plaintext disclosure.
- Sensitive data exposure through logs, crash reports, temporary files, or backups.
- Unsafe clipboard handling that exposes secrets beyond the intended lifetime.
- Path traversal, unsafe file access, or backup/restore vulnerabilities.
- Tauri IPC, command, capability, or WebView vulnerabilities affecting the application.
- Dependency or supply-chain vulnerabilities with a demonstrated impact on Vaultix.

Please avoid reports based only on generic scanner output without a demonstrated security impact.

## Response process

The maintainer will make a reasonable effort to:

1. Acknowledge a valid report.
2. Reproduce and assess the issue.
3. Determine affected versions and severity.
4. Prepare and verify a fix.
5. Coordinate disclosure with the reporter when practical.

No fixed response or resolution time is guaranteed while the project is maintained by a small development team.

Please allow time for investigation and coordinated remediation before making vulnerability details public.

## Scope and safe harbor

Security testing must be limited to systems and data you own or are explicitly authorized to test.
Do not perform denial-of-service attacks, social engineering, physical attacks, or tests that
access, modify, or destroy another person's data.

Good-faith research conducted within this policy is welcome. This policy does not grant
permission to violate applicable laws or the terms of third-party services.
