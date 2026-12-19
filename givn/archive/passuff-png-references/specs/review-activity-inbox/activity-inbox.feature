@givn.delta @activity-inbox
Feature: Activity inbox

  @givn.modified @e2e @activity-inbox
  Scenario: Developer opens the inbox TUI
    Given  a configured account "personal" with login "octo-personal"
    And  an authored pull request "acme/api#42" by "octo-personal"
    And  the watcher has already observed "acme/api#42"
    When  "alice" comments "Can you split this migration?" on "acme/api#42"
    And  the developer opens the inbox TUI observing the account
    Then  the TUI shows "1 unread of 1"
    And  the TUI shows "comment by @alice"
    And  the exit status is 0
    Then  record visual reference "docs/design/screens/inbox/80x24--observed.png"
    And  record visual reference "docs/design/screens/inbox/120x40--observed.png"

  @givn.modified @e2e @activity-inbox
  Scenario: Developer opens an activity's details
    Given  a configured account "personal" with login "octo-personal"
    And  an authored pull request "acme/api#42" by "octo-personal"
    And  the watcher has already observed "acme/api#42"
    When  "alice" comments "Can you split this migration?" on "acme/api#42"
    And  passuff runs one check
    And  the developer opens the inbox TUI with keys "enter"
    Then  the TUI shows "Activity api#42"
    And  the TUI shows "comment by @alice"
    And  the TUI shows "acme/api#42"
    And  the TUI shows "Pull request acme/api#42"
    And  the TUI shows "unread"
    And  the TUI shows "Enter open in browser"
    And  the exit status is 0
    Then  record visual reference "docs/design/screens/inbox/80x24--activity-detail.png"
    And  record visual reference "docs/design/screens/inbox/120x40--activity-detail.png"

  @givn.modified @e2e @activity-inbox
  Scenario: Developer opens the pull request from an activity
    Given  a configured account "personal" with login "octo-personal"
    And  an authored pull request "acme/api#42" by "octo-personal"
    And  the watcher has already observed "acme/api#42"
    When  "alice" comments "Can you split this migration?" on "acme/api#42"
    And  passuff runs one check
    And  the developer opens the inbox TUI with keys "enter,enter"
    Then  the browser opened "https://github.com/acme/api#42"
    And  the TUI does not show "Activity api#42"
    And  the exit status is 0
    Then  record visual reference "docs/design/screens/inbox/80x24--pr-opened.png"
    And  record visual reference "docs/design/screens/inbox/120x40--pr-opened.png"
