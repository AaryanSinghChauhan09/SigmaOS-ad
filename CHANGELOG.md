# Changelog

## Unreleased

### Added

- Add serde persistence and full AD service CLI (2026-12-07, `61fe71f`)

### Fixed

- duration_since(UNIX_EPOCH).unwrap() -> unwrap_or_default (pre-epoch clock safety) (2026-12-08, `40d302d`)

### Changed

- clippy --fix auto-fixes (2026-12-07, `ba924f3`)
- Update wiki: Standardize format with AAA pattern, principles, architecture (2026-11-22, `9f5847f`)
