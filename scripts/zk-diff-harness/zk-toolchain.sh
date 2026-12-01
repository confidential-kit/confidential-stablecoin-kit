#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0
#
# Install the pinned Noir/Barretenberg toolchain into a project-local directory, verifying every
# download against a pinned SHA-256 BEFORE it is unpacked. Never touches ~/.nargo or ~/.bb.
#
#   eval "$(scripts/zk-diff-harness/zk-toolchain.sh)"                       # profile "oz" (default)
#   eval "$(scripts/zk-diff-harness/zk-toolchain.sh --profile nethermind)"
#   scripts/zk-diff-harness/zk-toolchain.sh --check                         # no network: report what is installed
#
# Profiles (see pins/zk-diff-harness/toolchain.json, ZKD-003/ZKD-004):
#   oz          nargo 1.0.0-beta.11 + bb 0.87.0   what OZ CI uses and what produced the committed VKs
#   nethermind  nargo 1.0.0-beta.9  + bb 0.87.0   what Nethermind's verifier and Perch document
#
# Options:  --profile NAME   --dir DIR   --check   -h|--help
# Env:      ZKD_TOOLCHAIN_DIR (default: <project>/.toolchain, git-ignored)
# Stdout:   `export NARGO=... BB=...` lines only; all progress goes to stderr.
#
# The hashes below are a second copy of pins/zk-diff-harness/toolchain.json. A unit test in sik-zkd-core fails
# if the two differ (cargo test -p sik-zkd-core toolchain_script_agrees_with_pins_json).
# Pattern (pinned hash, fetch, verify, then unpack) follows stellar-registry/perch
# scripts/zk-toolchain.sh; this file is written independently and no code was copied.
set -euo pipefail

profile="oz"
check_only=0
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
dir="${ZKD_TOOLCHAIN_DIR:-$root/.toolchain}"

while [ $# -gt 0 ]; do
  case "$1" in
    -h|--help) sed -n '3,20p' "$0" | sed 's/^# \{0,1\}//'; exit 0 ;;
    --profile) profile="${2:?--profile needs a value}"; shift 2 ;;
    --dir) dir="${2:?--dir needs a value}"; shift 2 ;;
    --check) check_only=1; shift ;;
    *) echo "zk-toolchain: unknown option: $1" >&2; exit 2 ;;
  esac
done

case "$profile" in
  oz)         nargo_version="1.0.0-beta.11"; bb_version="0.87.0" ;;
  nethermind) nargo_version="1.0.0-beta.9";  bb_version="0.87.0" ;;
  *) echo "zk-toolchain: unknown profile '$profile' (oz | nethermind)" >&2; exit 2 ;;
esac

case "$(uname -s)-$(uname -m)" in
  Linux-x86_64)  platform="linux-x86_64" ;;
  Darwin-arm64)  platform="darwin-arm64" ;;
  Darwin-x86_64) platform="darwin-x86_64" ;;
  *) echo "zk-toolchain: no pinned bb 0.87.0 build for $(uname -s)-$(uname -m)" >&2; exit 1 ;;
esac

# resolve TOOL VERSION PLATFORM  ->  sets $asset and $sha256
resolve() {
  case "$1:$2:$3" in
    nargo:1.0.0-beta.9:linux-x86_64)
      asset="nargo-x86_64-unknown-linux-gnu.tar.gz"
      sha256="7a7fce332e72a5e81b20570ccdcb8f2b1dfea86e3c724910ddc3133c838a09a2"
      ;;
    nargo:1.0.0-beta.9:darwin-arm64)
      asset="nargo-aarch64-apple-darwin.tar.gz"
      sha256="50203fcdc9b987aa9b470f776bd497914893c0d39ae5bc09d320b6c5511fde91"
      ;;
    nargo:1.0.0-beta.9:darwin-x86_64)
      asset="nargo-x86_64-apple-darwin.tar.gz"
      sha256="4b4bb88b777f720891068c15a1594094168a0ed4f215521858b7a338562929bc"
      ;;
    nargo:1.0.0-beta.11:linux-x86_64)
      asset="nargo-x86_64-unknown-linux-gnu.tar.gz"
      sha256="89a014fd3058a059d1bfaf99cd9891eb948a093ec31314a9cf0473488f547795"
      ;;
    nargo:1.0.0-beta.11:darwin-arm64)
      asset="nargo-aarch64-apple-darwin.tar.gz"
      sha256="5c0613290be728fcb314a480578a60e0a11cd192d249d08ded44bee7c5eea142"
      ;;
    nargo:1.0.0-beta.11:darwin-x86_64)
      asset="nargo-x86_64-apple-darwin.tar.gz"
      sha256="abfa9dfa1a58b10a1006dd2eabfdb19eba5697df5ca26e1707eaa1b0adfa8ff7"
      ;;
    bb:0.87.0:linux-x86_64)
      asset="barretenberg-amd64-linux.tar.gz"
      sha256="829b714287085ff4562ba2c64f9c8128463650d833bdd1db5d5a33471dcd67cb"
      ;;
    bb:0.87.0:darwin-arm64)
      asset="barretenberg-arm64-darwin.tar.gz"
      sha256="29007919d4badea047f660f55bcbc38acd6e88f07722cc63f84baec816be1751"
      ;;
    bb:0.87.0:darwin-x86_64)
      asset="barretenberg-amd64-darwin.tar.gz"
      sha256="a996534031c898b65123197979284aa92bd377c1ebc13318a82476a82f9cc781"
      ;;
    *) echo "zk-toolchain: no pin for $1 $2 on $3" >&2; exit 1 ;;
  esac
}

url_for() { # TOOL VERSION ASSET
  case "$1" in
    nargo) echo "https://github.com/noir-lang/noir/releases/download/v$2/$3" ;;
    bb)    echo "https://github.com/AztecProtocol/aztec-packages/releases/download/v$2/$3" ;;
  esac
}

file_sha256() {
  if command -v sha256sum >/dev/null 2>&1; then sha256sum "$1" | cut -d' ' -f1
  else shasum -a 256 "$1" | cut -d' ' -f1; fi
}

fetch_verified() { # URL WANT_SHA DEST_DIR
  local url="$1" want="$2" dest="$3" tmp got
  tmp="$(mktemp "${TMPDIR:-/tmp}/zkd-dl.XXXXXX")"
  trap 'rm -f "$tmp"' RETURN
  echo "zk-toolchain: downloading $url" >&2
  curl -fsSL "$url" -o "$tmp"
  got="$(file_sha256 "$tmp")"
  if [ "$got" != "$want" ]; then
    echo "zk-toolchain: CHECKSUM MISMATCH for $url" >&2
    echo "  got  $got" >&2
    echo "  want $want" >&2
    exit 1
  fi
  mkdir -p "$dest"
  tar -xzf "$tmp" -C "$dest"
}

nargo_bin="$dir/nargo-$nargo_version/nargo"
bb_bin="$dir/bb-$bb_version/bb"

if [ "$check_only" -eq 1 ]; then
  status=0
  for pair in "nargo:$nargo_bin" "bb:$bb_bin"; do
    name="${pair%%:*}"; bin="${pair#*:}"
    if [ -x "$bin" ]; then echo "$name: $("$bin" --version 2>&1 | head -n1)  ($bin)" >&2
    else echo "$name: NOT INSTALLED (expected at $bin)" >&2; status=1; fi
  done
  exit "$status"
fi

if [ ! -x "$nargo_bin" ]; then
  resolve nargo "$nargo_version" "$platform"
  fetch_verified "$(url_for nargo "$nargo_version" "$asset")" "$sha256" "$dir/nargo-$nargo_version"
fi
if [ ! -x "$bb_bin" ]; then
  resolve bb "$bb_version" "$platform"
  fetch_verified "$(url_for bb "$bb_version" "$asset")" "$sha256" "$dir/bb-$bb_version"
fi

"$nargo_bin" --version 2>&1 | grep -qF "nargo version = $nargo_version" ||
  { echo "zk-toolchain: $nargo_bin is not nargo $nargo_version" >&2; exit 1; }
"$bb_bin" --version 2>&1 | grep -qF "$bb_version" ||
  { echo "zk-toolchain: $bb_bin is not bb $bb_version" >&2; exit 1; }

echo "zk-toolchain: profile=$profile nargo=$nargo_version bb=$bb_version ($platform)" >&2
printf 'export NARGO=%q\nexport BB=%q\nexport ZKD_TOOLCHAIN_PROFILE=%q\n' "$nargo_bin" "$bb_bin" "$profile"
