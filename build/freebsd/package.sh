#!/bin/sh
set -eu

image=$1
archive=$2
root=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd -P)
stage=$(mktemp -d)
trap 'rm -r -- "$stage"' EXIT

bundle="$stage/XylarBlox-FreeBSD-amd64"
mkdir "$bundle"
install -m 755 "$image" "$bundle/XylarBlox-linux-x86_64.AppImage"
install -m 755 "$root/build/freebsd/launch.sh" "$bundle/xylarblox"
install -m 644 "$root/docs/freebsd.md" "$bundle/README.md"
install -m 644 "$root/LICENSE" "$bundle/LICENSE"
tar -czf "$archive" -C "$stage" XylarBlox-FreeBSD-amd64
