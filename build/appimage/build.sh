#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$(realpath "$0")")"

tools="$PWD/tools"
appdir="$PWD/AppDir"
gtk_hook="$appdir/apprun-hooks/linuxdeploy-plugin-gtk.sh"
older_systems="$appdir/usr/older-systems"
libraries_newer_than_older_systems=(
    ld-linux-x86-64.so.2 libanl.so.1 libc.so.6 libdl.so.2 libm.so.6 libmvec.so.1
    libpthread.so.0 libresolv.so.2 librt.so.1 libutil.so.1
    libcom_err.so.2 libexpat.so.1 libfontconfig.so.1 libfreetype.so.6 libfribidi.so.0
    libgcc_s.so.1 libgmp.so.10 libgraphite2.so.3 libharfbuzz.so.0 libpng16.so.16
    libstdc++.so.6 libwayland-client.so.0 libz.so.1
)

download_tool() {
    local name="$1" url="$2"
    if [ ! -x "$tools/$name" ]; then
        curl -fsSL --retry 5 --retry-all-errors --retry-delay 5 -o "$tools/$name" "$url"
        chmod +x "$tools/$name"
    fi
}

mkdir -p "$tools"
download_tool linuxdeploy-x86_64.AppImage \
    https://github.com/linuxdeploy/linuxdeploy/releases/download/continuous/linuxdeploy-x86_64.AppImage
download_tool linuxdeploy-plugin-gtk.sh \
    https://raw.githubusercontent.com/linuxdeploy/linuxdeploy-plugin-gtk/master/linuxdeploy-plugin-gtk.sh

sed -i 's|^        copy_lib_tree "$gtk4_libdir" "$APPDIR/"$|        [ -d "$gtk4_libdir" ] \&\& copy_lib_tree "$gtk4_libdir" "$APPDIR/"|' \
    "$tools/linuxdeploy-plugin-gtk.sh"

cargo build --release --manifest-path ../../Cargo.toml

export PATH="$tools:$PATH"
export DEPLOY_GTK_VERSION=4

icon_files=()
for icon in ../../data/icons/hicolor/*/apps/org.xylarblox.XylarBlox.png; do
    icon_files+=(--icon-file "$icon")
done

rm -rf "$appdir"
linuxdeploy-x86_64.AppImage \
    --appdir "$appdir" \
    --executable ../../target/release/xylarblox \
    --desktop-file ../../data/org.xylarblox.XylarBlox.desktop \
    "${icon_files[@]}" \
    --plugin gtk

install -Dm644 ../../gamescope/LICENSE-hypr-motionblur -t "$appdir/usr/share/licenses/xylarblox/"

sed -i '/^export GTK_THEME=/d; /^export GDK_BACKEND=/d' "$gtk_hook"

bundled_icons="$appdir/usr/share/icons/Adwaita"
mkdir -p "$bundled_icons"
cp -r /usr/share/icons/Adwaita/{index.theme,scalable,symbolic} "$bundled_icons/"
gtk4-update-icon-cache --force --quiet "$bundled_icons"

./video.sh "$appdir"
cat video-hook.sh >> "$gtk_hook"

mkdir -p "$older_systems"
for library in "${libraries_newer_than_older_systems[@]}"; do
    library_path="$(ldconfig -p | awk -v name="$library" '$1 == name && /x86-64/ { print $NF; exit }')"
    cp -L "$library_path" "$older_systems/$library"
    package="$(dpkg -S "*/$(basename "$(realpath "$library_path")")" | head -n1 | cut -d: -f1)"
    install -Dm644 "/usr/share/doc/$package/copyright" "$appdir/usr/share/doc/$package/copyright"
done
getconf GNU_LIBC_VERSION | cut -d' ' -f2 > "$older_systems/glibc-version"
cat older-systems-hook.sh >> "$gtk_hook"

linuxdeploy-x86_64.AppImage --appdir "$appdir" --output appimage
python3 ../../tests/video_theme/check_gtk.py "$appdir"
