# Desired behaviour of toma: the seed for the D9 UI/UX design pass.
#
# It says what toma does and what the user must be able to see or do, never how it looks: layout, rows, glyphs,
# colours, wording and motion are left to each design proposal. Where it differs from today's build, it wins
# for the D9 round together with docs/design/d9-brief.md.
#
# The Background mirrors the owner's real setup: no toma config file, so the built-in omp backend, and omp's own
# settings as omp reports them.
#
# Tags: @safety never broken by any proposal · @planned agreed, not built yet

Feature: Turn plain English into an editable shell command, inline at the prompt
  As a keyboard-first developer working in zsh
  I want to describe a command in plain English and get it onto my prompt line
  So that I can review, edit and run it myself, without leaving my shell or wasting screen space and time

    Background:
      Given the toma hook is loaded in an interactive zsh
        And toma has no config file, so it uses its built-in omp backend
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

  Rule: toma never runs model output and never loses typed text

    @safety
    Scenario: Accepting only places the command
       When the user accepts a suggestion
       Then the command is on the user's zsh line, ready to edit
        And nothing has been executed

    @safety
    Scenario Outline: Leaving without accepting restores the shell line
      Given the zsh line held "<before>" when the user pressed "⌃X⌃X"
        And the user has since typed the request "show the 5 biggest files under config, human sizes"
       When toma <ends>
       Then the zsh line holds "<before>" again

      Examples:
        | before | ends                                    |
        |        | is closed by the user without accepting |
        | ls     | is closed by the user without accepting |
        | ls     | crashes                                 |
        | ls     | loses its terminal input                |

    @safety
    Scenario: Accepting without a valid reply gives the typed request back
      Given the user has typed the request "show the 5 biggest files under config, human sizes"
        And there is no valid reply
       When the user presses "⌃Enter"
       Then the zsh line holds that request

    @safety @planned
    Scenario: Nothing typed is lost on leaving
      Given the user has typed a request
       When toma closes without accepting, by any path
       Then the request is saved to the request history first, so it can be recalled later

    @safety
    Scenario: The whole command is visible before it can be accepted
      Given a suggestion is longer than the terminal is wide
       Then every character of the command is visible before the user accepts it

    Scenario: toma's area fits the suggestion shown
      Given a long suggestion is shown, wrapped over several rows
       When the user browses to a shorter alternative
       Then toma's area shrinks to fit it, and grows again for a longer one

    Scenario: Near the bottom of the screen, the screen scrolls instead of cutting
      Given toma is open on the last rows of the terminal
       When a suggestion needs more rows than are left below
       Then the screen scrolls up to make room
        And no part of the command is cut

    @safety
    Scenario: The user's history above toma is never overwritten
       When toma draws, grows or shrinks
       Then the scrollback above toma's own rows is left untouched

    @safety
    Scenario: Requests stay out of shell history
       When the user asks, accepts, or closes toma
       Then the plain-English request is not written to shell history

  Rule: Shell start costs nothing; one key opens toma on the current line

    @safety
    Scenario: Loading the hook starts no process
       When the user loads toma's zsh hook in their zshrc
       Then no toma or omp process runs until the user presses "⌃X⌃X"

    Scenario: A new shell's prompt opens clean
      Given the Lig completion popup is loaded in zsh
       When a new shell starts
       Then Lig's popup does not open under the new prompt until the user types

    Scenario Outline: Opening toma
      Given the zsh line holds <line>
       When the user presses "⌃X⌃X"
       Then that text becomes the request, ready to edit
        And the backend, model and role in use are visible
        And the keys that work right now are discoverable
        And the user's prompt above stays in place

      Examples:
        | line                                                 |
        | ""                                                   |
        | "show the 5 biggest files under config, human sizes" |
        | "ls"                                                 |

    @planned
    Scenario: toma opens with no visible pause
       When the user presses "⌃X⌃X"
       Then toma is open at once and the user can type immediately
        And the user can tell whether the model and role shown are still loading, from the last run, or confirmed
        And once omp's settings arrive, what is shown changes only if they differ

  Rule: Writing the request never asks the model

    Scenario: Typing only edits
       When the user types in the request
       Then the text goes into the request
        And nothing is sent to the model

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

    Scenario: Pasting only inserts
       When the user pastes text that holds newlines
       Then the whole text, newlines included, lands in the request at the cursor
        And nothing is sent to the model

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
    Scenario: Moving between the lines of a multi-line request
      Given the request has 3 lines and the cursor is on the 2nd
       When the user presses "↑" or "↓"
       Then the cursor moves to the line above or below

  Rule: Roles and models come from omp's own settings

    Scenario: The roles are omp's cycle order
       When the user opens toma
       Then the roles to choose from are "smol, default, slow", in that order

    Scenario: The models are gathered from omp's roles and fallback chains
      Given omp's "enabledModels" is empty
       When the user opens toma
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
       When the user opens toma
       Then the models to choose from are "deepseek/deepseek-v4-flash, deepseek/deepseek-v4-pro" only

    Scenario: An empty cycle order still offers three roles
      Given omp's "cycleOrder" is empty
       When the user opens toma
       Then the roles to choose from are "smol, default, slow"

    Scenario: The first ask mode of a shell starts from the start role
      Given the shell has not chosen a role or model yet
       When the user opens toma
       Then the role in use is "smol"
        And the model in use is "github-copilot/mai-code-1.1-flash", the model of omp's "default" role, since "smol" has none

    Scenario: omp missing from PATH is explained, not hidden
      Given "omp" is not on PATH
       When the user opens toma
       Then the user sees that omp could not be found
        And the typed request is kept

  Rule: Enter asks; every Enter starts a new ask

    Scenario: Asking
      Given the request is "show the 5 biggest files under config, human sizes"
       When the user presses "Enter"
       Then omp is asked with the role "smol" and the model "github-copilot/mai-code-1.1-flash"
        And the user can see that toma is working and for how long

    Scenario: Asking again while a reply is shown
      Given a reply is shown
       When the user presses "Enter"
       Then a new ask starts, numbered after the last one

    Scenario: Asking again refines the shown suggestion
      Given the suggestion "find config -type f -exec du -h {} +" is shown
       When the user changes the request to end with " - USING FD"
        And the user presses "Enter"
       Then the new ask carries "find config -type f -exec du -h {} +" as the command to refine

    Scenario: Asking again while an ask runs replaces it
      Given an ask is running
       When the user presses "Enter"
       Then the running ask stops and a new one starts

    Scenario Outline: An empty request is not sent
      Given the request <holds>
       When the user presses "Enter"
       Then nothing happens and no ask is sent

      Examples:
        | holds             |
        | is empty          |
        | holds only spaces |

    Scenario: The request stays editable while toma works
      Given an ask is running
       When the user edits the request
       Then the edit is kept and the ask keeps running

  Rule: Thinking is visible while the model works

    Scenario: Reasoning streams while waiting
      Given an ask is running
       When omp streams reasoning or answer text
       Then the user can see the newest of it arrive

    Scenario: The full reasoning is available on demand
      Given omp has streamed reasoning for the current ask
       When the user presses "⌃O"
       Then the full reasoning is shown
        And pressing "⌃O" again or "Esc" hides it, without leaving toma

    Scenario: A fallback model is named
      Given an ask runs with "github-copilot/mai-code-1.1-flash"
       When omp falls back to "opencode-zen/deepseek-v4-flash"
       Then the user can see that "opencode-zen/deepseek-v4-flash" is answering

  Rule: A reply offers up to five clean alternatives, best first

    Scenario: Showing the best alternative first
      Given an ask returned 5 alternatives
       Then the first alternative is shown
        And the user can see it is 1 of 5

    Scenario Outline: Cleaning the model's output into alternatives
       When omp returns "<raw line>"
       Then the alternative offered is "<command>"

      Examples:
        | raw line           | command         |
        | 1. du -sh config/* | du -sh config/* |
        | 2) ls -la          | ls -la          |
        | $ git status       | git status      |
        | `fd . config`      | fd . config     |

    Scenario: Fences, blank lines and duplicates are dropped
       When omp returns a fenced block holding the same command twice and a blank line
       Then exactly one alternative is offered

    Scenario: No more than five alternatives are kept
       When omp returns 8 distinct commands
       Then 5 alternatives are offered

    Scenario: A suggestion never looks like something the user typed
       When a suggestion is shown
       Then it cannot be mistaken for the request or for a command on the zsh line
        And it looks the same whether or not it can still be accepted

    @planned
    Scenario: A multi-line suggestion keeps its newlines
      Given a suggestion spans 3 lines
       When the user accepts it
       Then the zsh line holds the same 3 lines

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
      Given a reply is shown and the user has edited the request
       When the user presses "Tab"
       Then the next alternative is shown and no ask is sent

  Rule: The last reply stays on screen, and only a valid reply can be accepted

    # A reply is valid when it answers the latest ask and that ask did not fail.

    Scenario Outline: The last reply stays while the user carries on
      Given a reply is shown
       When <event>
       Then the last reply is still shown

      Examples:
        | event                         |
        | the user edits the request    |
        | a new ask is running          |
        | the new ask fails             |

    Scenario: Accepting a valid reply
      Given the latest ask answered with "du -sh config/* | sort -hr | head -n 5"
        And that alternative is shown
       When the user presses "⌃Enter"
       Then toma closes
        And the zsh line holds "du -sh config/* | sort -hr | head -n 5" with the cursor at its end

    Scenario: Accepting takes the shown alternative, even after editing the request
      Given the latest ask answered and its 2nd alternative "find ." is shown
        And the user has since edited the request
       When the user presses "⌃Enter"
       Then the zsh line holds "find ."

    Scenario Outline: Accepting without a valid reply gives the request back
      Given <state>
       When the user presses "⌃Enter"
       Then toma closes
        And the zsh line holds the request as typed

      Examples:
        | state                                                     |
        | no ask has been made                                      |
        | a new ask is still running while the last reply is shown  |
        | the latest ask failed while an older reply is shown       |

    Scenario: Accept is offered only when it would place a command
      Given the shown reply is not valid
       Then toma does not offer "⌃Enter" as accepting a command

    Scenario: A reply from a replaced ask never becomes the current one
      Given ask 1 was replaced by ask 2
       When ask 1 returns alternatives
       Then they are not offered as the reply to ask 2

    @safety
    Scenario: Shell metacharacters reach the zsh line byte for byte
      Given the shown command holds quotes, "$", backticks and a leading hyphen
       When the user accepts it
       Then the zsh line holds exactly that command, unevaluated

  Rule: Esc and ⌃C stop first, then leave

    Scenario Outline: Stopping a running ask
      Given a reply is shown and a new ask is running
       When the user presses "<key>"
       Then the ask and every process it started are stopped
        And the last reply is still shown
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

    Scenario: The second Esc expires
      Given toma asked for a second "Esc" to leave
       When about 2 seconds pass without one
       Then toma stays open and no longer asks

  Rule: Errors are explained, keep the user in toma, and can be retried

    Scenario Outline: Showing why an ask failed
      Given an ask is running
       When <cause>
       Then the user can see why the ask failed: "<reason>"
        And the user stays in toma with the request as typed
        And the last reply, if any, is still shown
        And accepting a command is not offered

      Examples:
        | cause                                                 | reason                          |
        | every model in omp's fallback chain hits a usage cap  | 429 usage limit                 |
        | omp answers with no usable command                    | no command returned             |
        | no answer arrives within 30 seconds                   | timed out                       |
        | omp stops before answering                            | backend ended without response  |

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

  Rule: Model and role are switched independently and remembered for the shell session

    Scenario: ⌃T switches the model and keeps the role
      Given the model in use is "github-copilot/mai-code-1.1-flash" and the role is "smol"
       When the user presses "⌃T"
       Then the model in use is "google-antigravity/gemini-3.8-flash"
        And the role is still "smol"
        And the user notices the change

    Scenario Outline: Switching applies to the next ask and never re-asks
      Given a reply is shown
       When the user presses "<key>"
       Then no ask is sent
        And the reply shown stays as it was
        And the next "Enter" asks with the new <kind>

      Examples:
        | key | kind  |
        | ⌃T  | model |
        | ⌃R  | role  |

    Scenario: ⌃R switches the role and keeps the model
      Given the role in use is "smol" and the model is "github-copilot/mai-code-1.1-flash"
       When the user presses "⌃R"
       Then the role in use is "default"
        And the model is still "github-copilot/mai-code-1.1-flash"
        And the user notices the change

    Scenario Outline: Switching wraps around
      Given the <kind> in use is "<last>"
       When the user presses "<key>"
       Then the <kind> in use is "<first>"

      Examples:
        | kind  | last                     | key | first                             |
        | model | deepseek/deepseek-v4-pro | ⌃T  | github-copilot/mai-code-1.1-flash |
        | role  | slow                     | ⌃R  | smol                              |

    Scenario Outline: Nothing to switch to
      Given omp's settings offer only one <kind>
       Then switching the <kind> is not offered
        And pressing "<key>" changes nothing and leaves the user in no doubt why

      Examples:
        | kind  | key |
        | model | ⌃T  |
        | role  | ⌃R  |

    Scenario: The choice carries over to the next toma in the same shell
      Given the user switched to the role "slow" and the model "deepseek/deepseek-v4-pro"
        And toma closed
       When the user presses "⌃X⌃X" again in the same shell
       Then the role in use is "slow" and the model in use is "deepseek/deepseek-v4-pro"

    Scenario: A new shell starts again from the start role
      Given the user switched to the role "slow" in another shell
       When the user opens toma in a new shell
       Then the role in use is "smol" and the model in use is "github-copilot/mai-code-1.1-flash"

    Scenario: A remembered choice omp does not list is kept
      Given the shell remembers the role "plan" and the model "openai/gpt-5"
       When the user opens toma
       Then the role in use is "plan" and the model in use is "openai/gpt-5"
        And both can still be switched away from and back to

    @planned
    Scenario: ⌃B switches the backend once there is more than one
      Given the config declares a second backend
       When the user presses "⌃B"
       Then the next backend is in use, switched the same way as model and role
        And its models and roles are loaded in place of the previous backend's

  Rule: The keys that work right now are always discoverable, and only those

    Scenario: The working keys are visible in every state
       When the user looks at toma, in any state
       Then they can see which keys work right now

    Scenario Outline: A key whose condition is not met does nothing and is not offered
      Given <state>
       When the user presses "<key>"
       Then nothing happens
        And "<key>" was not offered

      Examples:
        | state                                            | key       |
        | the request is empty                             | Enter     |
        | there is no reply                                | Tab       |
        | there is no reply                                | Shift-Tab |
        | there is no valid reply                          | ⌃Enter    |
        | omp's settings offer only one model              | ⌃T        |
        | omp's settings offer only one role               | ⌃R        |
        | no reasoning has been streamed                   | ⌃O        |
        | there is only one backend                        | ⌃B        |

    Scenario: F1 is not needed
       When the user presses "F1"
       Then nothing happens, since the working keys are already on show

  Rule: Each ask applies the chosen model and thinking level without changing omp's settings

    Scenario: The choice applies to this ask only
      Given the role in use is "slow" and the model in use is "deepseek/deepseek-v4-pro"
       When the user asks
       Then omp answers as the role "slow" using "deepseek/deepseek-v4-pro"
        And omp's own config files are unchanged afterwards
        And omp still falls back along its "slow" chain

    Scenario Outline: The thinking level for each role
      Given the role in use is "<role>"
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

  Rule: Live stats show what the session spends

    Scenario: Stats are visible while working with toma
      Given the session made 2 asks that together used 120 tokens, $0.0003 and 1.5 seconds
       Then the user can see the tokens, cost and time spent so far

    Scenario: A backend that reports no usage says so
      Given a backend that does not report tokens or cost
       When an ask completes
       Then the user can see that tokens and cost are unknown, not zero

    Scenario: Scrollback keeps one record of an accepted session
      Given the session made 2 asks that together used 120 tokens, $0.0003 and 1.5 seconds
        And the last ask, in the role "slow", was answered by "opencode-zen/deepseek-v4-pro"
       When the user accepts its suggestion
       Then the scrollback keeps one record of the request and that it was accepted
        And the record names "opencode-zen/deepseek-v4-pro" and "slow" as what answered
        And the record holds the real 120 tokens, $0.0003 and 1.5 seconds, and that there were 2 asks

    Scenario Outline: Scrollback keeps a record of a cancelled session
      Given <before>
       When the user leaves toma without accepting
       Then the scrollback keeps one record of the request and that it was cancelled
        And <stats>

      Examples:
        | before                                                                                         | stats                                                            |
        | no ask was made                                                                                | the record holds no stats                                        |
        | "github-copilot/mai-code-1.1-flash" answered in the role "default" for 100 tokens, $0.0001 and 1.2 seconds | the record holds that model, role, and the tokens, cost and time |

  Rule: Risky alternatives are flagged before accept, never blocked

    Scenario Outline: Telling risky alternatives apart
       When the alternative "<command>" is shown
       Then it is <marked> as risky before the user can accept it

      Examples:
        | command                                | marked     |
        | rm -rf build                           | marked     |
        | sudo rm notes.txt                      | marked     |
        | find . -name '*.log' -exec rm -rf {} + | marked     |
        | ls \| xargs rm -rf                     | marked     |
        | cd build && rm -rf dist                | marked     |
        | git push --force                       | marked     |
        | git push --force-with-lease            | marked     |
        | git reset --hard HEAD~1                | marked     |
        | git clean -fd                          | marked     |
        | chmod -R 777 .                         | marked     |
        | dd if=disk.img of=/dev/disk2           | marked     |
        | mkfs.ext4 /dev/sdb1                    | marked     |
        | rm notes.txt                           | not marked |
        | echo "rm -rf /"                        | not marked |
        | git push origin main                   | not marked |
        | chmod 644 notes.txt                    | not marked |

    Scenario: The user can add their own risky patterns
      Given the config adds the risky pattern "kubectl delete"
       When the alternative "kubectl delete pod web-1" is shown
       Then it is marked as risky

    Scenario: A risky alternative can still be accepted
      Given a valid reply shows a risky alternative
       When the user accepts it
       Then it is placed on the zsh line, not executed

    Scenario: A risky command stays recognisable on the zsh line
      Given the user accepted "rm -rf build"
       When the command is on the zsh line, before the user runs it
       Then it is still recognisable as risky there

  Rule: Colours follow the user's terminal theme

    Scenario: Default colours come from the terminal's palette
      Given the user's terminal theme is Catppuccin Mocha
       When toma draws anything
       Then every colour is taken from the terminal's palette or derived from it

    Scenario: The user can override a colour by its role
      Given the config sets the warn colour to "#ffaa00"
       Then risky alternatives use that colour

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
       Then the backend is omp, the start role is "smol" and an ask times out after 30 seconds
        And thinking defaults to "off" for "smol", omp's own level for "default" and "high" for "slow"

    Scenario: Keys can be rebound
      Given the config binds the role key to "alt-r"
       When the user presses "⌥R" in toma
       Then the role is switched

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

    Scenario: A crash restores the terminal
      Given toma is open
       When toma crashes
       Then the terminal works normally again
        And the zsh line is as it was before "⌃X⌃X"

    Scenario Outline: The cursor and tab title come back on every way out
      Given toma changed the cursor or the tab title while open
       When toma closes by <path>
       Then the cursor's shape, colour and blink and the tab title are as they were before "⌃X⌃X"

      Examples:
        | path        |
        | accepting   |
        | leaving     |
        | crashing    |

    Scenario: The completion popup stays closed after toma
      Given the Lig completion popup is loaded in zsh
       When the user accepts a command
       Then the popup does not open on that command until the next key press

    Scenario: Nothing is left behind
       When toma closes, by any path
       Then no temporary file it made remains

  Rule: An opt-in trace explains what happened

    Scenario: Tracing a session
      Given TOMA_LOG names a file
       When the user opens toma, asks and accepts
       Then that file records, with timestamps, every key, ask, backend event and hand-off from both zsh and toma

    Scenario: No trace by default
      Given TOMA_LOG is not set
       When the user opens toma, asks and accepts
       Then no trace is written anywhere

  @planned
  Rule: The request editor grows into a richer input

    Scenario Outline: Autocomplete references
       When the user types "<sign>" in the request
       Then a list of <items> to complete opens

      Examples:
        | sign | items    |
        | @    | files    |
        | /    | skills   |
        | #    | commands |

    Scenario Outline: Moving in the autocomplete list
      Given the autocomplete list is open
       When the user presses "<key>"
       Then the selection moves <direction> in the list
        And the cursor stays in the request

      Examples:
        | key | direction |
        | ↑   | up        |
        | ⌃P  | up        |
        | ↓   | down      |
        | ⌃N  | down      |

    Scenario Outline: Picking from the autocomplete list
      Given the autocomplete list is open
       When the user presses "<key>"
       Then the selected item is completed into the request
        And no ask is sent and no alternative is browsed

      Examples:
        | key   |
        | Enter |
        | Tab   |

    Scenario: The previous request comes back from history
      Given the user made requests before
        And the cursor is on the first line of the request
       When the user presses "↑"
       Then the previous request fills the request

    Scenario: A history hint
      Given the user asked similar requests before
       When the user types a request
       Then toma hints at how a matching past request continues

    Scenario Outline: Taking the history hint
      Given a history hint is shown
        And the cursor is at the very end of the request
       When the user presses "<key>"
       Then the hint becomes part of the request

      Examples:
        | key |
        | →   |
        | End |
