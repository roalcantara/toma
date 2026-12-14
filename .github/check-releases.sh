#!/usr/bin/env bash
set -euo pipefail

if ! command -v gh >/dev/null 2>&1; then
  echo "gh is required" >&2
  exit 1
fi

if ! releases="$(gh release list --repo roalcantara/toma --limit 1000 --json tagName --jq '.[].tagName')"; then
  echo "failed to list GitHub Releases for roalcantara/toma" >&2
  exit 1
fi

missing=0
while IFS= read -r tag; do
  [[ -z "$tag" ]] && continue
  if [[ "$tag" == "v0.0.1" ]]; then
    continue
  fi
  if ! grep -Fxq -- "$tag" <<<"$releases"; then
    echo "missing GitHub Release for tag $tag" >&2
    echo "repair with:" >&2
    echo "  gh release create $tag --repo roalcantara/toma --verify-tag --title $tag --notes-file <notes> dist/*.tar.gz dist/*.sha256" >&2
    missing=1
  fi
done < <(git tag -l 'v*')

exit "$missing"
