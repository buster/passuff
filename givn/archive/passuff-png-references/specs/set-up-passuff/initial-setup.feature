@givn.delta @initial-setup
Feature: Initial setup

  @givn.modified @e2e @initial-setup
  Scenario: Developer sets up passuff on first run
    Given  no configuration file exists
    When  the developer runs setup with:
      | label | personal |
      | auth | gh_oauth |
      | login | octo-personal |
      | watch | all |
    Then  the configuration is created
    And  the configuration contains account "personal"
    And  the configuration contains auth "gh_oauth"
    And  the configuration does not contain "token"
    When  the developer opens the inbox TUI
    Then  the TUI shows "personal"
    And  the exit status is 0
    Then  record visual reference "docs/design/screens/inbox/80x24--setup.png"
    And  record visual reference "docs/design/screens/inbox/120x40--setup.png"
