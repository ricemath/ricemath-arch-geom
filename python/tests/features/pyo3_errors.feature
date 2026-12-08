Feature: pyo3 error classes of pyrmatharchgeom._native_pyo3
  The pyo3 module raises the same error classes as the ctypes layer (pyrmatharchgeom._errors).
  Each scenario is proved by the test function of python/tests/test_bdd_pyo3_errors.py whose name
  is test_ followed by the scenario name with spaces as underscores.

  Scenario: native module builds and imports
    Given the head
    When cargo build --manifest-path python/pyo3/Cargo.toml runs
    Then it builds a cdylib whose Python module name is pyrmatharchgeom._native_pyo3 with abi3-py311

  Scenario: pyo3 package is outside the root workspace
    Given the root Cargo.toml
    When cargo metadata runs at the root
    Then python/pyo3 is not a workspace member
    And the root lint tables are equal to those in python/pyo3/Cargo.toml

  Scenario: error classes match the ctypes layer
    Given python/pyrmatharchgeom/_errors.py and the pyo3 module
    When their exception classes are compared
    Then each class exists in both with the same name, base classes, fields and status number

  Scenario: each status maps to the ctypes class
    Given each C status that the ctypes layer knows, and one unknown status
    When the matching Rust error goes through the pyo3 module
    Then Python gets the same class, fields and message that the ctypes layer raises

  Scenario: file set is kept
    Given the head
    When the changed files are listed
    Then no file in src/, capi/, wasm/ or the fixtures is changed
    And the root Cargo.toml changes only in the workspace exclude
