@givn.delta @pull-request-merge
Feature: Pull request merge

  @givn.modified @e2e @pull-request-merge
  Scenario: Developer merges an approved pull request from the inbox
    Given  a configured account "personal" with login "octo-personal"
    And  an authored pull request "acme/api#42" by "octo-personal"
    And  the watcher has already observed "acme/api#42"
    And  the review decision on "acme/api#42" is "approved"
    And  the merge state on "acme/api#42" is "clean"
    And  the repository "acme/api" allows "squash" and "rebase"
    And  the account "personal" can write to "acme/api"
    And  GitHub reports the merge as "merged"
    When  the developer opens the inbox TUI with keys "tab,m,y"
    Then  the TUI shows "merged acme/api#42"
    And  the exit status is 0
    Then  record visual reference "docs/design/screens/inbox/80x24--merged.png"
    And  record visual reference "docs/design/screens/inbox/120x40--merged.png"
