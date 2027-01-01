pkgname=kglance
pkgver=0.5.6
pkgrel=3
pkgdesc="Kglance with enhanced Quick Look functionality"
arch=('x86_64')
url="https://github.com/Mintori09/kglance"
license=('AGPL-3.0-only')

depends=(
    'bzip2'
    'fontconfig'
    'freetype2'
    'gcc-libs'
    'glib2'
    'glibc'
    'gst-plugins-base-libs'
    'gstreamer'
    'zlib'
)

makedepends=('cargo' 'clang' 'mold' 'pkgconf')

optdepends=(
    'gst-libav: Libav/FFmpeg codecs in GStreamer'
    'gst-plugins-bad: Additional video/audio decoders'
    'gst-plugins-good: Popular video/audio decoders'
)

build() {
    cd "$startdir"
    export RUSTUP_TOOLCHAIN=stable
    export CARGO_TARGET_DIR="$startdir/target"
    CFLAGS+=" -ffat-lto-objects"
    cargo build --locked --release -j 4
}

package() {
    cd "$startdir"
    install -Dm755 target/release/kglance "$pkgdir/usr/bin/kglance"
    install -Dm755 target/release/kglance-daemon "$pkgdir/usr/bin/kglance-daemon"
    install -Dm644 data/kglance.desktop "$pkgdir/usr/share/applications/kglance.desktop"
    install -Dm644 data/kglance.svg "$pkgdir/usr/share/icons/hicolor/scalable/apps/kglance.svg"
    install -Dm644 data/kglance-rust.desktop "$pkgdir/usr/share/kio/servicemenus/kglance-rust.desktop"
    install -Dm644 data/kglance.service "$pkgdir/usr/lib/systemd/user/kglance.service"
    install -Dm644 LICENSE "$pkgdir/usr/share/licenses/$pkgname/LICENSE"
}
