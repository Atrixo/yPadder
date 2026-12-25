# Security policy

The latest stable Windows x64 release is the supported version. Update before reproducing a problem when it is safe to do so.

## Report privately

Use [GitHub private vulnerability reporting](https://github.com/Atrixo/yPadder/security/advisories/new). Include the version, Windows build, installation type, expected behavior, observed impact and a minimal example with invented values. Keep vulnerabilities out of public issues until a fix or mitigation is available.

Do not upload credentials, private profiles, personal file paths, device serial numbers or unredacted diagnostics. If you accidentally exposed a credential, revoke it with its provider.

## Trust boundaries

- Review imports, text snippets, application rules and macros with mapping off. Use a disposable profile for unfamiliar layouts. Press **Ctrl+Alt+Pause** to stop active output with the default shortcut.
- Profile data, backups and settings are local. Automatic update checks are optional. Checking a release or refreshing the profile library communicates with GitHub. The optional private download setting uses a locally authenticated GitHub CLI.
- The updater requires a stable release, the expected Windows asset, a bounded download, the declared size and the GitHub SHA-256 digest. Installation requires confirmation. These checks rely on the GitHub repository and release being trustworthy.
- Windows packages are unsigned. Build provenance and checksums are separate from an Authenticode signature. To verify a downloaded asset with GitHub CLI, run `gh attestation verify <file> --repo Atrixo/yPadder`. See [Windows signing](docs/Signing.md).
- Virtual output is experimental. yPadder does not install drivers or hide controllers. Report driver issues separately to their maintainers where available.

See [privacy and diagnostics](docs/Guide.md#privacy) and the [hardware test record](docs/Hardware.md).
