Feature: Ada uncertainty forms, first half of the missing list
  Each scenario is proved by the Ada test ada/tests/run_tests-volume_tests.adb (procedures
  Reference_Rows, Measured_Behaviour, Gable_Behaviour) and by the test function of
  tests/test_bdd_ada_uncertain_forms.py whose name is test_ followed by the scenario name with
  spaces as underscores.

  Scenario: First half has uncertainty forms
    Given the alphabetical list of functions with a _u or _propagate form in capi/include/ and none in ada/
    When the Ada library is built
    Then average_end_area_volume, cone_frustum_volume, frustum_volume and gable_end_area have Measured overloads

  Scenario: First half agrees with the reference
    Given the reference rows of tests/data/uncertain_reference.tsv
    When the Ada form runs on the inputs of each row
    Then the value, the standard deviation and the gradient agree within the tolerance of the Ada tests

  Scenario: Uncertain value has the plain bits
    Given the same input values
    When the plain call and the new uncertain call run
    Then the two values have the same bits

  Scenario: Correlated inputs
    Given a function with two or more inputs and a correlation that is not zero
    When its new form runs
    Then the standard deviation agrees with the correlated sum and differs from the independent one

  Scenario: Seam and near-limit inputs
    Given a seam input and a near-limit input
    When the new form runs
    Then the unavailable output and the near_limit warning are the same as in the Rust core

  Scenario: Remaining functions have uncertainty forms
    Given the functions with a _u or _propagate form in capi/include/ that ada/ does not have
    When the second half is written
    Then Resultant_Slope, Overhang_Shade, Overhang_Projection and Fin_Shade have Measured overloads and the other functions are named in the commit message as remaining

  Scenario: Second half agrees with the reference
    Given the rows of tests/data/uncertain_reference_ada2.tsv made by tools/oracle/uncertain_reference_ada2.py
    When the Ada form runs on the inputs of each row
    Then the value, the standard deviation and the gradient agree within the tolerance of the Ada tests

  Scenario: Second half value has the plain bits
    Given the same input values
    When the plain call and the new uncertain call run
    Then the two values have the same bits

  Scenario: Second half correlated, seam and near-limit inputs
    Given a correlated, a seam and a near-limit input
    When the new form runs
    Then the standard deviation, the unavailable output and the near_limit warning are as in the Rust core
