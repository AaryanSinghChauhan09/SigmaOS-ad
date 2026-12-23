# SigmaOS-ad

This repository is currently a minimal no_std component identity scaffold. Its library exposes a Component named SigmaOS-ad.

## Overview

`SigmaOS-ad` — Provides Active Directory functionality for identity management, including users, groups, organizational units, and domain services. It follows the fleet-wide
engineering principles: single responsibility, fail-fast errors, secure
defaults, AAA-tested code, and SigmaOS identity only.

## Component Contract

See `COMPONENT.toml` for the machine-readable contract (`provides`,
`depends_on`, maturity). See `AGENTS.md` for agent/contributor rules.

## Debian-Track Readiness (Debian/Mint-style stability)

`sigmaos-ad` provides Active Directory identity tooling used by Debian-track identity flows:

- [ ] Signed `.deb` publish into `trixie-sigmaos` via `SigmaOS-pkgs-deb/scripts/publish-deb.sh` (maintainer GPG key `SIGMAOS_DEB_SIGN_KEY` from CI secrets).
- [ ] Repo served over HTTPS at `SIGMAOS_DEB_REPO_URL`; referenced when building the Debian live image.
- [ ] Installed-system verification on clean trixie: `apt install sigmaos-ad`; `piuparts` install/upgrade and `autopkgtest` smoke green in CI.
- [ ] ad interoperates with Debian `samba`/`sssd` identity stack on trixie.

## Maintenance & R&D (Debian-like stability)

- Track Debian `samba`/`sssd` stable releases and backport safe identity semantics compatible with SigmaOS identity.
- Maintain a compatibility matrix: every ad command vs. Debian identity reference behavior, with exit-code fidelity notes.
- Regression watch: run ad tests on every Debian point release in CI; record results in `wiki/Regression-matrix.md`.
- Research: reproducible identity-fixture output for deterministic AD testing.

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector and registry
