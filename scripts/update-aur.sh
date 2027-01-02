#!/usr/bin/env bash
set -euo pipefail

: "${SOURCE_REPO:?}" "${RELEASE_TAG:?}"
[[ $SOURCE_REPO =~ ^[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+$ && $RELEASE_TAG =~ ^v[0-9]+\.[0-9]+\.[0-9]+$ ]] || {
  echo 'Invalid repository or release tag' >&2
  exit 1
}
version=${RELEASE_TAG#v}
archive="dist/express-todo-$RELEASE_TAG-linux-x86_64.tar.gz"
checksum=$(sha256sum "$archive" | cut -d ' ' -f 1)
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT

git clone ssh://aur@aur.archlinux.org/express-todo-bin.git "$work/aur"
cat > "$work/aur/PKGBUILD" <<PKGBUILD
# Maintainer: Express Todo contributors
pkgname=express-todo-bin
pkgver=$version
pkgrel=1
pkgdesc='An on-demand Todoist quick-add dialog'
arch=('x86_64')
url='https://github.com/$SOURCE_REPO'
license=('MIT')
depends=('dbus' 'fontconfig' 'gcc-libs' 'glibc' 'libxkbcommon' 'libxkbcommon-x11' 'wayland' 'libx11' 'libxcb')
optdepends=('wl-clipboard: capture selected text on Wayland' 'xclip: capture selected text on X11' 'gnome-keyring: Secret Service provider')
provides=('express-todo')
conflicts=('express-todo')
options=('!strip' '!debug')
source=("express-todo-v\$pkgver-linux-x86_64.tar.gz::\$url/releases/download/v\$pkgver/express-todo-v\$pkgver-linux-x86_64.tar.gz")
sha256sums=('$checksum')

package() {
  cd "\$srcdir/express-todo-v\$pkgver-linux-x86_64"
  install -Dm755 express-todo "\$pkgdir/usr/bin/express-todo"
  install -Dm644 packaging/express-todo.desktop "\$pkgdir/usr/share/applications/express-todo.desktop"
  install -Dm644 LICENSE "\$pkgdir/usr/share/licenses/\$pkgname/LICENSE"
  install -Dm644 packaging/hyprland-dismiss.lua "\$pkgdir/usr/share/doc/\$pkgname/hyprland-dismiss.lua"
  install -Dm644 packaging/hyprland.lua "\$pkgdir/usr/share/doc/\$pkgname/hyprland.lua"
}
PKGBUILD

# Generate metadata with Arch's makepkg, using the host UID to avoid root.
docker run --rm --user "$(id -u):$(id -g)" -e HOME=/tmp \
  -v "$work/aur:/pkg" -w /pkg archlinux:base-devel \
  makepkg --printsrcinfo > "$work/aur/.SRCINFO"
git -C "$work/aur" add PKGBUILD .SRCINFO
if git -C "$work/aur" diff --cached --quiet; then
  echo "AUR package is already up to date for $RELEASE_TAG"
  exit 0
fi
git -C "$work/aur" -c user.name='github-actions[bot]' \
  -c user.email='41898282+github-actions[bot]@users.noreply.github.com' \
  commit -m "Update express-todo-bin to $version"
git -C "$work/aur" push origin HEAD:master
