# XylarBlox Android

The launcher has two build configurations. Both load the same player settings
and keep the same profile location. Studio uses Rosemary.

The default build continues to use the published upstream engine. The
adapter in `src/backend/android/compat.rs` translates the Android settings
at launch. Explicit player settings using the original names still work.

## Branded runtime

Use the source tag and notices in [NOTICE.md](NOTICE.md). The patch applies
at the root of the engine source tree with
`git apply /path/to/xylarblox-android.patch`. The AppImage packaging script
produces `XylarBlox-Android-<version>-<arch>.AppImage`. It includes
`usr/bin/xylarblox-android` and an alias for the original launcher. Only the
native executable is needed after extraction. The script still expects the
upstream build dependencies and submodules.

For a separate release channel, build the launcher with
`XYLARBLOX_ANDROID_RELEASE_API` set to the HTTPS URL of the trusted latest
release endpoint. It must return GitHub Releases JSON with a version in
`tag_name` and an `assets` array of `name` and `browser_download_url`
pairs. Include the AppImage and `SHA256SUMS`. Use a new version for each
build. The channel is selected at compile time. It keeps a separate version
record and validates the expected executable before replacing the engine.

The player sends `XYLARBLOX_ANDROID_TITLE` using its own package version.
The native engine imports the supported `XYLARBLOX_ANDROID_*` settings
before initializing graphics and profiles. The native build needs no GTK
title helper. Existing keyring lookup attributes, profile names, WebKit
portal identifiers and protocol identifiers stay unchanged. New keyring
labels identify XylarBlox. Existing entries are left alone.

The engine patch is source only. This repository does not host a prebuilt
branded runtime. Check the original and modified builds independently before
distributing a release.

## Local Android runtime

For a local native build, use a trusted directory outside the managed
Android installation. Put the executable named `xylarblox-android` and
`xylarblox-engine.toml` in that directory. The TOML file contains the build
version, for example `version = "0.37.7-local"`. Build the patched runtime
with the system libraries, including GTK and WebKitGTK 6.0.

Start a fresh launcher process with
`XYLARBLOX_ANDROID_LOCAL_ENGINE=/absolute/path/to/directory xylarblox --roblox`.
The launcher validates the path, executable and version before starting the
Android player. It skips engine updates and uses system libraries and WebKit
helpers. The Roblox update check still runs. This selection runs local code
directly, without the downloaded release checksum check. Use only a build
you trust. Omit the variable to use the normal update channel again. Removing
the managed installation leaves the external build in place.

## OpenGL ES idle polling

Apply `xylarblox-android.patch` and then `gles-idle.patch` to the 0.37.7
source with the upstream submodules initialized. The second patch lets the
Android looper rest after 120 successful EGL swaps or 120 Vulkan presents.
A zero-timeout poll still needs 64 consecutive empty polls. Each rest lasts a
sixteenth of a frame, between 250 µs and 1 ms, and ends when an event arrives.
`CORDIAL_POLL_COALESCE_US` sets a fixed length instead, and 0 disables it.

The local x86-64 build uses the installed WebKitGTK and omits the optional
VR translator. From the engine root run the following commands with a
Rust toolchain, Clang, CMake and the upstream development packages installed.

```sh
export CARGO_BUILD_JOBS=1 CMAKE_BUILD_PARALLEL_LEVEL=1 MAKEFLAGS=-j1
export CARGO_PROFILE_RELEASE_DEBUG=0 CARGO_PROFILE_RELEASE_OPT_LEVEL=1
export CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16
cargo --config 'profile.release.package.cordial-runtime.opt-level=3' build --release --locked -j1 -p cordial-runtime --features webview --bin cordial-run
cargo --config 'profile.release.package.cordial-runtime.opt-level=3' test --release --locked -j1 -p cordial-runtime --features webview --lib -- idle_backoff_waits_for_either_renderer_to_pass_startup only_successful_swaps_advance_startup android::rest
mkdir -p local-engine
install -m755 target/release/cordial-run local-engine/xylarblox-android
printf 'version = "0.37.7-fix"\n' > local-engine/xylarblox-engine.toml
```
