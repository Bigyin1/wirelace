#!/usr/bin/env bash
# Package the executable shipped by maturin, without a Python runtime.
set -euo pipefail
platform=${1:?expected a platform}
wheel=${2:?expected a wheel}
out=${3:?expected an output directory}
root=$(cd "$(dirname "$0")/.." && pwd)
case "$platform" in
  linux-x86_64|linux-aarch64|centos7-x86_64|musl-x86_64|musl-aarch64|macos-aarch64) exe=wirelace ;;
  windows-x64) exe=wirelace.exe ;;
  *) echo "Unexpected platform: $platform" >&2; exit 1 ;;
esac
filename=$(basename "$wheel")
version=${filename#wirelace-}
version=${version%%-*}
[[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]
dir=wirelace-$version-$platform
stage=$(mktemp -d)
trap 'rm -rf -- "$stage"' EXIT
mkdir -p "$stage/$dir" "$out"
unzip -p "$wheel" "wirelace-$version.data/scripts/$exe" > "$stage/$dir/$exe"
test -s "$stage/$dir/$exe"
chmod 755 "$stage/$dir/$exe"
cp "$root"/LICENSE-{MIT,APACHE} "$root/README.md" "$stage/$dir/"
COPYFILE_DISABLE=1 tar -czf "$out/$dir.tar.gz" -C "$stage" "$dir"
