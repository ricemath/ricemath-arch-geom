I will address the reported Pyright error in the assistant checker.
I will read the repository rules and existing checker before editing.
I will preserve example serialization and run focused lint and assistant checks.
The full project gate is reserved for factory validation in this session.
The callable check resolved attribute access; Pyright also required the named-tuple dictionary return type. Added that type cast without changing record serialization. Catalog check and self-test both pass for 43 functions and 43 questions; package tests are running.
Finished: Pyright reports 0 errors; Ruff lint and formatting pass. All 3 assistant tests pass for both source and installed wheel. Rechecked catalog/self-test after the final cast, and verified named-tuple and nested-dataclass serialization directly. Full gate remains for the factory as required.
