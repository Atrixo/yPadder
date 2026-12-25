# Changelog

## [2.1.0](https://github.com/Atrixo/yPadder/releases/tag/v2.1.0)

First public Windows release. See the [installation notes and limitations](docs/releases/v2.1.0.md).

### Added

- Settings → About with project links, release highlights, licensing and third-party notices.
- A one-time upgrade notice for recognized previous installations and plain-text release notes before updates.
- English and German portable guides, a CycloneDX dependency inventory, checksums and build provenance.
- Automated checks for Windows installers, Rust and npm dependencies, code scanning and the release process.

### Changed

- The interface, tray, demo, import diagnostics and command line default to English. Saved language and keyboard choices are preserved. Select **Like Windows** again after an upgrade from 2.0 if desired.
- Public updates and profile downloads need no account. Private GitHub CLI access is under **Advanced**.
- Native scan codes now provide the Xpadder compatibility mapping. Regression fixtures are synthetic.
- Updated dependencies for archive processing, URL handling, JSON, cookies, dates and XML.

### Earlier milestones

The private development series introduced profiles, layers, macros, controller calibration and Xpadder import. The 1.x series added device mapping, accessibility features, sharing and experimental sensors. Version 2.0 added optional virtual Xbox pads and shared controls. See [the guide](docs/Guide.md#new-in-200) for migration details.
