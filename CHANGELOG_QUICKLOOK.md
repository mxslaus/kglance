# QuickLook Edition — Changelog

## v0.5.6-quicklook.3 — 2027-01-01

Based on upstream Kglance v0.5.6.

### Added

- Plain Left / Right arrow navigation for image previews.
- Dedicated file navigation bar with previous / next buttons.
- Current file position and total file count.
- Enhanced image title bar metadata.
- Context-aware image information button.
- Transient zoom percentage indicator.
- Extended image color and dimension metadata.
- Configurable Quick Look title bar settings.
- Configurable Quick Look behavior settings.
- Optional KWin auto-close integration.
- Local Arch Linux PKGBUILD.
- English, Russian and Ukrainian documentation.

### Preserved

- Original Kglance preview engine.
- Existing keyboard shortcuts.
- Dolphin service menu integration.
- Background daemon and systemd service.
- Original AGPL-3.0-only license.

### Fixed

- Integration test configuration initializer.

### Known limitations

- Full automated test suite completion is not confirmed.
- Typst parser test failure.
- Workspace test compilation failures in kglance-ui
  and kglance-dbus.
- Custom title bar is required for the enhanced title
  and dedicated navigation bar.
- The package is unsigned.
- Tested on FurrOS with KDE Plasma and Wayland.
