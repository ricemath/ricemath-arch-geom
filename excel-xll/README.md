# Architectural geometry for Excel XLL

See [the XLL guide](../docs/excel-xll.md) for installation and worksheet calls.
`ARCHGEOM.VERSION()` returns the linked C library's release text.

The coverage test excludes the combined `stair_design` and `roof_areas`
records: use their constituent geometry functions in worksheets. These
existing exclusions are also recorded in [language coverage](../docs/language-coverage.md).
