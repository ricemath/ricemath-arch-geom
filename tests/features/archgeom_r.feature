Feature: Uncertain scalar inputs in R
  Each scenario is proved by the test_that block of r/tests/testthat/test-uncertain.R with the
  scenario name, and by the test function of tests/test_bdd_archgeom_r.py whose name is test_
  followed by the scenario name with spaces as underscores.

  Scenario: R plain compatibility
    Given baseline plain numbers and invalid nominal inputs
    When every in-scope R function runs
    Then signature, errors and results stay unchanged and no Imports entry is added

  Scenario: R measured inputs
    Given offline S3 uncertain objects mixed with plain numbers
    When the existing R names run
    Then each available field has the plain nominal and the reference uncertainty

  Scenario: R preserves correlations
    Given correlated inputs and one measured input reused across two calls
    When the caller subtracts the results
    Then the difference has the uncertainty of the combined derivative

  Scenario: R rejects invalid inputs
    Given a bad std_dev, an invalid nominal, a C error or an uncertain array element
    When the R binding runs
    Then the error names the input and uses the binding error class

  Scenario: R warns at input limits
    Given an in-range input whose two-standard-deviation interval leaves its range
    When R evaluates the function
    Then it returns the full result and warns with class near_limit naming the input

  Scenario: R propagates corners
    Given a seam within two standard deviations with a small step
    When R returns a result
    Then it warns with near_limit and the deviation is widened by the step

  Scenario: R reports jumps
    Given a seam within two standard deviations with a large step
    When R returns a result
    Then the affected field is NA with its reason and other fields keep their values

  Scenario: R contract and guardrails
    Given the R changes
    When the tests run
    Then each takes under one minute and the exports are unchanged
