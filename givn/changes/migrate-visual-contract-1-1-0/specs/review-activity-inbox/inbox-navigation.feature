@givn.delta @inbox-navigation
Feature: Inbox navigation

  @givn.modified @e2e @inbox-navigation
  Scenario: Developer navigates the inbox panes
    Given  a configured account "personal" with login "octo-personal"
    And  an authored pull request "acme/api#42" by "octo-personal"
    And  an authored pull request "acme/api#43" by "octo-personal"
    And  the watcher has already observed "acme/api#42"
    And  the watcher has already observed "acme/api#43"
    When  "alice" comments "Review this" on "acme/api#42"
    And  passuff runs one check
    And  the developer opens the inbox TUI with keys "tab,j"
    Then  the TUI shows "Focus: PRs"
    And  the TUI shows "▶ acme/api#43"
    And  the exit status is 0
    Then  record visual reference "docs/design/screens/inbox/80x24--navigation.svg"
    And  record visual reference "docs/design/screens/inbox/120x40--navigation.svg"

  @givn.modified @e2e @inbox-navigation
  Scenario: The inbox shows activity observed while it is open
    Given  a configured account "personal" with login "octo-personal"
    And  an authored pull request "acme/api#42" by "octo-personal"
    And  the watcher has already observed "acme/api#42"
    And  "alice" comments "Review this" on "acme/api#42" after the first observation
    When  the developer opens the inbox TUI and lets it observe for "4" seconds
    Then  the TUI shows "comment by @alice"
    And  the TUI shows "1 unread of 1"
    And  the exit status is 0
    Then  record visual reference "docs/design/screens/inbox/80x24--live.svg"
    And  record visual reference "docs/design/screens/inbox/120x40--live.svg"
