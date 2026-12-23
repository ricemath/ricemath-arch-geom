Feature: Overview page of the library
  Scenario: Explain the library purpose
    Given docs/pages/functions.md
    When the opening of In plain words is inspected
    Then 1 or 2 everyday sentences explain the purpose before the named lists
  Scenario: Show concrete tasks and users
    Given the public functions
    Then 3 to 8 task bullets link to function sections and 2 to 5 profession bullets exist
  Scenario: Explain topics with a worked example
    Given the major topics
    Then each topic bullet has an English Wikipedia link and the example result is reproducible
  Scenario: Define unfamiliar terms
    Given Words to know
    Then its terms link to English Wikipedia where a suitable article exists
  Scenario: Map related calls
    Given Words to know
    Then How the parts fit together follows it
  Scenario: Provide safe accessible drawings
    Given the drawings
    Then there are 1 to 4 SVGs of at most 40 KB with title and desc and no script or external reference
  Scenario: Preserve documented facts
    Given the revised prose
    Then each drawing says illustration, not to scale or uses values from the code
  Scenario: Respect execution guardrails
    Given the acceptance checks
    Then each test finishes in under one minute
