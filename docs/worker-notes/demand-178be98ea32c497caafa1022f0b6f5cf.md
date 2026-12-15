I will inspect the plan, the stair implementation, and the existing Ada test harness.
I will complete the Ada stair port with matching input checks and operation order.
I will add fixture replay and behavior tests first, then run the focused tests and project gate.
I will keep changes within the Ada row and record any remaining limits here.
The merged stair package and replay already exist. I am checking the baseline build and adding missing Rust property and error-order coverage before changing source.
Added total-rise, all flag combinations, spiral scaling, input-order, limit-text, and overflow tests in the existing generic AUnit procedure. The baseline build is still running; formatting is limited to the stair package.
Added the first excessive f64 count and spiral angle-underflow cases. The first build is compiling the shared AUnit runner; the library format check is also in progress.
