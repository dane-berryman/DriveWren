#!/bin/bash
set -eu
cargo build --release --locked
mkdir -p dist work
stage=$(mktemp -d work/pkg.XXXXXX)
sh packaging/install.sh "$stage/deb/usr" host
mkdir "$stage/deb/DEBIAN"
cat >"$stage/deb/DEBIAN/control" <<END
Package: drivewren
Version: 0.1.0
Section: utils
Priority: optional
Architecture: amd64
Maintainer: WrenLuma <dane-berryman@users.noreply.github.com>
Depends: libgtk-4-1, libc6 (>= 2.39), pkexec, smartmontools, util-linux, xdg-utils, coreutils
Description: Read-only drive maintenance and reporting
END
dpkg-deb --root-owner-group --build "$stage/deb" dist/drivewren_0.1.0_amd64.deb
cargo generate-rpm --auto-req builtin
cp target/generate-rpm/*.rpm dist/
if [[ ${1:-} == --native-only ]]; then exit 0; fi
sh packaging/install.sh "$stage/AppDir/usr"
cp packaging/*.desktop packaging/*.svg "$stage/AppDir/"
ln -s usr/bin/drivewren "$stage/AppDir/AppRun"
ln -s com.wrenluma.drivewren.svg "$stage/AppDir/.DirIcon"
test -f work/runtime || curl -fsSL https://github.com/AppImage/type2-runtime/releases/download/continuous/runtime-x86_64 -o work/runtime
echo "617aa77314d57c8b8e4fae9c3f0b35af7b30d5529cb69e98f64f92510ed98a46  work/runtime" | sha256sum -c
image=dist/DriveWren-0.1.0-x86_64.AppImage
mksquashfs "$stage/AppDir" "$stage/app.squashfs" -all-root -noappend -quiet
cat work/runtime "$stage/app.squashfs" >"$image"
chmod +x "$image"
