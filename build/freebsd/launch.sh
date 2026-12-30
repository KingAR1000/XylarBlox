#!/bin/sh
set -eu

bundle=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd -P)
image="$bundle/XylarBlox-linux-x86_64.AppImage"

if [ ! -x "$image" ]; then
    printf '%s\n' 'The bundled XylarBlox AppImage is missing or is not executable. Extract the full archive again.' >&2
    exit 1
fi

if "$image" --appimage-version >/dev/null 2>&1; then
    exec "$image" --appimage-extract-and-run "$@"
fi

printf '%s\n' 'The Linux AppImage could not start. On FreeBSD, run this package inside a configured amd64 Linuxulator userspace.' >&2
exit 1
