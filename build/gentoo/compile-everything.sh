#!/usr/bin/env bash
set -euo pipefail

SOURCE_OVERLAY="$(dirname "$(realpath "$0")")/overlay"
OVERLAY=${XYLARBLOX_OVERLAY:-/var/db/repos/xylarblox}
REPOSITORIES=${PORTAGE_CONFIGROOT:-}/etc/portage/repos.conf
OVERLAY_NAME=xylarblox
PACKAGES=(games-util/rosemary-xbhq games-util/xylarblox)
LIBRARIES=(
    dev-libs/glib:2
    dev-libs/wayland
    gui-libs/gtk:4
    gui-libs/libadwaita:1
    media-libs/libsdl3
    media-libs/mesa
    media-libs/vulkan-loader
    media-video/pipewire
    net-libs/webkit-gtk:6
    x11-libs/cairo
    x11-libs/libdrm
    x11-libs/pango
    x11-libs/pixman
)

with_libraries=0
pretend=()

usage() {
    cat <<'USAGE'
Compiles XylarBlox and Rosemary on this Gentoo computer, for its own processor.

  sudo ./build/gentoo/compile-everything.sh [options]

Run it again to update both.

Options:
  --with-libraries  also recompile the graphics, sound and window libraries they
                    use for this processor (WebKitGTK alone can take hours)
  --pretend         only add the package list and show what would be compiled
  --uninstall       remove XylarBlox, Rosemary and their package list, but keep
                    your Roblox sign-in and settings
  -h, --help        show this help
USAGE
}

fail() { printf 'error: %s\n' "$*" >&2; exit 1; }

require_gentoo_and_root() {
    command -v emerge > /dev/null || fail "this needs Gentoo's emerge"
    [[ $EUID -eq 0 ]] || fail "run this as root, for example with sudo"
}

overlay_is_ours() {
    [[ "$(cat "$OVERLAY/profiles/repo_name" 2> /dev/null)" == "$OVERLAY_NAME" ]]
}

remove_overlay() {
    [[ ! -e "$OVERLAY" ]] && return
    overlay_is_ours || fail "$OVERLAY belongs to something else, so it was left alone"
    rm -rf -- "$OVERLAY"
}

add_overlay() {
    [[ ! -f "$REPOSITORIES" ]] ||
        fail "$REPOSITORIES is a file; turn it into a folder with your file inside, then try again"
    remove_overlay
    mkdir -p "$(dirname "$OVERLAY")" "$REPOSITORIES"
    cp -r --no-preserve=ownership "$SOURCE_OVERLAY" "$OVERLAY"
    chmod -R u=rwX,go=rX "$OVERLAY"
    printf '[%s]\nlocation = %s\nauto-sync = no\n' "$OVERLAY_NAME" "$OVERLAY" \
        > "$REPOSITORIES/$OVERLAY_NAME.conf"
}

compile() {
    local confirmation=()
    [[ ! -t 0 ]] || confirmation=(--ask)
    emerge --verbose --autounmask-continue "${confirmation[@]}" "${pretend[@]}" "$@"
}

compile_libraries() {
    CFLAGS="$(portageq envvar CFLAGS) -march=native" \
    CXXFLAGS="$(portageq envvar CXXFLAGS) -march=native" \
    RUSTFLAGS="$(portageq envvar RUSTFLAGS) -C target-cpu=native" \
        compile --oneshot --usepkg=n "${LIBRARIES[@]}"
}

uninstall() {
    emerge --ask=n --deselect "${PACKAGES[@]}"
    emerge --unmerge "${PACKAGES[@]}"
    remove_overlay
    rm -f -- "$REPOSITORIES/$OVERLAY_NAME.conf"
}

action=install
while [[ $# -gt 0 ]]; do
    case $1 in
        --with-libraries) with_libraries=1 ;;
        --pretend) pretend=(--pretend) ;;
        --uninstall) action=uninstall ;;
        -h | --help) usage; exit ;;
        *) fail "unknown option: $1" ;;
    esac
    shift
done

require_gentoo_and_root
if [[ $action == uninstall ]]; then
    uninstall
    exit
fi

add_overlay
[[ $with_libraries -eq 0 ]] || compile_libraries
compile "${PACKAGES[@]}"
