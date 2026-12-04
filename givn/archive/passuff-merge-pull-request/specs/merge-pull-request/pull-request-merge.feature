@givn.delta @pull-request-merge
Feature: Pull request merge

  @givn.added @pull-request-merge
  Scenario: An approved, clean pull request offers merge
    Given  a configured account "personal" with login "octo-personal"
    And  an authored pull request "acme/api#42" by "octo-personal"
    And  the watcher has already observed "acme/api#42"
    And  the head of "acme/api#42" is "1a2b3c"
    And  the review decision on "acme/api#42" is "approved"
    And  the merge state on "acme/api#42" is "clean"
    And  the repository "acme/api" allows "squash" and "rebase"
    And  the account "personal" can write to "acme/api"
    When  the developer opens the merge action for "acme/api#42"
    Then  the TUI shows "Merge acme/api#42"
    And  the TUI shows "squash"
    And  the TUI shows "rebase"
    And  the TUI shows "head 1a2b3c"

  @givn.added @pull-request-merge
  Scenario: A pull request without an approving review does not offer merge
    Given  a configured account "personal" with login "octo-personal"
    And  an authored pull request "acme/api#42" by "octo-personal"
    And  the watcher has already observed "acme/api#42"
    And  the review decision on "acme/api#42" is "changes requested"
    And  the merge state on "acme/api#42" is "clean"
    And  the repository "acme/api" allows "squash" and "rebase"
    And  the account "personal" can write to "acme/api"
    When  the developer opens the merge action for "acme/api#42"
    Then  the TUI reports "merge unavailable: review decision changes requested"
    And  the TUI does not show "Merge acme/api#42"

  @givn.added @pull-request-merge
  Scenario: A blocked merge state does not offer merge
    Given  a configured account "personal" with login "octo-personal"
    And  an authored pull request "acme/api#42" by "octo-personal"
    And  the watcher has already observed "acme/api#42"
    And  the review decision on "acme/api#42" is "approved"
    And  the merge state on "acme/api#42" is "blocked"
    And  the repository "acme/api" allows "squash" and "rebase"
    And  the account "personal" can write to "acme/api"
    When  the developer opens the merge action for "acme/api#42"
    Then  the TUI reports "merge unavailable: merge state blocked"

  @givn.added @pull-request-merge
  Scenario Outline: The repository's allowed methods filter the merge strategies
    Given  a configured account "personal" with login "octo-personal"
    And  an authored pull request "acme/api#42" by "octo-personal"
    And  the watcher has already observed "acme/api#42"
    And  the review decision on "acme/api#42" is "approved"
    And  the merge state on "acme/api#42" is "clean"
    And  the repository "acme/api" allows "<allowed>"
    And  the account "personal" can write to "acme/api"
    When  the developer opens the merge action for "acme/api#42"
    Then  the TUI shows "<visible>"
    And  the TUI does not show "<hidden>"

    Examples:
      | allowed | visible | hidden |
      | squash  | squash  | rebase |
      | rebase  | rebase  | squash |

  @givn.added @pull-request-merge
  Scenario: A repository that allows neither squash nor rebase does not offer merge
    Given  a configured account "personal" with login "octo-personal"
    And  an authored pull request "acme/api#42" by "octo-personal"
    And  the watcher has already observed "acme/api#42"
    And  the review decision on "acme/api#42" is "approved"
    And  the merge state on "acme/api#42" is "clean"
    And  the repository "acme/api" allows "merge commit"
    And  the account "personal" can write to "acme/api"
    When  the developer opens the merge action for "acme/api#42"
    Then  the TUI reports "merge unavailable: no allowed strategy"
    And  the TUI does not show "Merge acme/api#42"

  @givn.added @pull-request-merge
  Scenario: A read-only watching account leaves the merge to another writer
    Given  a configured account "personal" with login "octo-personal"
    And  a configured account "work" with login "octo-work"
    And  an authored pull request "acme/api#42" by "octo-personal"
    And  an authored pull request "acme/api#43" by "octo-work"
    And  the watcher has already observed "acme/api#42"
    And  the watcher has already observed "acme/api#43"
    And  the account "work" does not watch "acme/api#42"
    And  the review decision on "acme/api#42" is "approved"
    And  the merge state on "acme/api#42" is "clean"
    And  the repository "acme/api" allows "squash" and "rebase"
    And  the account "personal" cannot write to "acme/api"
    And  the account "work" can write to "acme/api"
    When  the developer opens the merge action for "acme/api#42"
    Then  the TUI shows "acting account: work"
    And  the TUI does not show "acting account: personal"

  @givn.added @pull-request-merge
  Scenario: A read-only account with no writer leaves merge unavailable
    Given  a configured account "personal" with login "octo-personal"
    And  an authored pull request "acme/api#42" by "octo-personal"
    And  the watcher has already observed "acme/api#42"
    And  the review decision on "acme/api#42" is "approved"
    And  the merge state on "acme/api#42" is "clean"
    And  the repository "acme/api" allows "squash" and "rebase"
    And  the account "personal" cannot write to "acme/api"
    When  the developer opens the merge action for "acme/api#42"
    Then  the TUI reports "merge unavailable: no acting account"
    And  the TUI does not show "Merge acme/api#42"

  @givn.added @pull-request-merge
  Scenario: A changed head refuses the merge before the request
    Given  a configured account "personal" with login "octo-personal"
    And  an authored pull request "acme/api#42" by "octo-personal"
    And  the watcher has already observed "acme/api#42"
    And  the review decision on "acme/api#42" is "approved"
    And  the merge state on "acme/api#42" is "clean"
    And  the repository "acme/api" allows "squash" and "rebase"
    And  the account "personal" can write to "acme/api"
    When  the developer opens the merge action for "acme/api#42"
    And  the head of "acme/api#42" changes to "9d8e7f"
    And  the developer confirms the merge
    Then  the TUI reports "merge refused: head changed"
    And  the merge request was not sent

  @givn.added @pull-request-merge
  Scenario: A stacked merge names the downstack members
    Given  a configured account "personal" with login "octo-personal"
    And  an authored pull request "acme/api#42" by "octo-personal"
    And  an authored pull request "acme/api#43" by "octo-personal"
    And  the watcher has already observed "acme/api#42"
    And  the watcher has already observed "acme/api#43"
    And  the review decision on "acme/api#42" is "approved"
    And  the review decision on "acme/api#43" is "approved"
    And  the merge state on "acme/api#42" is "clean"
    And  the merge state on "acme/api#43" is "clean"
    And  the repository "acme/api" allows "squash" and "rebase"
    And  the account "personal" can write to "acme/api"
    And  GitHub reports stack 7 for "acme/api#42" at position 1 of 2 with base "main"
    And  GitHub reports stack 7 for "acme/api#43" at position 2 of 2 with base "main"
    And  GitHub reports the merge as "merged"
    When  the developer opens the merge action for "acme/api#43"
    Then  the TUI shows "Merge acme/api#43"
    And  the TUI shows "acme/api#42"
    And  the TUI shows "acme/api#43"
    When  the developer confirms the merge
    Then  the TUI reports "merged acme/api#43 (with acme/api#42)"
    And  the merge request names "acme/api#43"
    And  the merge request used the async channel

  @givn.added @pull-request-merge
  Scenario Outline: The merge result is reported
    Given  a configured account "personal" with login "octo-personal"
    And  an authored pull request "acme/api#42" by "octo-personal"
    And  the watcher has already observed "acme/api#42"
    And  the review decision on "acme/api#42" is "approved"
    And  the merge state on "acme/api#42" is "clean"
    And  the repository "acme/api" allows "squash" and "rebase"
    And  the account "personal" can write to "acme/api"
    And  GitHub reports the merge as "<result>"
    When  the developer opens the merge action for "acme/api#42"
    And  the developer confirms the merge
    Then  the TUI reports "<reported>"

    Examples:
      | result  | reported             |
      | merged  | merged acme/api#42   |
      | enqueued | enqueued acme/api#42 |
      | failed  | failed acme/api#42: branch protection |

  @givn.added @pull-request-merge
  Scenario: A pending merge is polled to a final result
    Given  a configured account "personal" with login "octo-personal"
    And  an authored pull request "acme/api#42" by "octo-personal"
    And  the watcher has already observed "acme/api#42"
    And  the review decision on "acme/api#42" is "approved"
    And  the merge state on "acme/api#42" is "clean"
    And  the repository "acme/api" allows "squash" and "rebase"
    And  the account "personal" can write to "acme/api"
    And  GitHub reports the merge as "pending" then "merged"
    When  the developer opens the merge action for "acme/api#42"
    And  the developer confirms the merge
    Then  the TUI reports "merged acme/api#42"

  @givn.added @pull-request-merge
  Scenario: A pending action blocks another merge
    Given  a configured account "personal" with login "octo-personal"
    And  an authored pull request "acme/api#42" by "octo-personal"
    And  the watcher has already observed "acme/api#42"
    And  the review decision on "acme/api#42" is "approved"
    And  the merge state on "acme/api#42" is "clean"
    And  the repository "acme/api" allows "squash" and "rebase"
    And  the account "personal" can write to "acme/api"
    And  a merge is pending on "acme/api#42"
    When  the developer opens the merge action for "acme/api#42"
    Then  the TUI reports "merge unavailable: a merge is pending"

  @givn.added @pull-request-merge
  Scenario: A merge requested through the inbox is recorded read and does not notify
    Given  a configured account "personal" with login "octo-personal"
    And  an authored pull request "acme/api#42" by "octo-personal"
    And  the watcher has already observed "acme/api#42"
    And  the review decision on "acme/api#42" is "approved"
    And  the merge state on "acme/api#42" is "clean"
    And  the repository "acme/api" allows "squash" and "rebase"
    And  the account "personal" can write to "acme/api"
    And  GitHub reports the merge as "merged"
    When  the developer opens the merge action for "acme/api#42"
    And  the developer confirms the merge
    And  the watcher observes the merged pull request
    Then  the transcript reports no notifications
    And  the activity "Merged" is read

  @givn.added @pull-request-merge
  Scenario: A merge performed outside passuff still notifies
    Given  a configured account "personal" with login "octo-personal"
    And  an authored pull request "acme/api#42" by "octo-personal"
    And  the watcher has already observed "acme/api#42"
    And  the pull request "acme/api#42" is "merged"
    When  passuff runs one check
    Then  the transcript reports "Merged"

  @givn.added @pull-request-merge
  Scenario: A writer account merges a pull request watched by another account
    Given  a configured account "personal" with login "octo-personal"
    And  a configured account "work" with login "octo-work"
    And  an authored pull request "acme/api#42" by "octo-personal"
    And  an authored pull request "acme/api#43" by "octo-work"
    And  the watcher has already observed "acme/api#42"
    And  the watcher has already observed "acme/api#43"
    And  the review decision on "acme/api#42" is "approved"
    And  the merge state on "acme/api#42" is "clean"
    And  the repository "acme/api" allows "squash" and "rebase"
    And  the account "personal" cannot write to "acme/api"
    And  the account "work" can write to "acme/api"
    And  the head of "acme/api#42" is "1a2b3c"
    And  GitHub reports the merge as "merged"
    When  the developer opens the merge action for "acme/api#42"
    Then  the TUI shows "acting account: work"
    When  the developer confirms the merge
    Then  the TUI reports "merged acme/api#42"
    And  the merge request names "acme/api#42"
    And  the merge request used the synchronous channel

  @givn.added @pull-request-merge
  Scenario: The merge request carries the confirmed strategy and head
    Given  a configured account "personal" with login "octo-personal"
    And  an authored pull request "acme/api#42" by "octo-personal"
    And  the watcher has already observed "acme/api#42"
    And  the review decision on "acme/api#42" is "approved"
    And  the merge state on "acme/api#42" is "clean"
    And  the repository "acme/api" allows "squash" and "rebase"
    And  the account "personal" can write to "acme/api"
    And  the head of "acme/api#42" is "1a2b3c"
    And  GitHub reports the merge as "merged"
    When  the developer opens the merge action for "acme/api#42"
    And  the developer confirms the merge
    Then  the merge request used strategy "squash"
    And  the merge request used head "1a2b3c"
    And  the pending action on "acme/api#42" is cleared

  @givn.added @pull-request-merge
  Scenario: A pending action that appears after the overlay opens refuses the merge
    Given  a configured account "personal" with login "octo-personal"
    And  an authored pull request "acme/api#42" by "octo-personal"
    And  the watcher has already observed "acme/api#42"
    And  the review decision on "acme/api#42" is "approved"
    And  the merge state on "acme/api#42" is "clean"
    And  the repository "acme/api" allows "squash" and "rebase"
    And  the account "personal" can write to "acme/api"
    When  the developer opens the merge action for "acme/api#42"
    And  a merge starts pending for "acme/api#42"
    And  the developer confirms the merge
    Then  the TUI reports "merge refused: a merge is pending"
    And  the merge request was not sent
    And  the pending action on "acme/api#42" is present

  @givn.added @pull-request-merge
  Scenario: A review decision that changes after the overlay opens refuses the merge
    Given  a configured account "personal" with login "octo-personal"
    And  an authored pull request "acme/api#42" by "octo-personal"
    And  the watcher has already observed "acme/api#42"
    And  the review decision on "acme/api#42" is "approved"
    And  the merge state on "acme/api#42" is "clean"
    And  the repository "acme/api" allows "squash" and "rebase"
    And  the account "personal" can write to "acme/api"
    When  the developer opens the merge action for "acme/api#42"
    And  the review decision on "acme/api#42" changes to "changes requested"
    And  the developer confirms the merge
    Then  the TUI reports "merge refused: review decision changes requested"
    And  the merge request was not sent

  @givn.added @pull-request-merge
  Scenario: A merge state that changes after the overlay opens refuses the merge
    Given  a configured account "personal" with login "octo-personal"
    And  an authored pull request "acme/api#42" by "octo-personal"
    And  the watcher has already observed "acme/api#42"
    And  the review decision on "acme/api#42" is "approved"
    And  the merge state on "acme/api#42" is "clean"
    And  the repository "acme/api" allows "squash" and "rebase"
    And  the account "personal" can write to "acme/api"
    When  the developer opens the merge action for "acme/api#42"
    And  the merge state on "acme/api#42" changes to "blocked"
    And  the developer confirms the merge
    Then  the TUI reports "merge refused: merge state blocked"
    And  the merge request was not sent

  @givn.added @pull-request-merge
  Scenario: A pull request that closes after the overlay opens refuses the merge
    Given  a configured account "personal" with login "octo-personal"
    And  an authored pull request "acme/api#42" by "octo-personal"
    And  the watcher has already observed "acme/api#42"
    And  the review decision on "acme/api#42" is "approved"
    And  the merge state on "acme/api#42" is "clean"
    And  the repository "acme/api" allows "squash" and "rebase"
    And  the account "personal" can write to "acme/api"
    When  the developer opens the merge action for "acme/api#42"
    And  the pull request "acme/api#42" closes
    And  the developer confirms the merge
    Then  the TUI reports "merge refused: pull request closed"
    And  the merge request was not sent

  @givn.added @pull-request-merge
  Scenario: A failed merge clears the pending action and a later external merge notifies
    Given  a configured account "personal" with login "octo-personal"
    And  an authored pull request "acme/api#42" by "octo-personal"
    And  the watcher has already observed "acme/api#42"
    And  the review decision on "acme/api#42" is "approved"
    And  the merge state on "acme/api#42" is "clean"
    And  the repository "acme/api" allows "squash" and "rebase"
    And  the account "personal" can write to "acme/api"
    And  GitHub reports the merge as "failed"
    When  the developer opens the merge action for "acme/api#42"
    And  the developer confirms the merge
    Then  the TUI reports "failed acme/api#42: branch protection"
    And  the pending action on "acme/api#42" is cleared
    And  the own merge marker on "acme/api#42" is cleared
    When  the pull request "acme/api#42" becomes "merged"
    And  passuff runs one check
    Then  the transcript reports "Merged"

  @givn.added @pull-request-merge
  Scenario: A write failure is reported as failed and does not suppress a later notification
    Given  a configured account "personal" with login "octo-personal"
    And  an authored pull request "acme/api#42" by "octo-personal"
    And  the watcher has already observed "acme/api#42"
    And  the review decision on "acme/api#42" is "approved"
    And  the merge state on "acme/api#42" is "clean"
    And  the repository "acme/api" allows "squash" and "rebase"
    And  the account "personal" can write to "acme/api"
    And  the head of "acme/api#42" is "1a2b3c"
    And  the merge gateway will fail with "transport error"
    When  the developer opens the merge action for "acme/api#42"
    And  the developer confirms the merge
    Then  the TUI reports "failed acme/api#42: transport error"
    And  the pending action on "acme/api#42" is cleared
    And  the own merge marker on "acme/api#42" is cleared
    When  the pull request "acme/api#42" becomes "merged"
    And  passuff runs one check
    Then  the transcript reports "Merged"

  @givn.added @pull-request-merge
  Scenario: A read-only acting account cannot merge after the overlay opens
    Given  a configured account "personal" with login "octo-personal"
    And  an authored pull request "acme/api#42" by "octo-personal"
    And  the watcher has already observed "acme/api#42"
    And  the review decision on "acme/api#42" is "approved"
    And  the merge state on "acme/api#42" is "clean"
    And  the repository "acme/api" allows "squash" and "rebase"
    And  the account "personal" can write to "acme/api"
    And  the head of "acme/api#42" is "1a2b3c"
    When  the developer opens the merge action for "acme/api#42"
    And  the account "personal" loses write access to "acme/api"
    And  the developer confirms the merge
    Then  the TUI reports "merge refused: no acting account"
    And  the merge request was not sent
    And  the pending action on "acme/api#42" is cleared

  @givn.added @pull-request-merge
  Scenario: A pending merge that outlives the poll window is reported unavailable
    Given  a configured account "personal" with login "octo-personal"
    And  an authored pull request "acme/api#42" by "octo-personal"
    And  the watcher has already observed "acme/api#42"
    And  the review decision on "acme/api#42" is "approved"
    And  the merge state on "acme/api#42" is "clean"
    And  the repository "acme/api" allows "squash" and "rebase"
    And  the account "personal" can write to "acme/api"
    And  the head of "acme/api#42" is "1a2b3c"
    And  GitHub reports the merge as "pending"
    When  the developer opens the merge action for "acme/api#42"
    And  the developer confirms the merge
    Then  the TUI reports "failed acme/api#42: merge result unavailable"
    And  the merge was answered within "6" seconds
    And  the pending action on "acme/api#42" is cleared
    And  the own merge marker on "acme/api#42" is cleared
    When  the pull request "acme/api#42" becomes "merged"
    And  passuff runs one check
    Then  the transcript reports "Merged"

  @givn.added @pull-request-merge
  Scenario: A pending merge left by a previous run is reported unavailable
    Given  a configured account "personal" with login "octo-personal"
    And  an authored pull request "acme/api#42" by "octo-personal"
    And  the watcher has already observed "acme/api#42"
    And  a merge is pending on "acme/api#42"
    When  passuff restarts
    Then  the pending action on "acme/api#42" is cleared
    And  the own merge marker on "acme/api#42" is cleared
    And  the merge result on "acme/api#42" is "merge result unavailable"
    When  the pull request "acme/api#42" becomes "merged"
    And  passuff runs one check
    Then  the transcript reports "Merged"

  @givn.added @pull-request-merge
  Scenario: The merge checks the head observed by the watching account
    Given  a configured account "personal" with login "octo-personal"
    And  a configured account "work" with login "octo-work"
    And  an authored pull request "acme/api#42" by "octo-personal"
    And  an authored pull request "acme/api#43" by "octo-work"
    And  the watcher has already observed "acme/api#42"
    And  the watcher has already observed "acme/api#43"
    And  the head of "acme/api#42" is "1a2b3c"
    And  the head of "acme/api#42" observed by "work" is "9d8e7f"
    And  the review decision on "acme/api#42" is "approved"
    And  the merge state on "acme/api#42" is "clean"
    And  the repository "acme/api" allows "squash" and "rebase"
    And  the account "personal" cannot write to "acme/api"
    And  the account "work" can write to "acme/api"
    And  GitHub reports the merge as "merged"
    When  the developer opens the merge action for "acme/api#42"
    Then  the TUI shows "acting account: work"
    When  the developer confirms the merge
    Then  the TUI reports "merged acme/api#42"
    And  the merge request used head "1a2b3c"

  @givn.added @pull-request-merge
  Scenario: A merge as another writer does not notify any watching account
    Given  a configured account "personal" with login "octo-personal"
    And  a configured account "work" with login "octo-work"
    And  an authored pull request "acme/api#42" by "octo-personal"
    And  the pull request "acme/api#42" is assigned to me
    And  the watcher has already observed "acme/api#42"
    And  the review decision on "acme/api#42" is "approved"
    And  the merge state on "acme/api#42" is "clean"
    And  the repository "acme/api" allows "squash" and "rebase"
    And  the account "personal" cannot write to "acme/api"
    And  the account "work" can write to "acme/api"
    And  GitHub reports the merge as "merged"
    When  the developer opens the merge action for "acme/api#42"
    And  the developer confirms the merge
    Then  the TUI reports "merged acme/api#42"
    And  the merge request names "acme/api#42"
    When  the watcher observes the merged pull request
    Then  the transcript reports no notifications
    And  the activity "Merged" is read

  @e2e @givn.added @pull-request-merge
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
