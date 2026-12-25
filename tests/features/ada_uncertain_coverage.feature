Feature: Ada uncertainty coverage gate
  Each scenario is proved by the test function of tests/test_bdd_ada_uncertain_coverage.py whose
  name is test_ followed by the scenario name with spaces as underscores. The check is
  tools/check_ada_uncertain_coverage.py; tools/gate.sh runs it.

  Scenario: All functions are covered
    Given the C header and ada/ of the repository
    When the coverage test runs
    Then it passes, because each function with an uncertainty form in the header has one in ada/ or is in the reasoned list

  Scenario: A removed form fails
    Given a temporary copy of ada/ with one uncertainty form removed
    When the coverage test runs on the copy
    Then it fails and its message gives the name of that function

  Scenario: The f32 form counts with its f64 form
    Given a header copy with an _f32 form and an f64 form of one function
    When the coverage test makes its list
    Then the two forms count as one function

  Scenario: A reason is necessary
    Given an entry in the reasoned list with an empty reason or the reason 'Not written yet'
    When the coverage test runs
    Then it fails and gives the name of the entry

  Scenario: The user page shows the functions
    Given the user page docs/ada.md
    When the documentation scenario reads it
    Then it contains each function that has an uncertainty form in ada/, one example of a plain call and one example with an uncertainty

  Scenario: Generated files are current
    Given the committed repository
    When the generators run again
    Then no generated file changes
