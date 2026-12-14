# toma zsh plugin: loads the hook printed by `toma init zsh`, for zimfw and other managers that source this file.
#
# The hook comes from a cache, so a normal shell start runs no process. The cache's first line names the binary it came
# from: toma runs again only after that binary changes. See docs/adr/0006-zsh-plugin-hook-cache.md.

# The function returns 0 when the cache can be sourced. That happens outside it, so the hook's globals stay global.
if () {
  emulate -L zsh
  local bin=${commands[toma]-} cache=${XDG_CACHE_HOME:-$HOME/.cache}/toma/init.zsh
  local hook key cached_key=
  local -a mtime size

  # Not installed (yet): say nothing.
  [[ -n $bin ]] || return 1

  zmodload -F zsh/stat b:zstat && zstat -A mtime +mtime -- $bin && zstat -A size +size -- $bin
  key="# toma-init ${bin:A} $mtime $size"
  [[ -r $cache ]] && IFS= read -r cached_key <$cache
  [[ $cached_key == "$key" ]] && return 0

  if ! hook=$(command $bin init zsh </dev/null 2>/dev/null) || [[ -z $hook ]]; then
    print -ru2 -- 'toma: `toma init zsh` failed; run it to see why'
    return 1
  fi

  # Write a whole file, then rename it: shells starting together never source half a hook.
  {
    command mkdir -p -- ${cache:h} \
      && print -r -- $key$'\n'$hook >|$cache.$$ \
      && command mv -f -- $cache.$$ $cache
  } 2>/dev/null && return 0

  # No cache to write to: load the hook for this shell only.
  eval $hook
  return 1
}; then
  source ${XDG_CACHE_HOME:-$HOME/.cache}/toma/init.zsh
fi
