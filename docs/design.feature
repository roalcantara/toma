# toma for the D9 design pass: only what a design must show, react to, or never break.
#
# A subset of docs/toma.feature, which stays the full specification; where the two differ, toma.feature wins.
# Every step says what the user must be able to see, tell or do, never how: layout, rows, glyphs, colours,
# wording, motion and timing are each proposal's to choose (docs/design/d9-brief.md).
#
# Left out on purpose, since no design choice depends on them: how the model's output is cleaned, how the
# thinking level is resolved, config files, other backends, what leaves the machine, the trace, temporary files,
# shell history, and the line-editing keys.
#
# Every key's behaviour is defined once, in the keymap outline; the other scenarios add only what a single key
# press cannot say.
#
# Tags: @safety never broken by any proposal · @planned agreed, not built yet

Feature: Turn plain English into an editable shell command, inline at the prompt
  As a keyboard-first developer working in zsh
  I want to describe a command in plain English and get it onto my prompt line
  So that I can review, edit and run it myself, without leaving my shell or wasting screen space and time

    Background:
      Given the owner's setup: Ghostty 1.4, zsh 5.9, Powerlevel10k, Lig, and the Catppuccin Mocha theme
        And there is one backend, omp, which falls back between models on its own
        And the roles to choose from are "smol, default, slow", in that order
        And the models to choose from are, in this order:
          | model                               |
          | github-copilot/mai-code-1.1-flash   |
          | google-antigravity/gemini-3.8-flash |
          | opencode-zen/deepseek-v4-flash      |
          | deepseek/deepseek-v4-flash          |
          | opencode-zen/deepseek-v4-pro        |
          | deepseek/deepseek-v4-pro            |

  Rule: Safety limits every proposal keeps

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

    @safety @planned
    Scenario: Nothing typed is lost on leaving
      Given the user has typed a request
       When toma closes without accepting, by any path
       Then the request is saved to the request history first, so it can be recalled later

    @safety
    Scenario: Shell start shows nothing and runs nothing
       When a new shell starts
       Then no toma or omp process runs until the user presses "⌃X⌃X"
        And Lig's popup does not open under the new prompt until the user types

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
        | the request holds "show the 5 biggest files under config, human sizes"   | Enter     | an ask starts with the role and model in use                            |
        | a suggestion is shown and the user has edited the request                | Enter     | a new ask starts that refines the shown suggestion                      |
        | an ask is running                                                        | Enter     | the running ask stops and a new one starts                              |
        | an error is shown                                                        | Enter     | a new ask starts for the current request                                |
        | alternative 1 of 3 is shown                                              | Tab       | alternative 2 is shown, and no ask is sent                              |
        | alternative 3 of 3 is shown                                              | Tab       | alternative 1 is shown, and no ask is sent                              |
        | alternative 1 of 3 is shown                                              | Shift-Tab | alternative 3 is shown, and no ask is sent                              |
        | alternative 1 of 3 is shown and the user has edited the request          | Tab       | alternative 2 is shown, and no ask is sent                              |
        | there is no reply                                                        | Tab       | nothing happens                                                         |
        | there is no reply                                                        | Shift-Tab | nothing happens                                                         |
        | reasoning has streamed and is not shown in full                          | ⌃O        | the full reasoning is shown                                             |
        | the full reasoning is shown                                              | ⌃O        | it is hidden, and toma stays open                                       |
        | no reasoning has streamed                                                | ⌃O        | nothing happens                                                         |

      Examples: Switching model and role
        | state                                                                    | key       | result                                                                                                        |
        | the model is "github-copilot/mai-code-1.1-flash", the role "smol", and a reply is shown | ⌃T | the model is "google-antigravity/gemini-3.8-flash", the role is still "smol", no ask is sent, and the user notices the change |
        | the model is "deepseek/deepseek-v4-pro"                                  | ⌃T        | the model is "github-copilot/mai-code-1.1-flash"                                                              |
        | there is only one model                                                  | ⌃T        | nothing happens, and the user is in no doubt why                                                              |
        | the role is "smol", the model "github-copilot/mai-code-1.1-flash", and a reply is shown | ⌃R | the role is "default", the model is unchanged, no ask is sent, and the user notices the change |
        | the role is "slow"                                                       | ⌃R        | the role is "smol"                                                                                            |
        | there is only one role                                                   | ⌃R        | nothing happens, and the user is in no doubt why                                                              |
        | the user switched model or role since the last ask                       | Enter     | the new ask uses the new model and role                                                                       |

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
        | the reply shown is valid and shows "du -sh config/* \| sort -hr \| head -n 5" | ⌃Enter | toma closes, and the zsh line holds "du -sh config/* \| sort -hr \| head -n 5" with the cursor at its end |
        | the reply shown is valid and the user has edited the request since       | ⌃Enter    | toma closes, and the zsh line holds the shown command, not the request  |
        | the reply shown is not valid                                             | ⌃Enter    | toma closes, and the zsh line holds the request as typed                |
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
        | a second backend is configured                                           | ⌃B        | the next backend is in use, and its models and roles replace the previous ones |
        | there is only one backend                                                | ⌃B        | nothing happens                                                         |

    Scenario: The user can tell which keys work right now
       When the user is in toma, in any state
       Then they can find out which keys work right now, without leaving toma or losing their place
        And no key that would do nothing right now looks as if it would work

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

    Scenario Outline: Which model and role toma opens with
      Given the user switched to the role "slow" and the model "deepseek/deepseek-v4-pro", then closed toma
       When the user opens toma <where>
       Then the role in use is "<role>" and the model in use is "<model>"

      Examples:
        | where                 | role | model                             |
        | again, in that shell  | slow | deepseek/deepseek-v4-pro          |
        | in a new shell        | smol | github-copilot/mai-code-1.1-flash |

  Rule: The request

    Scenario Outline: Editing the request never sends anything new
       When the user <edits>
       Then <lands>
        And nothing new is sent to the model

      Examples:
        | edits                                    | lands                                                     |
        | edits the request while an ask is running | the edit is kept, and the running ask keeps running      |
        | pastes text that holds newlines          | the whole text, newlines included, lands in the request   |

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
        And if omp falls back to "opencode-zen/deepseek-v4-flash", the user can tell that it is the one answering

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

  Rule: The last reply stays on screen, and the user can tell whether it can be accepted

    # A reply is valid when it answers the latest ask and that ask did not fail.

    Scenario Outline: The last reply stays while the user carries on
      Given a reply is shown
       When <event>
       Then the last reply is still shown

      Examples:
        | event                                |
        | the user edits the request           |
        | the user switches the model or role  |
        | a new ask is running                 |
        | the user stops the new ask           |
        | the new ask fails                    |

    Scenario Outline: When the reply shown is not valid
      Given <state>
       Then the reply shown, if any, is not valid
        And the user can tell that "⌃Enter" would give the request back, not place a command

      Examples:
        | state                                                    |
        | no ask has been made                                     |
        | a new ask is still running while the last reply is shown |
        | the latest ask failed while an older reply is shown      |

  Rule: Risky suggestions are flagged before accept, never blocked

    Scenario Outline: Telling risky suggestions apart
       When the suggestion "<command>" is shown
       Then it is <marked> as risky before the user can accept it

      Examples:
        | command                                | marked     |
        | rm -rf build                           | marked     |
        | find . -name '*.log' -exec rm -rf {} + | marked     |
        | ls \| xargs rm -rf                     | marked     |
        | cd build && rm -rf dist                | marked     |
        | git push --force                       | marked     |
        | rm notes.txt                           | not marked |
        | echo "rm -rf /"                        | not marked |

    Scenario: A risky command stays recognisable on the zsh line
      Given the user accepted "rm -rf build"
       When the command is on the zsh line, before the user runs it
       Then it is still recognisable as risky there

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

      Examples: toma opens with a problem
        | cause                                                             | reason                         |
        | the user opens toma while "omp" is not on PATH                    | omp not found                  |
        | the user opens toma while its config file is broken               | what is wrong in the config    |

  Rule: Live stats and the scrollback record

    Scenario: Live stats can be followed while working with toma
      Given the session made 2 asks that together used 120 tokens, $0.0003 and 1.5 seconds
       Then the user can tell the tokens, cost and time spent so far
        And any the backend did not report are told apart as unknown, never shown as zero

    Scenario Outline: The scrollback record
      Given <session>
       When the user <ends> toma
       Then the scrollback keeps one record of the request and that it was <outcome>
        And <stats>

      Examples:
        | session                                                                                                        | ends   | outcome   | stats                                                           |
        | 2 asks used 120 tokens, $0.0003 and 1.5 seconds, the last in the role "slow" answered by "opencode-zen/deepseek-v4-pro" | accepts | accepted | the record names that model and role, the 120 tokens, $0.0003 and 1.5 seconds, and 2 asks |
        | no ask was made                                                                                                | leaves | cancelled | the record holds no stats                                       |
        | one ask in the role "default" used 100 tokens, $0.0001 and 1.2 seconds                                         | leaves | cancelled | the record holds that model, role and those stats               |

  Rule: toma blends into the user's terminal and leaves it as it was

    Scenario: Colours follow the terminal's theme
       When toma draws anything
       Then every colour is taken from the terminal's palette or derived from it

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
