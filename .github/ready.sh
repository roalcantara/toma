#!/usr/bin/env bash
set -euo pipefail

# Keep this list identical to jobs.ready.needs in .github/workflows/ci.yml.
required=(linux macos install build)

if ! command -v jq >/dev/null 2>&1; then
  echo "jq is required" >&2
  exit 1
fi

if ! printf '%s' "${NEEDS:-}" | jq -e 'type == "object"' >/dev/null 2>&1; then
  echo "NEEDS must be a JSON object" >&2
  exit 1
fi

build_optional="${BUILD_OPTIONAL:-false}"
blocked=0

check_job() {
  local result
  result="$(printf '%s' "$NEEDS" | jq -r --arg job "$job" 'if has($job) then (if (.[$job] | type) == "object" then (.[$job].result // "null") else "invalid" end) else "missing" end')"
  if [[ "$result" == "success" ]]; then
    return 0
  fi
  if [[ "$job" == "build" && "$result" == "skipped" && "$build_optional" == "true" ]]; then
    return 0
  fi
  echo "$job: $result" >&2
  blocked=1
}

for job in "${required[@]}"; do
  check_job
done

while IFS= read -r job; do
  [[ -z "$job" ]] && continue
  seen=0
  for req in "${required[@]}"; do
    if [[ "$req" == "$job" ]]; then
      seen=1
      break
    fi
  done
  if [[ "$seen" -eq 0 ]]; then
    check_job
  fi
done < <(printf '%s' "$NEEDS" | jq -r 'keys[]')

exit "$blocked"
