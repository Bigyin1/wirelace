#!/usr/bin/env bash
# Keep the full set of revisions used by the parser and preprocessor tests.
set -euo pipefail
cd "$(dirname "$0")/.."
root=corpus
mkdir -p corpus corpus-rtl
manifest=$(mktemp corpus/MANIFEST.XXXXXXXX)
trap 'rm -f -- "$manifest"' EXIT
fetch() {
  local repo=$1 revision=$2 name=${3:-${1##*/}}
  local dest=$root/$name
  if [[ ! -d "$dest" ]]; then
    git init -q "$dest"
    git -C "$dest" fetch --depth 1 "https://github.com/$repo.git" "$revision"
    git -C "$dest" checkout --detach FETCH_HEAD
  fi
  if [[ $(git -C "$dest" rev-parse HEAD) != "$revision" ]]; then
    echo "Unexpected checkout at $dest" >&2
    exit 1
  fi
  printf '%s\t%s\n' "$name" "$revision" >> "$manifest"
}
fetch pulp-platform/common_cells e73baaec2ca665cd80c3c384e9258e35242b829c
fetch openhwgroup/cva6 742dc82a0c706e0a3bfb98b709fd3ee06d50d12a
fetch lowRISC/ibex a896ef22777a40ad3f5a2a3b97fecd5116480c4c
fetch lowRISC/opentitan 478afb033bb2d3e62cb4c5dd097f578de461b2b5
fetch pulp-platform/axi 70b8e54fd460e3308e58be596ceb3566a6e3576e
fetch pulp-platform/FlooNoC c48b6456079b634ccce94231f619bf5990d18331
fetch pulp-platform/cheshire 6c6dd5e834347f72c7be31cd6c41021ec293c5b9
fetch pulp-platform/iDMA a6b1d6657c03998b6df0baf905d7babd006ba614
fetch pulp-platform/snitch_cluster 8142c0f2da6b08dd60f2169d15fb4079a9f44a76
fetch chipsalliance/uvm-verilator c68f035f9c8e965807082495c5a667729afe3aa8 uvm
mv "$manifest" corpus/MANIFEST

# Keep formatter coverage independent of the pinned parser coverage ratios.
root=corpus-rtl
manifest=$(mktemp corpus-rtl/MANIFEST.XXXXXXXX)
fetch chipsalliance/caliptra-rtl 078c5f06133cc31f4c5b192b1dc215796ee4781b
fetch chipsalliance/Cores-VeeR-EL2 164ab703483ff3848ec71fe04d9a352070478bab
fetch vortexgpgpu/vortex 8701b5374ca7a4201e5a903141e0cc8bed72dd67
fetch openhwfoundation/cv32e40p b353438ff469c030c89f6804f3b24a2852880e8b
fetch openhwfoundation/cvfpu e02e0ad8d9871d0ac3ba032151d9049141a2ea27
fetch pulp-platform/ara 56f1008049d98915a39aa068c1d3d0b6d9d25668
fetch black-parrot/black-parrot 4a2cef1cde1a5632b4c4879fe26a31c569c9ee80
mv "$manifest" corpus-rtl/MANIFEST
