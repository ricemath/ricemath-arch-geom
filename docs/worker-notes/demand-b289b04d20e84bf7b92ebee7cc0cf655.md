I will inspect the retained implementation and the reported grid_volume_u user-page failure.
I will preserve the task scope and existing uncertainty methods, and repair the documentation source.
I will run the focused page checks and relevant Rust tests; the factory will run the whole gate.
Reproduced check_pages.py failure for grid_volume_u; corrected the catalog's stale uncertain-form paragraph. Next run the page checks and focused uncertainty/documentation tests.
check_pages.py and its self-test pass; bibliography check passes. mw-test failed by passing Python test arguments to Cargo, so focused Rust tests are running directly with offline/locked and two jobs.
All 32 focused Rust tests passed (uncertain_grid, uncertainty_scope_table, readme_for_users, sverif); Kotlin/PHP/Swift generation checks passed. The requested capi user_page target is not registered in the current package, so Cargo cannot run it.
Lint baseline check, lint self-test and rustfmt check completed. Final change is the catalog paragraph only, plus these required notes; the full gate remains for factory merge tests under the session rule.
