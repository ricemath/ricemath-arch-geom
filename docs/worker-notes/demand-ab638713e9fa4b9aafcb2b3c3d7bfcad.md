Plan: fix README.md and src/lib.rs comments that say libm is the only dependency; name libm and ricemath-core (num_core in Cargo.toml) and what each does; leave release history and other-language pages alone; run cargo test for touched tests only.
Edited README.md (3 lines) and src/lib.rs doc comment. Next: check tests referencing README text, run cargo doc test quickly.
Committing. Doc tests pass (126). Remaining: none.
