# Changelog

## Unreleased

### Added

- Add CONTRIBUTING.md (2026-12-02, `299ddff`)
- Add SECURITY.md (2026-12-02, `484fb9c`)
- Add docs directory (2026-12-02, `c0bc74d`)
- Add CHANGELOG.md (2026-12-02, `f0644cc`)
- Implement office document model: text, sheet, slides with atomic save/load (2026-11-24, `0a61088`)
- Add Wiki documentation link to README (2026-11-24, `29504b4`)
- Add AGENTS.md and COMPONENT.tomL for SigmaOS standards (2026-11-23, `fc320af`)
- Add COMPONENT.toml manifest and sigmaos interconnect helper (2026-11-22, `770d116`)

### Fixed

- Fix slides documents silently loading as empty sheets (2026-11-27, `5e3acfb`)
- Fix documents_dir path (use data_dir/documents) (2026-11-24, `6c88dee`)

### Changed

- tools-sigmaos v2.1: dual manifest dep parsing + check command (2026-11-24, `0a383d1`)
- Upgrade tools-sigmaos.sh to v2 with interconnect commands (2026-11-24, `4947ccf`)
- Initial SigmaOS component scaffold: betteroffice (2026-11-22, `c1bf0ca`)
