I inspected the pinned base workflow and changelog text; the CI workflow has the old ricemath-gate digest.
The required notes directory did not exist, so I created it and recorded the task plan here.
Next I will locate all literal occurrences, update only the authorized references, and verify the release workflow is untouched.
The old digest was present in ci.yml and the prerequisite assertion; both now use the requested digest.
I added the one changelog line and kept release-ci.yml outside the edit set; next I am running the workflow prerequisite tests and literal-digest checks.
The focused Node suite passed 81/81 in 1.67 seconds; digest assertions and git diff --check passed, and release-ci.yml has no diff.
I will leave the requested edits and evidence in place; the full tools/gate.sh is intentionally not run under this session's time-budget instruction.
