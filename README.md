# Kglance QuickLook Edition

A more intuitive file preview experience for KDE Plasma.

[![License](https://img.shields.io/badge/license-AGPL--3.0-blue)](LICENSE)
![Version](https://img.shields.io/badge/version-0.5.6--3-blue)
![Desktop](https://img.shields.io/badge/desktop-KDE%20Plasma-1D99F3)
![Language](https://img.shields.io/badge/language-Rust-orange)

[Русский](README.ru.md) ·
[Українська](README.uk.md) ·
[Releases](https://github.com/mxslaus/kglance/releases) ·
[Upstream project](https://github.com/Mintori09/kglance) ·
[Original README](UPSTREAM_README.md)

## Overview

Kglance QuickLook Edition is an unofficial fork of Kglance,
based on version 0.5.6 and inspired by macOS Quick Look
and QuickLook for Windows.

The goal is to make file previewing feel like a natural
part of the desktop workflow, with intuitive navigation,
enhanced image information and configurable behavior.

![QuickLook Preview](docs/quicklook/screenshots/01-preview.png)

## QuickLook Edition enhancements

### Intuitive navigation

- Browse adjacent images using the Left and Right arrow keys.
- Navigate between files without closing the preview.
- Dedicated previous and next file buttons.
- Current file position and total file count.
- Original keyboard shortcuts are preserved.
- Plain arrow navigation is limited to image previews
  to avoid interfering with other file viewers.

### Enhanced image title bar

Display useful image information directly in the title bar:

- Image dimensions.
- Aspect ratio.
- File format.
- File size.
- Optional megapixel count.
- Context-aware information button.

Each element can be configured independently.

### Extended image metadata

Additional image information includes:

- Aspect ratio and megapixel count.
- Color model and bit depth.
- Bits per pixel.
- Alpha channel information.
- ICC profile presence and size, when available.

![Image Information](docs/quicklook/screenshots/02-image-info.png)

### Transient zoom indicator

A temporary zoom indicator displays the current image scale
while zooming and disappears automatically.

Its visibility and display duration are configurable.

![Zoom Indicator](docs/quicklook/screenshots/03-zoom.png)

### Native customization

All QuickLook Edition settings are integrated into
the native Kglance Window settings page.

| Image title bar | Behavior |
| --- | --- |
| ![Title Settings](docs/quicklook/screenshots/04-title-settings.png) | ![Behavior Settings](docs/quicklook/screenshots/05-behavior-settings.png) |

Available options include:

- Individual title bar metadata elements.
- Information button visibility.
- Navigation bar visibility.
- Left and Right arrow navigation.
- Zoom indicator visibility.
- Zoom indicator duration from 0.5 to 3 seconds.

Settings are persistent and can be reset to defaults.

## Optional KWin integration

### Click away to dismiss

An additional KWin script provides automatic preview
dismissal when the preview window loses focus.

For example, clicking another window closes the preview
while keeping the Kglance background daemon running.

This makes the preview workflow feel closer to macOS
Quick Look and QuickLook for Windows.

The script is a separate, optional KDE integration.
It is not built into the Kglance preview engine.

## Installation

### Arch Linux / FurrOS

Download the package from the Releases page
once the first public release is available:

https://github.com/mxslaus/kglance/releases

Install the downloaded package:

```bash
sudo pacman -U kglance-0.5.6-3-x86_64.pkg.tar.zst
```

If replacing a running Kglance installation,
stop its background service before installation.

Enable and start the background service:

```bash
systemctl --user daemon-reload
systemctl --user enable kglance.service
systemctl --user restart kglance.service
```

The package replaces the original Kglance package.
The locally built package is unsigned.

### Enable the custom title bar

Open Kglance settings and navigate to Window.

Enable Custom title bar to display the enhanced image
title and the dedicated QuickLook navigation bar.

## Dolphin integration

Kglance already provides a Quick Preview action
through its Dolphin service menu.

To enable Space key previews:

1. Open Dolphin keyboard shortcut settings.
2. Find the Quick Preview action.
3. Assign the Space key.
4. Resolve the existing selection shortcut conflict
   if prompted.

This is a Dolphin configuration step using functionality
provided by the original Kglance project.

### Recommended preview workflow

| Action | Behavior |
| --- | --- |
| Space in Dolphin | Open the selected file preview |
| Left / Right | Browse adjacent images |
| Escape | Close the preview |
| Click another window | Close the preview with the optional KWin script |
| Mouse wheel over image | Zoom and display the scale indicator |

Space key integration, Escape handling and the background
daemon are inherited from the original project.

## Install the optional KWin script

Clone or download this repository and run the following
commands from its root directory:

```bash
mkdir -p ~/.local/share/kwin/scripts

cp -a extras/kwin/kglance-autoclose \
  ~/.local/share/kwin/scripts/

kwriteconfig6 --file kwinrc --group Plugins \
  --key kglance-autocloseEnabled true

qdbus6 org.kde.KWin /KWin reconfigure
```

To disable automatic preview dismissal:

```bash
kwriteconfig6 --file kwinrc --group Plugins \
  --key kglance-autocloseEnabled false

qdbus6 org.kde.KWin /KWin reconfigure
```

## Build from source

Requirements include Rust stable, Cargo, clang, mold,
pkgconf, base-devel and the dependencies listed in PKGBUILD.

```bash
git clone --branch custom/quicklook \
  https://github.com/mxslaus/kglance.git

cd kglance

makepkg -si
```

## Compatibility

| Environment | Status |
| --- | --- |
| FurrOS (Arch Linux based) | Tested |
| KDE Plasma | Tested |
| Wayland | Tested |
| x86_64 | Tested |
| Standard Arch Linux | Not independently tested |
| Other Linux distributions | Not tested |
| X11 | Not tested |

## Project status

The release build and the main QuickLook features
have been tested on the developer's desktop.

Known limitations:

- Full automated test suite completion is not confirmed.
- A Typst parser test failed during testing.
- Workspace test compilation failures were encountered
  in kglance-ui and kglance-dbus.
- Compatibility with future upstream versions
  requires additional testing.

See [Changelog](CHANGELOG_QUICKLOOK.md) for details.

## Credits

Based on the original Kglance application by Mintori09
and its contributors.

- Original project: https://github.com/Mintori09/kglance
- QuickLook Edition modifications: mxslaus

The original preview engine, supported file viewers
and existing integrations are inherited from Kglance.

This is an independent, unofficial fork.

## License

AGPL-3.0-only.

See [LICENSE](LICENSE) for details.
