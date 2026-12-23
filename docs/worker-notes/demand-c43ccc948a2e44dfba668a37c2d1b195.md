I will trace the three Python replay coverage failures after reading the repository plan and rules.
I will keep the existing task plan and fixture data unchanged and make the smallest source correction.
I will run the focused replay tests, then the configured project gate, and record the results here.
The merged C API has four polygon buffer exports while Python still intentionally awaits those wrappers; adjusted coverage to exclude only the locked pending set and retain rejection of other missing wrappers.
Focused replay tests pass: 8 passed in 0.32s, including both waiting-list mutations and missing-wrapper rejection; Ruff lint passes. Investigating formatter version/config before the complete gate.
