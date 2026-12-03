This attempt reviews the existing Python part 2 implementation and post-check findings.
I will reduce the change to the 400-line budget by reusing existing helpers.
I will run Python lint, focused tests, and the declared project gate.
The previous implementation is present; I preserved base exports and compacted added stub signatures to reduce patch churn.
Focused Python tests passed: 1,915 cases in 3.43 seconds; refurb produced no findings. Further compaction reuses native argument declarations.
