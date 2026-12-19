@givn.delta @pull-request-branch-update
Feature: Pull request branch update

  @givn.modified @e2e @pull-request-branch-update
  Scenario: Developer updates a behind pull request branch from the inbox
    Given  a configured account "personal" with login "octo-personal"
    And  an authored pull request "acme/api#42" by "octo-personal"
    And  the watcher has already observed "acme/api#42"
    And  the merge state on "acme/api#42" is "behind"
    And  the account "personal" can write to "acme/api"
    And  GitHub reports the update as "updated"
    When  the developer opens the inbox TUI with keys "tab,u,y"
    Then  the TUI shows "updated acme/api#42"
    And  the exit status is 0
    Then  record visual reference "docs/design/screens/inbox/80x24--updated.png"
    And  record visual reference "docs/design/screens/inbox/120x40--updated.png"
