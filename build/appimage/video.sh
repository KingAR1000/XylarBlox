#!/usr/bin/env bash
set -euo pipefail

appdir="$(realpath "$1")"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
decoders="$work/decoders"
system_plugins="$(pkg-config --variable=pluginsdir gstreamer-1.0)"
bundled_plugins="$appdir/usr/lib/gstreamer-1.0"
plugins=(
    app audioconvert audioresample autodetect coreelements gio isomp4 libav matroska opengl
    playback typefindfunctions va videoconvertscale videoparsersbad videorate volume
)

if [ ! -e /etc/apt/sources.list.d/sources-for-video.sources ]; then
    sed 's/^Types: deb$/Types: deb-src/' /etc/apt/sources.list.d/debian.sources \
        > /etc/apt/sources.list.d/sources-for-video.sources
    apt-get update
fi

if ! pkg-config --atleast-version=4.24.2 gtk4; then
    apt-get build-dep -y --no-install-recommends -o APT::Build-Profiles::=nocheck gtk4
    (
        cd "$work"
        curl -fsSL --retry 5 -O https://download.gnome.org/sources/gtk/4.24/gtk-4.24.2.tar.xz
        echo '05561abc25d1b1400136bf79ab68830cb4b053d1922ae97e551b3f19755bf3cb  gtk-4.24.2.tar.xz' | sha256sum -c -
        tar -xf gtk-4.24.2.tar.xz
        meson setup gtk-build gtk-4.24.2 --prefix=/usr --buildtype=release --wrap-mode=nodownload \
            -Dbroadway-backend=true -Dcloudproviders=enabled -Dcolord=enabled -Dsysprof=enabled \
            -Dmedia-gstreamer=enabled -Dintrospection=disabled -Dbuild-demos=false \
            -Dbuild-testsuite=false -Dbuild-tests=false -Dbuild-examples=false
        ninja -C gtk-build gtk/libgtk-4.so.1.2400.2
        library="$appdir/usr/lib/libgtk-4.so.1"
        install -m644 gtk-build/gtk/libgtk-4.so.1.2400.2 "$library"
        strip --strip-unneeded "$library"
        patchelf --set-rpath '$ORIGIN' "$library"
    )
fi

(cd "$work" && apt-get source --download-only ffmpeg && dpkg-source -x ffmpeg_*.dsc source)
(
    cd "$work/source"
    ./configure --prefix="$decoders" --enable-shared --disable-static --disable-autodetect \
        --disable-programs --disable-doc --disable-network --disable-debug --disable-everything \
        --enable-gpl --enable-version3 \
        --enable-decoder=h264,hevc,vp8,vp9,aac,mp3,opus,vorbis,flac \
        --enable-parser=h264,hevc,vp8,vp9,aac,mpegaudio,opus,vorbis,flac
    make -j"$(nproc)" install
)

mkdir -p "$bundled_plugins"
for plugin in "${plugins[@]}"; do
    library="$system_plugins/libgst$plugin.so"
    package="$(dpkg -S "$library" | head -n1 | cut -d: -f1)"
    install -m644 "$library" "$bundled_plugins/"
    install -Dm644 "/usr/share/doc/$package/copyright" "$appdir/usr/share/doc/$package/copyright"
done
install -Dm644 "$work/source/debian/copyright" "$appdir/usr/share/doc/ffmpeg/copyright"

export LD_LIBRARY_PATH="$decoders/lib"
missing="$(ldd -r "$bundled_plugins/libgstlibav.so" 2>&1 | grep -E 'undefined symbol|not found' || true)"
[ -z "$missing" ] || { echo "$missing" >&2; exit 1; }
linuxdeploy-x86_64.AppImage --appdir "$appdir" --deploy-deps-only "$bundled_plugins"
if compgen -G "$appdir/usr/lib/libx26*" > /dev/null; then
    echo "The large FFmpeg was bundled instead of the small one" >&2
    exit 1
fi
for library in "$bundled_plugins"/*.so; do
    patchelf --set-rpath '$ORIGIN/..' "$library"
done
