#!/usr/bin/env bash
set -euo pipefail

: "${TARGET:?TARGET is required}"
: "${VERSION:?VERSION is required}"

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

TOMA_VERSION="$VERSION" cargo build --package toma --release --locked --target "$TARGET"

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

stem="toma-v${VERSION}-${TARGET}"
stage="$work/stage/$stem"
mkdir -p "$stage" dist

cp "target/$TARGET/release/toma" README.md LICENSE "$stage/"
COPYFILE_DISABLE=1 tar -czf "dist/${stem}.tar.gz" -C "$work/stage" "$stem"

(
  cd dist
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "${stem}.tar.gz" >"${stem}.tar.gz.sha256"
    sha256sum -c "${stem}.tar.gz.sha256"
  else
    shasum -a 256 "${stem}.tar.gz" >"${stem}.tar.gz.sha256"
    shasum -a 256 -c "${stem}.tar.gz.sha256"
  fi
)

unpack="$work/unpack"
mkdir -p "$unpack"
tar -xzf "dist/${stem}.tar.gz" -C "$unpack"
bin="$unpack/$stem/toma"

case "$TARGET" in
*-musl)
  info="$(file -b "$bin")"
  case "$info" in
  *"static-pie linked"* | *"statically linked"*) ;;
  *)
    echo "musl binary is not statically linked: $info" >&2
    exit 1
    ;;
  esac
  ;;
esac

actual="$("$bin" --version </dev/null)"
expected="toma $VERSION"
if [[ "$actual" != "$expected" ]]; then
  echo "wrong version: got '$actual', expected '$expected'" >&2
  exit 1
fi

trial=(init zsh)
if ! trial_out="$("$bin" "${trial[@]}" </dev/null)"; then
  echo "trial run failed" >&2
  exit 1
fi
if [[ -z "$trial_out" ]]; then
  echo "trial run produced no output" >&2
  exit 1
fi
