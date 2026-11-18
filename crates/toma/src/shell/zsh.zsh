# toma zsh hook — defines widget `_toma_ask` and binds `^X^X`.
# Runs no external process at shell startup.

# Append one line to the `TOMA_LOG` trace (the same file toma writes), when it is set.
_toma_log() {
  [[ -n ${TOMA_LOG:-} ]] || return 0
  print -r -- "${EPOCHREALTIME:-$EPOCHSECONDS} zsh[$$] $*" >>| "$TOMA_LOG"
}

_toma_ask() {
  emulate -L zsh
  setopt NO_XTRACE NO_VERBOSE

  local orig_buffer=$BUFFER
  local orig_cursor=$CURSOR
  local tmp="${TMPDIR:-/tmp}/toma.$$.${RANDOM}"
  local rc=0
  local entry key val
  local new_buffer="" has_buffer=0 scrollback=0
  local new_role="${TOMA_ROLE:-}" new_model="${TOMA_MODEL:-}"
  # Only the trace reads these: how tall zsh believes the prompt is, and where the widget started.
  [[ -n ${TOMA_LOG:-} ]] && _toma_log "widget start buffer=${(q+)BUFFER} cursor=$CURSOR keymap=$KEYMAP lines=$LINES columns=$COLUMNS" \
    "role=${TOMA_ROLE:-} model=${TOMA_MODEL:-} prompt_lines=${#${(%%)PS1}//[^$'\n']/}"

  {
    # Clear the current prompt input line in place so `⇒ ` replaces `❯ `
    # while leaving upper lines of a multi-line prompt (e.g. p10k) intact.
    print -n -- $'\r\e[0J' >/dev/tty

    command toma ask \
      --shell zsh \
      --line="$BUFFER" \
      --role="${TOMA_ROLE:-}" \
      --model="${TOMA_MODEL:-}" \
      --result="$tmp" \
      </dev/tty >/dev/tty
    rc=$?
    _toma_log "toma exited rc=$rc result_file=${${:-$tmp}:A}"

    if (( rc == 0 )) && [[ -f $tmp ]]; then
      while IFS= read -r -d '' entry; do
        key=${entry%%=*}
        val=${entry#*=}
        case $key in
          buffer)
            new_buffer=$val
            has_buffer=1
            ;;
          role)
            new_role=$val
            ;;
          model)
            new_model=$val
            ;;
          scrollback)
            [[ $val == "1" ]] && scrollback=1
            ;;
        esac
      done < "$tmp"

      # toma left its last line on the prompt's row. `zle -I` moves below it, and zle then redraws the
      # whole prompt there; `reset-prompt` would redraw in place, over that line and the rows above.
      # Call it before touching BUFFER, or its refresh writes the new buffer onto toma's line.
      (( scrollback )) && zle -I

      if (( has_buffer )); then
        BUFFER=$new_buffer
        CURSOR=$#BUFFER
        TOMA_ROLE=$new_role
        TOMA_MODEL=$new_model
      else
        BUFFER=$orig_buffer
        CURSOR=$orig_cursor
      fi
    else
      BUFFER=$orig_buffer
      CURSOR=$orig_cursor
    fi
  } always {
    [[ -e $tmp ]] && command rm -f -- "$tmp"
  }

  # Lig (IDE-style completion popup) reports every buffer change and would pop up on the command toma
  # just placed. Mark this buffer as already reported and close the popup; the next key reopens it.
  if (( ${+_lig_loaded} )) && [[ -n ${TTY:-} ]]; then
    _lig_last=$'\e]6973;B;'"${CURSOR};${BUFFER//[$'\a\e']/ }"$'\a'
    print -rn -- $'\e]6973;H\a' >$TTY
  fi

  [[ -n ${TOMA_LOG:-} ]] && _toma_log "widget end buffer=${(q+)BUFFER} role=${TOMA_ROLE:-} model=${TOMA_MODEL:-} scrollback=$scrollback"
  (( scrollback )) || zle reset-prompt
}

zle -N _toma_ask
bindkey -M emacs '^X^X' _toma_ask
bindkey -M viins '^X^X' _toma_ask
