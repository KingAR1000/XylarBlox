#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$(realpath "$0")")"

project="$(realpath ../..)"
version="$(sed -n 's/^version = "\(.*\)"/\1/p' "$project/Cargo.toml" | head -n1)"
staging="$(mktemp -d)"
trap 'rm -rf "$staging"' EXIT

sed "s/^pkgver=.*/pkgver=$version/" PKGBUILD > "$staging/PKGBUILD"
git -C "$project" archive --prefix="XylarBlox-$version/" \
    -o "$staging/xylarblox-$version.tar.gz" HEAD

(cd "$staging" && PKGDEST="$staging" PKGEXT=.pkg.tar.zst makepkg --nodeps --noconfirm)
cp "$staging/xylarblox-$version"-*.pkg.tar.zst "XylarBlox-v$version-x86_64.pkg.tar.zst"
