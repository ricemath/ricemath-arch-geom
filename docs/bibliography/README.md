# Bibliography register

Every public function shows its source and its method. The statement must be true: a gap stays in the list until it is closed.

Files (read by the website; written by `python3 -I tools/bibliography.py --write`, checked by `--check` in `tools/gate.sh`):

- `works.toml`: one table for each work, `[brent1973]` (first author and year). Keys: `kind` (paper, book, standard, report, dataset, web, code), `authors` (list), `title`, `year`, and when they exist `container`, `volume`, `issue`, `pages`, `publisher`, `edition`, `doi`, `url`; `checked` = where the data were checked and the date, or `no`.
- `functions.toml`: one table for each public function, `["name"]` or `["Type::method"]`; `["Type::*"]` covers the plain accessors of a type. Keys: `kind`, `method` = `docs/methods/<module>.md#<heading>`, `refs` = list of `{work, locator, read, via, role}`, `note`.
  - `kind`: published, textbook, derived, definition, algorithm, constants, same-as (`of` = the plain function; no refs; used for `_u`, `_propagate`, `_batch` and `_into` forms).
  - `read`: direct, via (then `via` = the key of the work that was read) or none. `role`: formula, algorithm, constants, range or see-also.
- `docs/methods/<module>.md`: a section for each function that is not same-as: what it calculates, the equation, the steps of the code, the range and errors, the derivation or the source. A `Definition:` part closes a definition; a `Derivation:` part closes a derived function.
- `docs/missing-citations.txt`: `name<TAB>reason`, one line for each function that is not complete. `first-gaps.txt` holds the names at the start; the gap list may only lose names.
- Written files: `works.bib`, `docs/pages/bibliography.md`, the `# References` part of each function's rustdoc, one README line.

A function is complete when it is: definition or derived, with the definition or a full derivation in its section; or another kind with one ref that has a locator and `read` direct or via; or same-as a complete function. Fitted coefficients cannot be derived.

Sources: use only public papers, government publications and open source works with a licence that fits MIT OR Apache-2.0 (AGENTS.md, section 1). Never write a locator that you did not read; write `missing`.

State of 2026-12-25: no source text was read for these modules. Every function that is not a definition is in the gap list. No function has a paid standard as its only source.
