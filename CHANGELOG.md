# Changelog

Notable changes will be recorded here.

## Unreleased

## 0.1.8 — Windows stable

- Show the preview label only on prerelease builds in the sidebar and Help dialog.

## 0.1.7 — Windows stable

- First stable release for Windows x64.
- Updated `pin-project-lite` to 0.2.19, replacing the yanked 0.2.17 release, and refreshed third-party license notices.

## 0.1.6 — Windows preview

- Copy an HTTPS link for a remote file from its context menu.
- Restore the desktop window's position, size and maximized state between launches.
- Updated frontend and Rust dependencies, adapted the SFTP integration tests, and refreshed third-party license notices.

## 0.1.5 — Windows preview

- Updated the SSH dependencies to fix the RSA timing advisory while retaining RSA authentication.
- Expanded transfer recovery, OpenSSH interoperability and Windows credential-store and agent tests.

## 0.1.3–0.1.4 — Windows previews

- Check for new releases at startup, remember the preview preference, and prepare signed Windows updates.

## 0.1.2 — Preview

- Integrated manual update checks, preview selection and release notes into Preferences without opening a separate dialog.
- Added scheduled and manual dependency security checks and documented the unresolved RSA timing advisory.

## 0.1.1 — Preview

- Added a manual Windows installer smoke workflow.
- Added a manual public GitHub release check with optional preview versions; no automatic downloads or installation.
- Added preliminary third-party license notices and a Windows-targeted inventory; the licensing review remains open.

## 0.1.0 — Preview

- SFTP connections with password, key-file and agent authentication, host-key verification and multiple sessions.
- Local and remote file browsing, recursive transfers, conflict decisions and permanent recursive deletion with confirmation.
- Eight interface languages, theme selection and adjustable interface size.
- Loopback SFTP integration tests, UI tests and a multi-platform CI configuration.

See the [README](README.md#preview-limitations) for limitations and platform validation status.
