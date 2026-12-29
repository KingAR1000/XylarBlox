# XylarBlox Android

The Linux launcher downloads the Android runtime from the
[official releases](https://github.com/XylarBloxHQ/XylarBlox-Android/releases).
The runtime has its own [source tree](https://github.com/XylarBloxHQ/XylarBlox-Android)
and release workflow. Studio continues to use Rosemary.

## Release order

Publish the engine release before distributing a launcher that needs it.
The launcher reads the latest published release from the GitHub API.
A tag such as `v0.54.5` must include `SHA256SUMS` and both AppImages,
`XylarBlox-Android-0.54.5-x86_64.AppImage` and
`XylarBlox-Android-0.54.5-aarch64.AppImage`. The URLs must belong to that
project and tag. Drafts are unavailable to players.

The launcher verifies the checksum before extracting the AppImage. It
requires a real executable at `usr/bin/xylarblox-android` before replacing
the managed engine. The installation record is `xylarblox-engine.toml`.
The engine reads `XYLARBLOX_ANDROID_*` settings and gets its title directly
from the launcher. Existing profile paths and saved player settings are preserved.
The Roblox APK is downloaded and verified separately.

## Local Android runtime

For development, build the runtime from the corresponding engine tag.
Use a trusted directory outside the managed installation with an executable
named `xylarblox-android` and a file named `xylarblox-engine.toml` containing
`version = "0.54.5-local"`. The local build uses the system GTK and WebKitGTK.

Start a fresh launcher process with
`XYLARBLOX_ANDROID_LOCAL_ENGINE=/absolute/path/to/directory xylarblox --roblox`.
This explicitly selected build skips engine downloads and checksum validation.
Omit the variable to return to the official release channel.
