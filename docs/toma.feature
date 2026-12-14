# The full behaviour of toma, brought in line with the v1 (D9) design.
#
# Precedence for v1: docs/design.feature wins, then DESIGN.md, then this file. Where they differ, this one is wrong.
# What those two leave out on purpose, since no design choice depends on it, is here: how the model's output is
# cleaned, how the thinking level is resolved, config files, other backends, what leaves the machine, the trace,
# temporary files, shell history, and the line-editing keys.
#
# The Background mirrors the owner's real setup: no toma config file, so the built-in backends, with fm as the
# default, and omp's own settings as omp reports them.
#
# Tags: @safety never broken by any proposal · @planned agreed, not built yet

Feature: Turn plain English into an editable shell command, inline at the prompt
  As a keyboard-first developer working in zsh
  I want to describe a command in plain English and get it onto my prompt line
  So that I can review, edit and run it myself, without leaving my shell or wasting screen space and time

    Background:
      Given the owner's setup: Ghostty 1.4, zsh 5.9, Powerlevel10k, Lig, and the Catppuccin Mocha theme
        And there are two backends: "fm", Apple's on-device model and the default, and "omp", which falls back between
            models on its own
        And fm has one model and no roles
        And omp's roles to choose from are "smol, default, slow", in that order
        And omp's models to choose from are, in this order:
          | model                               |
          | github-copilot/mai-code-1.1-flash   |
          | google-antigravity/gemini-3.8-flash |
          | opencode-zen/deepseek-v4-flash      |
          | deepseek/deepseek-v4-flash          |
          | opencode-zen/deepseek-v4-pro        |
          | deepseek/deepseek-v4-pro            |
        And omp's "cycleOrder" is "smol, default, slow"
        And omp's "enabledModels" is empty
        And omp's "modelRoles" are:
          | role    | model                                  |
          | advisor | google-antigravity/gemini-3.8-flash    |
          | default | github-copilot/mai-code-1.1-flash:high |
          | task    | opencode-zen/deepseek-v4-flash         |
        And omp's "retry.fallbackChains" are:
          | role    | fallbacks                                                                                       |
          | default | opencode-zen/deepseek-v4-flash, deepseek/deepseek-v4-flash, google-antigravity/gemini-3.8-flash |
          | smol    | opencode-zen/deepseek-v4-flash, deepseek/deepseek-v4-flash, google-antigravity/gemini-3.8-flash |
          | slow    | opencode-zen/deepseek-v4-pro, deepseek/deepseek-v4-pro, google-antigravity/gemini-3.8-flash     |
          | plan    | opencode-zen/deepseek-v4-pro, deepseek/deepseek-v4-pro, google-antigravity/gemini-3.8-flash     |

  Rule: Safety limits every session

    @safety
    Scenario: toma never runs a command
       When toma closes, by any path
       Then nothing toma suggested has been executed
        And any command it placed is on the zsh line, ready to edit

    @safety
    Scenario Outline: The whole command is visible before it can be accepted
      Given a suggestion is longer than the terminal is wide
        And toma is open <where>
       Then every character of the command is visible before the user accepts it

      Examples:
        | where                                                                     |
        | with room below                                                           |
        | on the last rows of the terminal, so the screen scrolls up to make room  |
        | in a window too short for everything toma would show                     |

    @safety
    Scenario: A suggestion that cannot be shown whole cannot be accepted
      Given the window is too short to show the whole suggestion, even with everything else folded away
       When the user presses "⌃Enter"
       Then nothing is placed on the zsh line
        And the user is told that the window is too short

    @safety
    Scenario: The user's history above toma is never overwritten
       When toma draws, grows or shrinks
       Then the scrollback above toma's own rows is left untouched

    @safety
    Scenario: A crash restores the shell line
      Given the zsh line held "ls" when the user pressed "⌃X⌃X"
        And the user has since typed the request "show the 5 biggest files under config, human sizes"
       When toma crashes
       Then the terminal works normally again
        And the zsh line holds "ls" again

    @safety
    Scenario Outline: Leaving without accepting restores the shell line
      Given the zsh line held "<before>" when the user pressed "⌃X⌃X"
        And the user has since typed the request "show the 5 biggest files under config, human sizes"
       When toma is closed by the user without accepting
       Then the zsh line holds "<before>" again

      Examples:
        | before |
        |        |
        | ls     |

    @safety @planned
    Scenario: Nothing typed is lost on leaving
      Given the user has typed a request
       When toma closes without accepting, by any path
       Then the request is saved to the request history first, so it can be recalled later

    @safety
    Scenario: Requests stay out of shell history
       When the user asks, accepts, or leaves toma
       Then the plain-English request is not written to shell history

    @safety
    Scenario: Shell start shows nothing and runs nothing
      Given toma is loaded by its zsh plugin
        And the toma binary has not changed since the last shell started
       When a new shell starts
       Then no toma or omp process runs until the user presses "⌃X⌃X"
        And Lig's popup does not open under the new prompt until the user types

    Scenario: The first shell after toma changes refreshes the hook
      Given toma is loaded by its zsh plugin
        And the toma binary has changed since the last shell started
       When a new shell starts
       Then "toma init zsh" runs once and its hook is cached
        And the next shell runs no toma process

  Rule: The keymap

    Scenario Outline: What each key does
      Given <state>
       When the user presses "<key>"
       Then <result>

      Examples: Opening, asking and browsing
        | state                                                                    | key       | result                                                                  |
        | the zsh line holds "ls"                                                  | ⌃X⌃X      | toma opens with "ls" as the request, ready to edit                      |
        | the zsh line is empty                                                    | ⌃X⌃X      | toma opens with an empty request                                        |
        | the request is empty                                                     | Enter     | nothing happens                                                         |
        | the request holds "show the 5 biggest files under config, human sizes"   | Enter     | an ask starts with the backend, role and model in use                   |
        | a fresh suggestion is shown and the request is unedited                  | Enter     | nothing is sent, and the user is told how to accept or refine           |
        | a suggestion is shown and the user has edited the request                | Enter     | a new ask starts that refines the shown suggestion                      |
        | an ask is running                                                        | Enter     | the running ask stops and a new one starts                              |
        | an error is shown                                                        | Enter     | a new ask starts for the current request                                |
        | alternative 1 of 3 is shown                                              | Tab       | alternative 2 is shown, and no ask is sent                              |
        | alternative 3 of 3 is shown                                              | Tab       | alternative 1 is shown, and no ask is sent                              |
        | alternative 1 of 3 is shown                                              | Shift-Tab | alternative 3 is shown, and no ask is sent                              |
        | alternative 1 of 3 is shown and the user has edited the request          | Tab       | alternative 2 is shown, and no ask is sent                              |
        | there is no suggestion                                                   | Tab       | nothing happens                                                         |
        | there is no suggestion                                                   | Shift-Tab | nothing happens                                                         |
        | reasoning has streamed and is not shown in full                          | ⌃⇧O       | the full reasoning is shown                                             |
        | the full reasoning is shown                                              | ⌃⇧O       | it is hidden, and toma stays open                                       |
        | no reasoning has streamed                                                | ⌃⇧O       | nothing happens                                                         |

      Examples: Switching backend
        | state                                                                    | key       | result                                                                  |
        | the backend is "fm" and a suggestion is shown                            | ⌃!        | the backend is "omp", its model and role are shown, no ask is sent, and the suggestion stays but can no longer be accepted |
        | the backend is "omp"                                                     | ⌃!        | the backend is "fm", and no model or role is shown                      |
        | the backend is "fm"                                                      | ⌃@        | nothing happens, and the user is in no doubt why                        |
        | the backend is "fm"                                                      | ⌃#        | nothing happens, and the user is in no doubt why                        |
        | the user switched the backend since the last ask                         | Enter     | the new ask uses the new backend                                        |

      Examples: Switching model and role, with omp
        | state                                                                                  | key | result                                                                                                       |
        | the model is "github-copilot/mai-code-1.1-flash", the role "smol", and a suggestion is shown | ⌃@  | the model is "google-antigravity/gemini-3.8-flash", the role is still "smol", no ask is sent, and the user notices the change |
        | the model is "deepseek/deepseek-v4-pro"                                                | ⌃@  | the model is "github-copilot/mai-code-1.1-flash"                                                             |
        | there is only one model                                                                | ⌃@  | nothing happens, and the user is in no doubt why                                                             |
        | the role is "smol", the model "github-copilot/mai-code-1.1-flash", and a suggestion is shown | ⌃#  | the role is "default", the model is unchanged, no ask is sent, and the user notices the change               |
        | the role is "slow"                                                                     | ⌃#  | the role is "smol"                                                                                           |
        | there is only one role                                                                 | ⌃#  | nothing happens, and the user is in no doubt why                                                             |
        | the user switched model or role since the last ask                                     | Enter | the new ask uses the new model and role                                                                    |

      Examples: Stopping and hiding
        | state                                                                    | key       | result                                                                  |
        | an ask is running                                                        | Esc       | the ask stops, and the focus is in the request                          |
        | an ask is running                                                        | ⌃C        | the ask stops                                                           |
        | the full reasoning is shown                                              | Esc       | it is hidden, and toma stays open                                       |
        | an error is shown                                                        | Esc       | it is hidden, and toma stays open with the request as typed             |
        | a notice or alert is shown                                               | Esc       | it is hidden, and toma stays open                                       |

      @safety
      Examples: Accepting and leaving
        | state                                                                    | key       | result                                                                  |
        | the suggestion shown is fresh and shows "du -sh config/* \| sort -hr \| head -n 5" | ⌃Enter | toma closes, and the zsh line holds "du -sh config/* \| sort -hr \| head -n 5" with the cursor at its end |
        | the suggestion shown is not fresh                                        | ⌃Enter    | nothing is placed on the zsh line, toma stays open, and the user is told why |
        | nothing runs or is open, and the request is empty                        | Esc       | toma closes, and the zsh line is as it was before "⌃X⌃X"                |
        | nothing runs or is open, and the request holds text                      | Esc       | toma asks for a second "Esc" to leave                                   |
        | toma asked for a second "Esc" less than about 2 seconds ago              | Esc       | toma closes, and the zsh line is as it was before "⌃X⌃X"                |
        | nothing is running and the request holds text                            | ⌃C        | toma closes at once, without asking, and the zsh line is as it was before "⌃X⌃X" |

      @planned
      Examples: Planned
        | state                                                                    | key       | result                                                                  |
        | the user is typing the request                                           | ⌥Enter    | the request gains a line, and no ask is sent                            |
        | the cursor is on the 2nd of 3 request lines                              | ↑         | the cursor moves to the 1st line                                        |
        | the cursor is on the 2nd of 3 request lines                              | ↓         | the cursor moves to the 3rd line                                        |
        | the cursor is on the request's first line and there are past requests    | ↑         | the previous request fills the request                                  |
        | the autocomplete list is open                                            | ↑         | the selection moves up in the list                                      |
        | the autocomplete list is open                                            | ⌃P        | the selection moves up in the list                                      |
        | the autocomplete list is open                                            | ↓         | the selection moves down in the list                                    |
        | the autocomplete list is open                                            | ⌃N        | the selection moves down in the list                                    |
        | the autocomplete list is open                                            | Enter     | the selected item is completed into the request, and no ask is sent     |
        | the autocomplete list is open                                            | Tab       | the selected item is completed into the request, and nothing is browsed |
        | the autocomplete list is open                                            | Esc       | the list closes, and toma stays open                                    |
        | a history hint is shown and the cursor is at the very end of the request | →         | the hint becomes part of the request                                    |
        | a history hint is shown and the cursor is at the very end of the request | End       | the hint becomes part of the request                                    |

    Scenario: The user can tell which keys work right now
       When the user is in toma, in any state
       Then they can find out which keys work right now, without leaving toma or losing their place
        And no key that would do nothing right now looks as if it would work

    Scenario: The key row lasts for the session
      Given the user pressed "⌃⇧K" to show the key row
       When the user opens toma again in the same shell
       Then the key row is still shown
        And "⌃⇧K" hides it again

    Scenario: The second Esc expires
      Given toma asked for a second "Esc" to leave
       When about 2 seconds pass without one
       Then toma stays open and no longer asks

  Rule: Opening toma

    Scenario: What the user can tell once toma is open
       When toma opens
       Then the user can tell which backend, model and role are in use
        And the user's prompt above stays in place

    @planned
    Scenario: toma opens with no visible pause
       When the user presses "⌃X⌃X"
       Then toma is open at once and the user can type immediately
        And the user can tell whether the model and role shown are still loading, from the last run, or confirmed
        And once omp's settings arrive, what is shown changes only if they differ

    Scenario Outline: Which backend toma opens with
      Given the user switched to the backend "omp", then closed toma
       When the user opens toma <where>
       Then the backend in use is "<backend>"

      Examples:
        | where                 | backend |
        | again, in that shell  | omp     |
        | in a new shell        | fm      |

    Scenario: With fm there is nothing else to pick
       When the backend in use is "fm"
       Then no model or role is shown
        And the user can tell that the suggestions come from the on-device model

    Scenario Outline: Which model and role toma opens with
      Given the user switched to omp, the role "slow" and the model "deepseek/deepseek-v4-pro", then closed toma
       When the user opens toma <where>
       Then the role in use is "<role>" and the model in use is "<model>"

      Examples:
        | where                 | role | model                             |
        | again, in that shell  | slow | deepseek/deepseek-v4-pro          |
        | in a new shell        | smol | github-copilot/mai-code-1.1-flash |

    Scenario: The roles are omp's cycle order
       When the user switches to omp
       Then the roles to choose from are "smol, default, slow", in that order

    Scenario: The models are gathered from omp's roles and fallback chains
      Given omp's "enabledModels" is empty
       When the user switches to omp
       Then the models to choose from are, in this order:
          | model                               |
          | github-copilot/mai-code-1.1-flash   |
          | google-antigravity/gemini-3.8-flash |
          | opencode-zen/deepseek-v4-flash      |
          | deepseek/deepseek-v4-flash          |
          | opencode-zen/deepseek-v4-pro        |
          | deepseek/deepseek-v4-pro            |
        And each model is offered once, without a thinking suffix
        And provider wildcards such as "google/*" are not offered

    Scenario: Enabled models replace the gathered list
      Given omp's "enabledModels" is "deepseek/deepseek-v4-flash, deepseek/deepseek-v4-pro:high"
       When the user switches to omp
       Then the models to choose from are "deepseek/deepseek-v4-flash, deepseek/deepseek-v4-pro" only

    Scenario: An empty cycle order still offers three roles
      Given omp's "cycleOrder" is empty
       When the user switches to omp
       Then the roles to choose from are "smol, default, slow"

    Scenario: The first choice in a shell starts from the start role
      Given the backend in use is "omp"
        And the shell has not chosen a role or model yet
       When the user opens toma
       Then the role in use is "smol"
        And the model in use is "github-copilot/mai-code-1.1-flash", the model of omp's "default" role, since "smol" has none

  Rule: The request

    Scenario Outline: Editing the request never sends anything new
       When the user <edits>
       Then <lands>
        And nothing new is sent to the model

      Examples:
        | edits                                    | lands                                                     |
        | edits the request while an ask is running | the edit is kept, and the running ask keeps running      |
        | pastes text that holds newlines          | the whole text, newlines included, lands in the request   |

    Scenario Outline: Standard line-editing keys
      Given the request is "show the biggest files" with the cursor at its end
       When the user presses "<key>"
       Then <effect>

      Examples:
        | key       | effect                                         |
        | ⌃A / Home | the cursor moves to the start of the request   |
        | ⌃E / End  | the cursor moves to the end of the request     |
        | ⌃U        | the text before the cursor is deleted          |
        | ⌃K        | the text after the cursor is deleted           |
        | ⌃W / ⌥⌫   | the word before the cursor is deleted          |
        | ⌥B / ⌥F   | the cursor moves back or forward by one word   |
        | ⌃← / ⌥←   | the cursor moves back by one word              |
        | ⌃→ / ⌥→   | the cursor moves forward by one word           |

    @planned
    Scenario: The request can span several lines
       When the user presses "⌥Enter" in the request
       Then the request continues on a new line, and no ask is sent

    @planned
    Scenario: Line keys act on the current line of a multi-line request
      Given the request has 3 lines and the cursor is on the 2nd
       When the user presses "⌃U" or "⌃K"
       Then only the 2nd line is edited

    @planned
    Scenario Outline: Input aids
       When the user <types>
       Then <aid>

      Examples:
        | types                                           | aid                                                      |
        | types "@" in the request                        | a list of files to complete opens                        |
        | types "/" in the request                        | a list of skills to complete opens                       |
        | types "#" in the request                        | a list of commands to complete opens                     |
        | types a request like one they asked before      | toma hints at how that past request continues            |

  Rule: Thinking

    Scenario: The user can follow an ask while it runs
      Given an ask is running with "github-copilot/mai-code-1.1-flash"
       Then the user can tell that toma is working, for how long, and what the model is reasoning about right now

    Scenario: The full reasoning is available on demand
      Given the current ask has streamed reasoning
       When the user presses "⌃⇧O"
       Then the full reasoning is shown
        And pressing "⌃⇧O" again or "Esc" hides it, without leaving toma

    Scenario: With fm there is no reasoning to follow
      Given the backend in use is "fm"
       When an ask runs
       Then the user can tell that the on-device model gives no reasoning
        And toma stays open and the request editable

    @planned
    Scenario: The user can tell which model is answering after a fallback
      Given an ask is running with "github-copilot/mai-code-1.1-flash"
       When omp falls back to "opencode-zen/deepseek-v4-flash"
       Then the user can tell that it is the one answering

  Rule: The suggestion

    Scenario: The best alternative comes first
      Given an ask returned 5 alternatives, best first
       Then the first alternative is shown
        And the user can tell it is 1 of 5

    Scenario: toma's area fits the suggestion shown
      Given a long suggestion is shown, wrapped over several rows
       When the user browses to a shorter alternative
       Then toma's area shrinks to fit it, and grows again for a longer one

    Scenario: A suggestion never looks like something the user typed
       When a suggestion is shown
       Then it cannot be mistaken for the request or for a command on the zsh line
        And it looks the same whether or not it can still be accepted

    @planned
    Scenario: A multi-line suggestion keeps its newlines
      Given a suggestion spans 3 lines
       When the user accepts it
       Then the zsh line holds the same 3 lines

    Scenario Outline: Cleaning the model's output into alternatives
       When the backend returns "<raw line>"
       Then the alternative offered is "<command>"

      Examples:
        | raw line           | command         |
        | 1. du -sh config/* | du -sh config/* |
        | 2) ls -la          | ls -la          |
        | $ git status       | git status      |
        | `fd . config`      | fd . config     |

    Scenario: Fences, blank lines and duplicates are dropped
       When the backend returns a fenced block holding the same command twice and a blank line
       Then exactly one alternative is offered

    Scenario: No more than five alternatives are kept
       When the backend returns 8 distinct commands
       Then 5 alternatives are offered

  Rule: Tab and Shift-Tab only browse the alternatives of one reply

    Scenario Outline: Browsing wraps around
      Given a reply with 3 alternatives is showing alternative <from>
       When the user presses "<key>"
       Then alternative <to> is shown
        And no ask is sent

      Examples:
        | from | key       | to |
        | 1    | Tab       | 2  |
        | 3    | Tab       | 1  |
        | 1    | Shift-Tab | 3  |

    Scenario: Browsing with an edited request still only browses
      Given a suggestion is shown and the user has edited the request
       When the user presses "Tab"
       Then the next alternative is shown and no ask is sent

  Rule: The last suggestion stays on screen, and only a fresh one can be accepted

    # A suggestion is fresh while it answers the latest ask, that ask did not fail, and since then the request was
    # not edited and the backend was not switched. toma never accepts a stale suggestion.

    Scenario Outline: The last suggestion stays while the user carries on
      Given a suggestion is shown
       When <event>
       Then the last suggestion is still shown

      Examples:
        | event                                |
        | the user edits the request           |
        | the user switches the model or role  |
        | the user switches the backend        |
        | a new ask is running                 |
        | the user stops the new ask           |
        | the new ask fails                    |

    Scenario Outline: When the suggestion shown is not fresh
      Given <state>
       Then the suggestion shown, if any, is not fresh
        And the user can tell that "⌃Enter" would accept nothing

      Examples:
        | state                                                    |
        | no ask has been made                                     |
        | a new ask is still running while the last suggestion is shown |
        | the latest ask failed while an older suggestion is shown  |
        | the user edited the request since the suggestion arrived  |
        | the user switched the backend since the suggestion arrived |

    Scenario: Accepting a fresh suggestion
      Given the latest ask answered with "du -sh config/* | sort -hr | head -n 5"
        And that alternative is shown and fresh
       When the user presses "⌃Enter"
       Then toma closes
        And the zsh line holds "du -sh config/* | sort -hr | head -n 5" with the cursor at its end

    Scenario: Accept is offered only while the suggestion is fresh
      Given a fresh suggestion is shown
       Then "⌃Enter" in the gutter looks as if it would accept
      Given a stale suggestion is shown
       Then "⌃Enter" in the gutter looks as if it would accept nothing
        And pressing it only shows a toast

    Scenario: An alternative from a replaced ask never becomes the current one
      Given ask 1 was replaced by ask 2
       When ask 1 returns alternatives
       Then they are not offered as the suggestion to ask 2

    @safety
    Scenario: Shell metacharacters reach the zsh line byte for byte
      Given the shown command holds quotes, "$", backticks and a leading hyphen
       When the user accepts it
       Then the zsh line holds exactly that command, unevaluated

  Rule: Esc and ⌃C stop first, then leave

    Scenario Outline: Stopping a running ask
      Given a suggestion is shown and a new ask is running
       When the user presses "<key>"
       Then the ask and every process it started are stopped
        And the last suggestion is still shown
        And toma stays open with the request as typed and the focus in it

      Examples:
        | key |
        | Esc |
        | ⌃C  |

    Scenario Outline: Esc closes what is open before it leaves
      Given no ask is running
        And <open> is shown
       When the user presses "Esc"
       Then it is hidden
        And toma stays open

      Examples:
        | open                  |
        | the full reasoning    |
        | an error              |
        | a notice or alert     |
        | the autocomplete list |

    Scenario: ⌃C with nothing running leaves at once
      Given no ask is running and the request holds text
       When the user presses "⌃C"
       Then toma closes without asking
        And the zsh line is as it was before "⌃X⌃X"

    Scenario: Esc with an empty request leaves at once
      Given no ask is running, nothing is open and the request is empty
       When the user presses "Esc"
       Then toma closes and the zsh line is as it was before "⌃X⌃X"

    Scenario: Leaving with typed text needs a second Esc
      Given no ask is running, nothing is open and the request holds text
       When the user presses "Esc"
       Then toma asks for a second "Esc" to leave
        And a second "Esc" within about 2 seconds closes toma, with the zsh line as it was before "⌃X⌃X"

  Rule: Errors are explained and keep the user in toma

    Scenario Outline: Explaining what went wrong
       When <cause>
       Then the user can tell that something went wrong and why: "<reason>"
        And the user can read the whole message on demand
        And the user stays in toma with the request as typed

      Examples: An ask fails
        | cause                                                             | reason                         |
        | every model in omp's fallback chain hits a usage cap during an ask | 429 usage limit                |
        | omp answers an ask with no usable command                         | no command returned            |
        | no answer arrives within 30 seconds                               | timed out                      |
        | omp stops before answering                                        | backend ended without response |

      Examples: toma meets a problem
        | cause                                                             | reason                         |
        | the user asks with omp while "omp" is not on PATH                 | omp not found                  |
        | the user opens toma while its config file is broken               | what is wrong in the config    |
        | the user asks with fm while its licence is not accepted           | fm license not accepted        |
        | the user asks with fm while Apple Intelligence is off             | fm not available               |

    Scenario: An error means every model was tried
      Given omp has a fallback chain for the role in use
       When an error is shown
       Then omp has already tried every model in that chain

    Scenario: Retrying
      Given an error is shown
       When the user presses "Enter"
       Then a new ask starts for the current request

    Scenario: The full error is available on demand
      Given an error with a long message is shown
       Then the user can read the whole message without leaving toma

    Scenario: Esc hides an error
      Given an error is shown
       When the user presses "Esc"
       Then the error is hidden
        And toma stays open with the request as typed

    Scenario: A broken config is explained and the defaults are used
      Given the config file holds invalid TOML
       When the user opens toma
       Then the user sees what is wrong with the config
        And toma works with its built-in defaults

  Rule: The backend, model and role are switched and remembered for the shell session

    Scenario Outline: ⌃! switches the backend
      Given the backend in use is "<from>"
       When the user presses "⌃!"
       Then the backend in use is "<to>"
        And the models and roles shown are those of "<to>"

      Examples:
        | from | to  |
        | fm   | omp |
        | omp  | fm  |

    Scenario: A suggestion from fm cannot be accepted after switching to omp
      Given a suggestion from fm is shown
       When the user presses "⌃!"
       Then the suggestion stays shown
        And it is no longer fresh, so "⌃Enter" accepts nothing

    Scenario: With fm, ⌃@ and ⌃# do nothing and say why
      Given the backend in use is "fm"
       When the user presses "⌃@" or "⌃#"
       Then nothing changes
        And the user is in no doubt why, since fm has one model and no roles

    Scenario: ⌃@ switches the model and keeps the role
      Given the model in use is "github-copilot/mai-code-1.1-flash" and the role is "smol"
       When the user presses "⌃@"
       Then the model in use is "google-antigravity/gemini-3.8-flash"
        And the role is still "smol"
        And the user notices the change

    Scenario: ⌃# switches the role and keeps the model
      Given the role in use is "smol" and the model is "github-copilot/mai-code-1.1-flash"
       When the user presses "⌃#"
       Then the role in use is "default"
        And the model is still "github-copilot/mai-code-1.1-flash"
        And the user notices the change

    Scenario Outline: Switching applies to the next ask and never re-asks
      Given a suggestion is shown
       When the user presses "<key>"
       Then no ask is sent
        And the suggestion shown stays as it was
        And the next "Enter" asks with the new <kind>

      Examples:
        | key | kind  |
        | ⌃@  | model |
        | ⌃#  | role  |

    Scenario Outline: Switching wraps around
      Given the <kind> in use is "<last>"
       When the user presses "<key>"
       Then the <kind> in use is "<first>"

      Examples:
        | kind  | last                     | key | first                             |
        | model | deepseek/deepseek-v4-pro | ⌃@  | github-copilot/mai-code-1.1-flash |
        | role  | slow                     | ⌃#  | smol                              |

    Scenario Outline: Nothing to switch to
      Given omp's settings offer only one <kind>
       Then switching the <kind> is not offered
        And pressing "<key>" changes nothing and leaves the user in no doubt why

      Examples:
        | kind  | key |
        | model | ⌃@  |
        | role  | ⌃#  |

    Scenario: The choice carries over to the next toma in the same shell
      Given the user switched to omp, the role "slow" and the model "deepseek/deepseek-v4-pro"
        And toma closed
       When the user presses "⌃X⌃X" again in the same shell
       Then the backend is still "omp", the role in use is "slow" and the model in use is "deepseek/deepseek-v4-pro"

    Scenario: A new shell starts again on fm and the start role
      Given the user switched to omp, the role "slow" and the model "deepseek/deepseek-v4-pro" in another shell
       When the user opens toma in a new shell
       Then the backend in use is "fm"
        And switching to omp shows the role "smol" and the model "github-copilot/mai-code-1.1-flash"

    Scenario: A remembered choice omp does not list is kept
      Given the shell remembers the role "plan" and the model "openai/gpt-5"
       When the user opens toma
       Then the role in use is "plan" and the model in use is "openai/gpt-5"
        And both can still be switched away from and back to

  Rule: The keys that work right now are always discoverable, and only those

    Scenario: The working keys are shown on demand
       When the user presses "⌃⇧K"
       Then the keys that work right now are shown
        And pressing "⌃⇧K" again hides them

    Scenario Outline: A key whose condition is not met does nothing and is not offered
      Given <state>
       When the user presses "<key>"
       Then nothing happens
        And "<key>" was not offered

      Examples:
        | state                                   | key       |
        | the request is empty                    | Enter     |
        | there is no suggestion                  | Tab       |
        | there is no suggestion                  | Shift-Tab |
        | there is no fresh suggestion            | ⌃Enter    |
        | the backend is "fm"                     | ⌃@        |
        | the backend is "fm"                     | ⌃#        |
        | omp's settings offer only one model     | ⌃@        |
        | omp's settings offer only one role      | ⌃#        |
        | no reasoning has been streamed          | ⌃⇧O       |

  Rule: Each ask applies the chosen model and thinking level without changing omp's settings

    Scenario: The choice applies to this ask only
      Given the backend in use is "omp"
        And the role in use is "slow" and the model in use is "deepseek/deepseek-v4-pro"
       When the user asks
       Then omp answers as the role "slow" using "deepseek/deepseek-v4-pro"
        And omp's own config files are unchanged afterwards
        And omp still falls back along its "slow" chain

    Scenario Outline: The thinking level for each role
      Given the backend in use is "omp"
        And the role in use is "<role>"
       When the user asks
       Then omp thinks at "<level>"

      Examples:
        | role    | level | because                                    |
        | smol    | off   | toma's thinking default for smol is off    |
        | default | high  | omp's model for default carries ":high"    |
        | slow    | high  | toma's thinking default for slow is high   |

    Scenario: A thinking suffix on the chosen model wins
      Given the model in use is "github-copilot/mai-code-1.1-flash:low"
       When the user asks
       Then omp thinks at "low"

    Scenario: An ask uses omp for answers only
       When the user asks
       Then omp answers offline from tools, skills, rules, context files, extensions and saved sessions

    Scenario: With fm the model is the on-device one
      Given the backend in use is "fm"
       When the user asks
       Then fm answers with its one model
        And no role or model choice is sent

  Rule: Live stats and the scrollback record

    Scenario: Live stats can be followed while working with toma
      Given the session made 2 asks that together used 120 tokens, $0.0003 and 1.5 seconds
       Then the user can tell the tokens, cost and time spent so far
        And any the backend did not report are told apart as unknown, never shown as zero

    Scenario: With fm the stats say free
      Given the backend in use is "fm"
       When an ask completes
       Then the user can see the tokens it counted and that its cost is free

    Scenario Outline: The scrollback record and the outcome
      Given <session>
       When the user <ends> toma
       Then the scrollback keeps one record of the request
        And <stats>
        And the prompt the user returns to tells that toma's session was <outcome>, until the next command runs
        And the shell's exit status is still that of the last command the user ran

      Examples:
        | session                                                                                                        | ends   | outcome  | stats                                                                                     |
        | 2 asks used 120 tokens, $0.0003 and 1.5 seconds, the last in the role "slow" answered by "opencode-zen/deepseek-v4-pro" | accepts | accepted | the record names that model and role, the 120 tokens, $0.0003 and 1.5 seconds, and 2 asks |
        | no ask was made                                                                                                | leaves | aborted  | the record holds no stats                                                                 |
        | one ask in the role "default" used 100 tokens, $0.0001 and 1.2 seconds                                         | leaves | aborted  | the record holds that model, role and those stats                                         |
        | the last ask failed with "429 usage limit", even after the user hid the error                                  | leaves | an error | the record holds "429 usage limit", that model, role and those stats                      |

  Rule: Risky suggestions are flagged before accept, never blocked

    Scenario Outline: Telling risky suggestions apart
       When the suggestion "<command>" is shown
       Then it is <marked> as risky, before the user can accept it

      Examples:
        | command                                | marked     |
        | rm -rf build                           | marked     |
        | find . -name '*.log' -exec rm -rf {} + | marked     |
        | ls \| xargs rm -rf                     | marked     |
        | cd build && rm -rf dist                | marked     |
        | git push --force                       | marked     |
        | rm notes.txt                           | not marked |
        | echo "rm -rf /"                        | not marked |

    Scenario: A risky suggestion is marked with ⚠ in the alley
       When a risky suggestion is shown
       Then ⚠ sits in the alley beside its counter
        And the suggestion is told apart by more than colour

    Scenario: The user can add their own risky patterns
      Given the config adds the risky pattern "kubectl delete"
       When the suggestion "kubectl delete pod web-1" is shown
       Then it is marked as risky

    Scenario: A risky suggestion can still be accepted
      Given a fresh suggestion is risky
       When the user accepts it
       Then it is placed on the zsh line, not executed

    Scenario: toma judges only what it suggests
      Given the user accepted "rm -rf build"
       When the command is on the zsh line, before the user runs it
       Then it looks like any command the user typed, with the shell's own highlighting
        And toma marks nothing on it

  Rule: Colours follow the terminal's theme

    Scenario: Colours follow the terminal's theme
       When toma draws anything
       Then every colour is taken from the terminal's palette or derived from it

    Scenario: toma asks the terminal for its colours when it opens
       When toma opens
       Then it queries the terminal's foreground, background and palette
        And what it draws follows the answers

    Scenario: No answer means the Catppuccin Mocha values
      Given the terminal does not answer the colour queries
       When toma draws anything
       Then it uses the Catppuccin Mocha values

  Rule: Other command-line model tools can replace omp through config

    Scenario: Using any CLI model tool as a backend
      Given the config holds:
         """
         backend = "llm"

         [backends.llm]
         format = "lines"
         command = ["llm", "-m", "{model}", "-s", "{system}", "{user}"]
         models = ["gpt-6-luna", "claude-haiku-4-5"]
         roles = ["default"]
         """
       When the user asks with the model "gpt-6-luna"
       Then "llm" answers with the model, the rules and the request each passed as one whole argument
        And no shell interprets those arguments
        And each line it prints becomes an alternative after clean-up
        And the models and roles to choose from are the ones the entry lists

    Scenario: A tool with no place for the rules still gets them
      Given a lines backend whose command has a place for the request but none for the rules
       When the user asks
       Then the rules are sent ahead of the request

    Scenario: A lines backend must say what to run
      Given a lines backend entry with no command
       When the user opens toma
       Then the user sees that the backend needs a command

    @safety
    Scenario: Backend processes never touch the terminal and stop together
       When any backend process runs for an ask
       Then it cannot read the user's keystrokes
        And stopping, replacing or leaving the ask stops it and everything it started

  Rule: Configuration is optional, in one TOML file

    Scenario Outline: Finding the config file
      Given <setup>
       When toma starts
       Then it reads "<path>"

      Examples:
        | setup                                          | path                       |
        | TOMA_CONFIG is "/tmp/t.toml"                   | /tmp/t.toml                |
        | only XDG_CONFIG_HOME is "/x"                   | /x/toma/config.toml        |
        | neither TOMA_CONFIG nor XDG_CONFIG_HOME is set | ~/.config/toma/config.toml |

    Scenario: No config file means sensible defaults
      Given there is no config file
       When toma starts
       Then the backend is fm, and ⌃! switches to the built-in omp
        And the start role is "smol" and an ask times out after 30 seconds
        And thinking defaults to "off" for "smol", omp's own level for "default" and "high" for "slow"

    Scenario: An invalid setting is explained
      Given the config holds the risky pattern "("
       When the user opens toma
       Then the user sees that the risky pattern is not a valid regex

  Rule: Only the request and minimal context leave the machine

    @safety
    Scenario: What an ask sends
      Given the current directory is a git repository on branch "main" with 60 entries
       When the user asks
       Then the ask carries the request, and the command to refine when there is one
        And it carries the OS, the shell, the directory path, the first 40 entry names and the branch "main"
        And it carries no file contents, shell history or environment variables

  Rule: toma leaves the shell as it found it

    Scenario Outline: The cursor and tab title come back on every way out
      Given toma changed the cursor or the tab title while open
       When toma closes by <path>
       Then the cursor's shape, colour and blink and the tab title are as they were before "⌃X⌃X"

      Examples:
        | path      |
        | accepting |
        | leaving   |
        | crashing  |

    Scenario: The completion popup stays closed after accepting
      Given the Lig completion popup is loaded in zsh
       When the user accepts a command
       Then the popup does not open on that command until the next key press

    Scenario: Nothing is left behind
       When toma closes, by any path
       Then no temporary file it made remains

  Rule: The window

    Scenario Outline: toma fits the window it is in
      Given the window is <width> columns wide
       When toma opens or the window is resized
       Then <layout>

      Examples:
        | width | layout                                                                                    |
        | 90    | every part has its place                                                                  |
        | 59    | the status that sits beside the request moves under the suggestion                        |
        | 39    | toma says it needs at least 40 columns, and still lets the user leave                     |

  Rule: Setting toma up

    Scenario: toma tells the user the one line their prompt needs
       When the user runs "toma setup"
       Then it prints the line to add to their Powerlevel10k configuration for toma's outcome
        And it changes no file

    Scenario Outline: toma checks every requirement
       When the user runs "toma doctor"
       Then it lists <requirement> as met or not
        And for each one not met, it says how to meet it

      Examples:
        | requirement                                                        |
        | zsh, and toma's widget and prompt segment loaded                   |
        | Ghostty, with its keyboard protocol and Option sent as Alt         |
        | the Powerlevel10k line from "toma setup"                           |
        | fm: macOS, Apple Intelligence on, and its licence accepted         |
        | omp on the PATH, when it is configured                             |

  Rule: An opt-in trace explains what happened

    Scenario: Tracing a session
      Given TOMA_LOG names a file
       When the user opens toma, asks and accepts
       Then that file records, with timestamps, every key, ask, backend event and hand-off from both zsh and toma

    Scenario: No trace by default
      Given TOMA_LOG is not set
       When the user opens toma, asks and accepts
       Then no trace is written anywhere
