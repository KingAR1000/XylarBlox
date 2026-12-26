set -u
script=$(realpath "${1:-$(dirname "$0")/../build/gentoo/compile-everything.sh}")
sandbox=$(mktemp -d); trap 'rm -rf "$sandbox"' EXIT
pass=0; failed=0
check() { if [ "$2" = ok ]; then pass=$((pass+1)); echo "  PASS  $1"; else failed=$((failed+1)); echo "  FAIL  $1  ($2)"; fi; }
mkdir -p "$sandbox/bin"
printf '#!/bin/sh\necho "emerge $* CFLAGS=$CFLAGS RUSTFLAGS=$RUSTFLAGS" >> "%s/calls"\n' "$sandbox" > "$sandbox/bin/emerge"
printf '#!/bin/sh\n[ "$2" = CFLAGS ] && echo "-O2 -pipe"; exit 0\n' > "$sandbox/bin/portageq"
chmod +x "$sandbox/bin/"*
overlay=$sandbox/repos/xylarblox; conf=$sandbox/etc/portage/repos.conf/xylarblox.conf
run() { : > "$sandbox/calls"; env -u CFLAGS -u RUSTFLAGS PATH="$sandbox/bin:$PATH" PORTAGE_CONFIGROOT="$sandbox" XYLARBLOX_OVERLAY="$overlay" "$@" < /dev/null 2>&1; }
as_root() { run unshare --user --map-root-user bash "$script" "$@"; }

out=$(run bash "$script"); [ $? -ne 0 ] && echo "$out" | grep -q "as root" && [ ! -e "$overlay" ] && check "refuses without root and changes nothing" ok || check "root" "$out"
out=$(as_root); [ $? -eq 0 ] && [ -f "$overlay/games-util/rosemary-xbhq/rosemary-xbhq-9999.ebuild" ] && grep -q "location = $overlay" "$conf" && [ "$(wc -l < "$sandbox/calls")" = 1 ] && grep -q "rosemary-xbhq games-util/xylarblox" "$sandbox/calls" && check "adds the package list and compiles both" ok || check "install" "$out"
touch "$overlay/stale"; out=$(as_root); [ $? -eq 0 ] && [ ! -e "$overlay/stale" ] && check "running again refreshes the package list" ok || check "rerun" "$out"
out=$(as_root --with-libraries); head -1 "$sandbox/calls" | grep -q "usepkg=n.*mesa.*CFLAGS=-O2 -pipe -march=native RUSTFLAGS=.*target-cpu=native" && [ "$(wc -l < "$sandbox/calls")" = 2 ] && check "--with-libraries compiles them first, keeping the user's flags" ok || check "libraries" "$out $(cat "$sandbox/calls")"
out=$(as_root --pretend); grep -q -- "--pretend" "$sandbox/calls" && check "--pretend reaches emerge" ok || check "pretend" "$out"
out=$(as_root --bogus); [ $? -ne 0 ] && echo "$out" | grep -q "unknown option" && check "unknown option" ok || check "unknown option" "$out"
out=$(as_root --uninstall); [ $? -eq 0 ] && [ ! -e "$overlay" ] && [ ! -e "$conf" ] && grep -q -- "--unmerge" "$sandbox/calls" && check "--uninstall removes everything it added" ok || check "uninstall" "$out"
mkdir -p "$overlay/profiles"; echo someone-else > "$overlay/profiles/repo_name"
out=$(as_root); [ $? -ne 0 ] && grep -q someone-else "$overlay/profiles/repo_name" && [ ! -s "$sandbox/calls" ] && check "leaves someone else's repository alone" ok || check "foreign repository" "$out"
rm -rf "$overlay" "$sandbox/etc/portage/repos.conf"; echo mine > "$sandbox/etc/portage/repos.conf"
out=$(as_root); [ $? -ne 0 ] && [ "$(cat "$sandbox/etc/portage/repos.conf")" = mine ] && check "leaves a single-file repos.conf alone" ok || check "repos.conf file" "$out"

echo "$pass passed, $failed failed"
[ "$failed" = 0 ]
