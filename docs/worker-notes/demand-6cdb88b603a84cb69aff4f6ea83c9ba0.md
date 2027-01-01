Continue the existing C number forms implementation and resolve retained review findings.
Read repository rules and inspect the declared base before making scoped changes.
Fix the C example lint finding and verify the release workflow matches the authorized base.
Run focused checks only; the factory runs the full gate after this session.
Split the C example's combined declarations; focused clang-tidy, GCC strict warnings, and cppcheck pass. Workflow has no difference from the declared base. Number-form tests and generator/lint checks are running.
