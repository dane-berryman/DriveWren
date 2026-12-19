#!/bin/sh
set -eu
root=$1
id=com.wrenluma.drivewren
install -Dm755 target/release/drivewren "$root/bin/drivewren"
install -Dm644 packaging/$id.desktop "$root/share/applications/$id.desktop"
install -Dm644 packaging/$id.svg "$root/share/icons/hicolor/scalable/apps/$id.svg"
install -Dm644 packaging/$id.metainfo.xml "$root/share/metainfo/$id.metainfo.xml"
install -Dm644 LICENSE "$root/share/licenses/drivewren/LICENSE"
if [ "${2:-}" = host ]; then
 install -Dm755 target/release/drivewren-reader "$root/lib/drivewren/drivewren-reader"
fi
