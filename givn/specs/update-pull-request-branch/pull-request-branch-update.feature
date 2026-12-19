@pull-request-branch-update
Feature: Pull request branch update

  @pull-request-branch-update
  Scenario: A behind pull request offers the two update methods
    Given  a configured account "personal" with login "octo-personal"
    And  an authored pull request "acme/api#42" by "octo-personal"
    And  the watcher has already observed "acme/api#42"
    And  the head of "acme/api#42" is "1a2b3c"
    And  the merge state on "acme/api#42" is "behind"
    And  the account "personal" can write to "acme/api"
    When  the developer opens the branch update action for "acme/api#42"
    Then  the TUI shows "Update acme/api#42"
    And  the TUI shows "acting account: personal"
    And  the TUI shows "rebase"
    And  the TUI shows "merge base into branch"
    And  the TUI shows "head 1a2b3c"

  @pull-request-branch-update
  Scenario: A pull request that is not behind does not offer the update
    Given  a configured account "personal" with login "octo-personal"
    And  an authored pull request "acme/api#42" by "octo-personal"
    And  the watcher has already observed "acme/api#42"
    And  the merge state on "acme/api#42" is "clean"
    And  the account "personal" can write to "acme/api"
    When  the developer opens the branch update action for "acme/api#42"
    Then  the TUI reports "update unavailable: merge state clean"
    And  the TUI does not show "Update acme/api#42"

  @pull-request-branch-update
  Scenario: A read-only watching account leaves the update to another writer
    Given  a configured account "personal" with login "octo-personal"
    And  a configured account "work" with login "octo-work"
    And  an authored pull request "acme/api#42" by "octo-personal"
    And  an authored pull request "acme/api#43" by "octo-work"
    And  the watcher has already observed "acme/api#42"
    And  the watcher has already observed "acme/api#43"
    And  the account "work" does not watch "acme/api#42"
    And  the merge state on "acme/api#42" is "behind"
    And  the account "personal" cannot write to "acme/api"
    And  the account "work" can write to "acme/api"
    When  the developer opens the branch update action for "acme/api#42"
    Then  the TUI shows "acting account: work"
    And  the TUI does not show "acting account: personal"

  @pull-request-branch-update
  Scenario: A read-only account with no writer leaves the update unavailable
    Given  a configured account "personal" with login "octo-personal"
    And  an authored pull request "acme/api#42" by "octo-personal"
    And  the watcher has already observed "acme/api#42"
    And  the merge state on "acme/api#42" is "behind"
    And  the account "personal" cannot write to "acme/api"
    When  the developer opens the branch update action for "acme/api#42"
    Then  the TUI reports "update unavailable: no acting account"
    And  the TUI does not show "Update acme/api#42"

  @pull-request-branch-update
  Scenario: A changed head refuses the update before the request
    Given  a configured account "personal" with login "octo-personal"
    And  an authored pull request "acme/api#42" by "octo-personal"
    And  the watcher has already observed "acme/api#42"
    And  the head of "acme/api#42" is "1a2b3c"
    And  the merge state on "acme/api#42" is "behind"
    And  the account "personal" can write to "acme/api"
    When  the developer opens the branch update action for "acme/api#42"
    And  the head of "acme/api#42" changes to "9d8e7f"
    And  the developer confirms the branch update
    Then  the TUI reports "update refused: head changed"
    And  the branch update request was not sent

  @pull-request-branch-update
  Scenario: A pending action blocks another update
    Given  a configured account "personal" with login "octo-personal"
    And  an authored pull request "acme/api#42" by "octo-personal"
    And  the watcher has already observed "acme/api#42"
    And  the merge state on "acme/api#42" is "behind"
    And  the account "personal" can write to "acme/api"
    And  a merge is pending on "acme/api#42"
    When  the developer opens the branch update action for "acme/api#42"
    Then  the TUI reports "update unavailable: a merge is pending"

  @pull-request-branch-update
  Scenario: A pending action that appears after the overlay opens refuses the update
    Given  a configured account "personal" with login "octo-personal"
    And  an authored pull request "acme/api#42" by "octo-personal"
    And  the watcher has already observed "acme/api#42"
    And  the head of "acme/api#42" is "1a2b3c"
    And  the merge state on "acme/api#42" is "behind"
    And  the account "personal" can write to "acme/api"
    When  the developer opens the branch update action for "acme/api#42"
    And  a merge starts pending for "acme/api#42"
    And  the developer confirms the branch update
    Then  the TUI reports "update refused: a merge is pending"
    And  the branch update request was not sent
    And  the pending action on "acme/api#42" is present

  @pull-request-branch-update
  Scenario: A merge state that changes after the overlay opens refuses the update
    Given  a configured account "personal" with login "octo-personal"
    And  an authored pull request "acme/api#42" by "octo-personal"
    And  the watcher has already observed "acme/api#42"
    And  the head of "acme/api#42" is "1a2b3c"
    And  the merge state on "acme/api#42" is "behind"
    And  the account "personal" can write to "acme/api"
    When  the developer opens the branch update action for "acme/api#42"
    And  the merge state on "acme/api#42" changes to "clean"
    And  the developer confirms the branch update
    Then  the TUI reports "update refused: merge state clean"
    And  the branch update request was not sent

  @pull-request-branch-update
  Scenario: A pull request that closes after the overlay opens refuses the update
    Given  a configured account "personal" with login "octo-personal"
    And  an authored pull request "acme/api#42" by "octo-personal"
    And  the watcher has already observed "acme/api#42"
    And  the head of "acme/api#42" is "1a2b3c"
    And  the merge state on "acme/api#42" is "behind"
    And  the account "personal" can write to "acme/api"
    When  the developer opens the branch update action for "acme/api#42"
    And  the pull request "acme/api#42" closes
    And  the developer confirms the branch update
    Then  the TUI reports "update refused: pull request closed"
    And  the branch update request was not sent

  @pull-request-branch-update
  Scenario: A read-only acting account cannot update after the overlay opens
    Given  a configured account "personal" with login "octo-personal"
    And  an authored pull request "acme/api#42" by "octo-personal"
    And  the watcher has already observed "acme/api#42"
    And  the head of "acme/api#42" is "1a2b3c"
    And  the merge state on "acme/api#42" is "behind"
    And  the account "personal" can write to "acme/api"
    When  the developer opens the branch update action for "acme/api#42"
    And  the account "personal" loses write access to "acme/api"
    And  the developer confirms the branch update
    Then  the TUI reports "update refused: no acting account"
    And  the branch update request was not sent
    And  the pending action on "acme/api#42" is cleared

  @pull-request-branch-update
  Scenario Outline: The chosen update method is sent
    Given  a configured account "personal" with login "octo-personal"
    And  an authored pull request "acme/api#42" by "octo-personal"
    And  the watcher has already observed "acme/api#42"
    And  the head of "acme/api#42" is "1a2b3c"
    And  the merge state on "acme/api#42" is "behind"
    And  the account "personal" can write to "acme/api"
    And  GitHub reports the update as "updated"
    When  the developer opens the branch update action for "acme/api#42"
    And  the developer chooses the update method "<method>"
    And  the developer confirms the branch update
    Then  the TUI reports "updated acme/api#42"
    And  the branch update request used method "<method>"
    And  the branch update request used head "1a2b3c"
    Examples:
      | method |
      | rebase |
      | merge base into branch |

  @pull-request-branch-update
  Scenario: An update failure reports the reason and clears the pending action
    Given  a configured account "personal" with login "octo-personal"
    And  an authored pull request "acme/api#42" by "octo-personal"
    And  the watcher has already observed "acme/api#42"
    And  the head of "acme/api#42" is "1a2b3c"
    And  the merge state on "acme/api#42" is "behind"
    And  the account "personal" can write to "acme/api"
    And  GitHub reports the update as "failed"
    When  the developer opens the branch update action for "acme/api#42"
    And  the developer confirms the branch update
    Then  the TUI reports "failed acme/api#42: merge conflict"
    And  the pending action on "acme/api#42" is cleared
    And  the observed head of "acme/api#42" is "1a2b3c"

  @pull-request-branch-update
  Scenario: A pending update left by a previous run is reported failed
    Given  a configured account "personal" with login "octo-personal"
    And  an authored pull request "acme/api#42" by "octo-personal"
    And  the watcher has already observed "acme/api#42"
    And  the merge state on "acme/api#42" is "behind"
    And  the account "personal" can write to "acme/api"
    And  a branch update is pending on "acme/api#42"
    When  passuff restarts
    Then  the pending action on "acme/api#42" is cleared
    And  the branch update result on "acme/api#42" is "branch update result unavailable"

  @pull-request-branch-update
  Scenario: A branch update changes the head without a notification
    Given  a configured account "personal" with login "octo-personal"
    And  an authored pull request "acme/api#42" by "octo-personal"
    And  the watcher has already observed "acme/api#42"
    And  the head of "acme/api#42" is "1a2b3c"
    And  the merge state on "acme/api#42" is "behind"
    And  the account "personal" can write to "acme/api"
    And  GitHub reports the update as "updated"
    When  the developer opens the branch update action for "acme/api#42"
    And  the developer confirms the branch update
    And  the watcher observes the updated pull request
    Then  the transcript reports no notifications
    And  the observed head of "acme/api#42" is "9d8e7f"

  @e2e @pull-request-branch-update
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
