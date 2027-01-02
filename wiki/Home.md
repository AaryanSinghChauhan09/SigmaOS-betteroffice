# SigmaOS-betteroffice

Office document model — unified text docs, spreadsheets, and slides serializing to the SigmaOS .sdoc JSON format

**Status:** Implemented · rust · GPL-3.0-or-later

## Component Contract

- **Provides:** `sigmaos-betteroffice`
- **Depends on:** none declared
- **Test evidence:** `GitHub Actions CI workflow present (.github/workflows)`

## Overview

Office document model — unified text docs, spreadsheets, and slides serializing to the SigmaOS .sdoc JSON format

SigmaOS component built with Rust, following SOLID principles, modularity,
fail-fast error handling, and secure defaults.

## Structure

- `src/lib.rs` — library implementation
- `src/main.rs` — CLI entry point
- `docs/` — architecture, principles, API, testing, security docs

## Principles

SOLID, DRY, KISS, YAGNI, fail-fast, defensive programming, information hiding,
encapsulation, abstraction, layered design, race-free concurrency, deterministic
testing, reproducible builds, secure defaults, least privilege.

## License

GPL-3.0-or-later
## Documentation

Wiki documentation is available in the SigmaOS Wiki Staging repository:

- [SigmaOS Wiki Staging](https://github.com/AaryanSinghChauhan09/sigmaos-wiki-staging#SigmaOS-betteroffice) - Full Wiki documentation for all SigmaOS components

## What's next

- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

Related SigmaOS **Office** repositories:

- [SigmaOS-genoffice](https://github.com/AaryanSinghChauhan09/SigmaOS-genoffice) — Office-document suite meta-component — docs, HTML, Markdown, PDF, sheets, slides
- [SigmaOS-iloveapi](https://github.com/AaryanSinghChauhan09/SigmaOS-iloveapi) — iLoveAPI client library
- [SigmaOS-betteroffice](https://github.com/AaryanSinghChauhan09/SigmaOS-betteroffice) — Office document model — unified text docs, spreadsheets, and slides serializing to the SigmaOS .sdoc JSON format
- [SigmaOS-onlyoffice](https://github.com/AaryanSinghChauhan09/SigmaOS-onlyoffice) — Integration for ONLYOFFICE editors: package management, config deployment, and CLI helpers.
- [SigmaOS-craft](https://github.com/AaryanSinghChauhan09/SigmaOS-craft) — Crafting system — item registry, recipes (ingredient to output), inventory management with atomic state persistence

## Commands

`sigmaos-betteroffice` — Office document model.

- `new/show/validate/list`
- State persists under `$XDG_STATE_HOME/sigmaos/` or `$XDG_CONFIG_HOME/sigmaos/`.

## Links

- [Repository](https://github.com/AaryanSinghChauhan09/SigmaOS-betteroffice)
- [README](../README.md) · [AGENTS](../AGENTS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [SigmaOS Fleet Registry](https://github.com/AaryanSinghChauhan09/SigmaOS)
- [SigmaOS Documentation](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki)
