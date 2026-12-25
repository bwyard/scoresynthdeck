# Security policy

## Reporting a vulnerability

Please do not open a public issue. Report privately through GitHub:
**Security → Report a vulnerability** on this repository (private vulnerability reporting).
If that is unavailable to you, ask a maintainer for a private channel in a minimal issue
that contains no details.

We acknowledge reports within three working days and agree a disclosure date with you once a fix is ready.

## Supported versions

Only the latest release receives security fixes.

## What we protect

- Secrets live only in the OS keychain, never in the database, logs, crash reports or `Debug` output.
- Local data files are readable by their owner only.
- Untrusted input is length-bounded, fuzzed and property-tested.
- Dependencies are checked by `cargo deny` (advisories, licenses, sources) on every pull request.
