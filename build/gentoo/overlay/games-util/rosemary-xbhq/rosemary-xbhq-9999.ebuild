EAPI=8

RUST_MIN_VER="1.99.0"

inherit cargo flag-o-matic git-r3

DESCRIPTION="XylarBlox's build of Rosemary, which runs macOS applications on Linux"
HOMEPAGE="https://github.com/XylarBloxHQ/rosemary-xbhq"
EGIT_REPO_URI="https://github.com/XylarBloxHQ/rosemary-xbhq.git"

LICENSE="GPL-3"
SLOT="0"
KEYWORDS="amd64"
IUSE="+native-cpu"
RESTRICT="test"

DEPEND="
	>=media-libs/libsdl3-3.4.0
	net-misc/curl
	virtual/zlib
	x11-libs/libxkbcommon
"
RDEPEND="
	${DEPEND}
	media-libs/vulkan-loader
	net-libs/glib-networking
	net-libs/webkit-gtk:6
"
BDEPEND="virtual/pkgconfig"

QA_FLAGS_IGNORED="usr/libexec/xylarblox/rosemary"

newest_release_tag() {
	git ls-remote --tags --refs --sort=-version:refname "${EGIT_REPO_URI}" 'v*-xbhq.*' |
		sed -n '1s|.*refs/tags/||p'
}

src_unpack() {
	if [[ -z ${EGIT_COMMIT} && -z ${EVCS_OFFLINE} ]]; then
		local EGIT_COMMIT="$(newest_release_tag)"
		[[ -n ${EGIT_COMMIT} ]] || die "no released version of Rosemary was found"
	fi
	git-r3_src_unpack
	cargo_live_src_unpack
}

src_configure() {
	if use native-cpu; then
		append-flags -march=native
		export RUSTFLAGS="${RUSTFLAGS} -C target-cpu=native"
	fi
	cargo_src_configure --frozen --package rosemary --bin rosemary
}

src_install() {
	exeinto /usr/libexec/xylarblox
	doexe "$(cargo_target_dir)/rosemary"
}
