Feature: Uncertain scalar inputs in Perl
  Each scenario is proved by the test function of tests/test_bdd_archgeom_perl_uncertainty.py whose
  name is test_ followed by the scenario name with spaces as underscores. The Perl runtime tests
  are in perl/t/40-uncertain.t and run when FFI::Platypus and the C library are present.

  Scenario: Plain Perl compatibility
    Given plain numbers and existing invalid-input cases
    When every in-scope Perl function runs
    Then the plain call goes to the plain function unchanged

  Scenario: Perl reference results
    Given tests/data/uncertain_reference.tsv
    When each Perl function receives measured records
    Then value, std_dev and gradient agree with the reference

  Scenario: Perl uncertainty propagation
    Given measured inputs with standard deviations
    When the calculation propagates uncertainty
    Then independent inputs pass no correlation and the page shows the gradient for linked inputs

  Scenario: Perl input errors
    Given an Uncertain object or a bad std_dev
    When the function runs
    Then an error names correlation loss or std_dev

  Scenario: Perl limit warnings
    Given an input whose two-standard-deviation interval leaves its range
    When the function runs
    Then carp gives a near_limit warning naming the input

  Scenario: Perl corners and jumps
    Given a seam near an input
    When the function runs
    Then a jump gives undef with an unavailable reason map

  Scenario: Perl usage page
    Given docs/perl.md
    When the documentation checks run
    Then the plain call comes first and the measured section follows

  Scenario: Perl integration gate
    Given the Perl changes
    When the gate runs
    Then the new module is in the manifest and the test is under one minute
