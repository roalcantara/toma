# toma zsh hook — defines widget `_toma_ask` and binds `^X^X`.
# Runs no external process at shell startup.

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

  if (( scrollback )); then
    zle -I
  fi
  zle reset-prompt
}

zle -N _toma_ask
bindkey -M emacs '^X^X' _toma_ask
bindkey -M viins '^X^X' _toma_ask
