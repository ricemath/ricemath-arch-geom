Feature: Uncertain scalar inputs in Python
  Each scenario is proved by the test function of tests/test_bdd_archgeom_python.py whose name is
  test_ followed by the scenario name with spaces as underscores.

  Scenario: Python plain compatibility
    Given baseline plain calls and invalid nominal inputs
    When every in-scope Python function runs
    Then signatures, errors and results stay unchanged and no uncertainty attribute is inspected

  Scenario: Python measured inputs
    Given offline objects with nominal and std_dev mixed with plain numbers
    When the existing Python names run
    Then each output has the plain nominal and the reference uncertainty

  Scenario: Python preserves correlations
    Given correlated objects and one measured input reused across two calls
    When the caller subtracts the results
    Then the difference has the uncertainty of the combined derivative

  Scenario: Python rejects invalid inputs
    Given a bad std_dev, an invalid nominal, a C error or an uncertain array element
    When the binding runs
    Then the error names the input and keeps the plain class

  Scenario: Python warns at input limits
    Given an input whose two-standard-deviation interval leaves its range
    When Python evaluates the function
    Then it returns the result and warns with NearLimitWarning naming the input

  Scenario: Python propagates corners
    Given a nearby seam with a small output step
    When Python returns a result
    Then the result is uncertain and carries the near-limit warning

  Scenario: Python reports jumps
    Given a nearby seam with a large output step
    When Python returns a result
    Then the field is None with its reason in the unavailable mapping

  Scenario: Python contract and guardrails
    Given the Python changes
    When the stub is checked
    Then the plain signature precedes the uncertain overload
