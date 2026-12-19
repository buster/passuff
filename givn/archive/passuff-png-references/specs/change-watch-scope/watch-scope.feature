@givn.delta @watch-scope
Feature: Watch scope editing

  @givn.modified @e2e @watch-scope
  Scenario: Developer toggles a repository in the watch scope
    Given  a configured account "personal" with login "octo-personal"
    And  an authored pull request "acme/api#42" by "octo-personal"
    And  the watcher has already observed "acme/api#42"
    When  the developer selects "acme/api" in the watch scope
    Then  the watch scope mode is "selected"
    And  the watch scope contains "acme/api"
    And  the picker shows "Watch scope"
    And  the picker shows "[x] acme/api"
    When  the developer opens the inbox TUI
    Then  the TUI shows "acme/api#42"
    When  the developer deselects "acme/api" in the watch scope
    Then  the watch scope does not contain "acme/api"
    When  the developer opens the inbox TUI
    Then  the TUI does not show "acme/api#42"
    And  the state retains "acme/api#42"
    Then  record visual reference "docs/design/screens/inbox/80x24--watching-nothing.png"
    And  record visual reference "docs/design/screens/inbox/120x40--watching-nothing.png"

  @givn.modified @e2e @watch-scope
  Scenario: Developer switches the watch scope mode
    Given  a configured account "personal" with login "octo-personal"
    And  the watch scope mode is "selected"
    And  the watch scope contains "acme/api"
    When  the developer switches the watch scope to "all"
    Then  the watch scope mode is "all"
    When  the developer opens the scope picker
    Then  the picker shows "Mode: all"
    When  the developer opens the inbox TUI
    Then  the TUI shows "watch scope: all authored pull requests"
    When  the developer switches the watch scope to "selected"
    Then  the watch scope contains "acme/api"
    When  the developer opens the scope picker
    Then  the picker shows "Mode: selected"
    Then  record visual reference "docs/design/screens/scope-picker/80x24--selected.png"
    And  record visual reference "docs/design/screens/scope-picker/120x40--selected.png"

  @givn.modified @e2e @watch-scope
  Scenario: Developer narrows the focus in the watch scope
    Given  a configured account "personal" with login "octo-personal"
    And  an authored pull request "acme/api#42" by "octo-personal"
    And  the watcher has already observed "acme/api#42"
    When  the developer narrows the focus to "authored,assigned"
    Then  the focus relations are "authored,assigned"
    And  the picker shows "[x] authored"
    And  the picker shows "[ ] team review"
    Then  record visual reference "docs/design/screens/scope-picker/80x24--focus.png"
    And  record visual reference "docs/design/screens/scope-picker/120x40--focus.png"
