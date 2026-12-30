#!/usr/bin/env bash
set -euo pipefail

here="$(dirname "$(realpath "$0")")"
work="$(mktemp -d)"
screenshot="${SCREENSHOT:-$work/window.png}"
export XDG_CONFIG_HOME="$work/config" XDG_DATA_HOME="$work/data" XDG_CACHE_HOME="$work/cache"
export DISPLAY=:98 LIBGL_ALWAYS_SOFTWARE=1
unset WAYLAND_DISPLAY
mkdir -p "$XDG_CONFIG_HOME/xylarblox" "$XDG_DATA_HOME" "$XDG_CACHE_HOME"
printf 'theme = "video"\nvideo_theme_file = "%s"\n' "$here/magenta.mp4" \
    > "$XDG_CONFIG_HOME/xylarblox/config.toml"

if command -v magick > /dev/null; then convert=(magick); else convert=(convert); fi

part_showing_the_video() {
    "${convert[@]}" "$screenshot" -alpha off -scale 160x \
        -fx 'r > 0.3 && b > 0.3 && g < 0.2 ? 1 : 0' -format '%[fx:int(mean*100)]' info:
}

Xvfb "$DISPLAY" -screen 0 1280x900x24 > /dev/null 2>&1 &
screen=$!
sleep 2
setsid dbus-run-session -- "$@" > "$work/xylarblox.log" 2>&1 &
app=$!
cleanup() {
    kill -- "-$app" "$screen" 2>/dev/null || true
    wait "$app" "$screen" 2>/dev/null || true
    for _ in {1..20}; do
        kill -0 -- "-$app" 2>/dev/null || break
        sleep 0.1
    done
    rm -rf "$work"
}
trap cleanup EXIT

shown=0
for _ in $(seq 30); do
    sleep 1
    if command -v import > /dev/null; then
        import -window root "$screenshot"
    else
        magick import -window root "$screenshot"
    fi
    shown="$(part_showing_the_video)"
    [ "$shown" -lt 10 ] || break
done
cat "$work/xylarblox.log"
echo "The video covers $shown% of the screen"
[ "$shown" -ge 10 ]
