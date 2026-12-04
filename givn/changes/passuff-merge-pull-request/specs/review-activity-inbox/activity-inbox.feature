@givn.delta @activity-inbox
Feature: Activity inbox

  @givn.modified @wip @activity-inbox
  Scenario: A version-1 state loads with empty history
    Given  a configured account "personal" with login "octo-personal"
    And  a version-1 state file with one watched pull request
    When  the developer lists all activity
    Then  the transcript reports "no activity"
    And  the state file version is 3
    When  the developer asks for status
    Then  the transcript reports "acme/api#42 open CI passing"
