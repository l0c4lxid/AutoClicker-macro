# Maintainer: l0c4lxid <syaidxandhika@gmail.com>
pkgname=stealth-clicker-pro
pkgver=4.1.0
pkgrel=1
pkgdesc="Modern Cyberpunk Cross-Platform Auto Clicker with Anti-Cheat Evasion (Native Rust Edition)"
arch=('x86_64')
url="https://github.com/l0c4lxid/AutoClicker-macro"
license=('MIT')
depends=('xdotool' 'ydotool' 'libx11' 'libxcb' 'libxkbcommon' 'mesa' 'alsa-lib')
makedepends=('cargo')
provides=('stealth-clicker-pro')
conflicts=('stealth-clicker-pro-git')

build() {
  cd "$startdir/rust-app"
  cargo build --release --locked
}

package() {
  cd "$startdir"

  # Install binary executable
  install -Dm755 rust-app/target/release/StealthClickerPro "$pkgdir/usr/bin/stealthclickerpro"

  # Install application icon
  install -Dm644 assets/icon.png "$pkgdir/usr/share/icons/hicolor/512x512/apps/stealthclickerpro.png"

  # Install desktop application launcher entry
  mkdir -p "$pkgdir/usr/share/applications"
  cat << EOF > "$pkgdir/usr/share/applications/stealthclickerpro.desktop"
[Desktop Entry]
Version=1.0
Type=Application
Name=Stealth Clicker Pro
Comment=Cross-Platform Auto Clicker with Anti-Cheat Evasion
Exec=stealthclickerpro
Icon=stealthclickerpro
Terminal=false
Categories=Utility;Gaming;
EOF
  chmod 644 "$pkgdir/usr/share/applications/stealthclickerpro.desktop"
}
