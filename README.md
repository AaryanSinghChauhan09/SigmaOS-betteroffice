# SigmaOS-betteroffice

SigmaOS component: **betteroffice**.

## Overview

Part of the SigmaOS modular component ecosystem. Built with Rust, following SOLID
principles, modularity, fail-fast error handling, and secure defaults.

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

## See Also

Related SigmaOS **Office** repositories:

- [SigmaOS-genoffice](https://github.com/AaryanSinghChauhan09/SigmaOS-genoffice) — SigmaOS GenOffice document suite
- [SigmaOS-iloveapi](https://github.com/AaryanSinghChauhan09/SigmaOS-iloveapi) — SigmaOS iLoveAPI / PDF & media utilities
- [SigmaOS-betteroffice](https://github.com/AaryanSinghChauhan09/SigmaOS-betteroffice) — SigmaOS LibreOffice integration
- [SigmaOS-onlyoffice](https://github.com/AaryanSinghChauhan09/SigmaOS-onlyoffice) — SigmaOS OnlyOffice integration
- [SigmaOS-craft](https://github.com/AaryanSinghChauhan09/SigmaOS-craft) — SigmaOS Craft creative & productivity suite

## Commands

`sigmaos-betteroffice` — Office document model.

- `new/show/validate/list`
- State persists under `$XDG_STATE_HOME/sigmaos/` or `$XDG_CONFIG_HOME/sigmaos/`.
