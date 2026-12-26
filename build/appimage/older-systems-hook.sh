
older_systems="$APPDIR/usr/older-systems"
bundled_glibc="$(cat "$older_systems/glibc-version")"
system_glibc="$(getconf GNU_LIBC_VERSION 2> /dev/null | cut -d' ' -f2 || true)"
oldest_glibc="$(printf '%s\n' "$bundled_glibc" "${system_glibc:-0}" | sort -V | head -n1)"
if [ "$oldest_glibc" != "$bundled_glibc" ]; then
    export GDK_DISABLE="${GDK_DISABLE:-vulkan}"
    exec "$older_systems/ld-linux-x86-64.so.2" \
        --library-path "$older_systems:$APPDIR/usr/lib" \
        "$APPDIR/usr/bin/xylarblox" "$@"
fi
