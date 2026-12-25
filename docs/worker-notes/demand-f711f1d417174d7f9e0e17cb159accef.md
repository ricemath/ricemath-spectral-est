Run notes (bloat finding: 3402 lines over the 3000 budget).
- No merge conflict markers were left in the tree; nothing to resolve.
- Cut duplicated checks with shared helpers, results unchanged: Ada (Keep, Length_Is, Std_Dev_Outcome, Setup; inline checks), Go (lcFirst, lcAtLeast, lcIncreasing, drwSetup, drwMeanWalk), JS (setup).
- Checked: go test of the native package, tools/check_exact_numbers.py, Ada gprbuild and test_main (74 tests), wasm/tests/lightcurve.mjs.
- Code lines (non-test, non-doc, non-json) went from about 3320 to 3151; the budget check measured 3402 before, so about 230 lines are still over.
- Left for the next run: Ada Pass/Drw_Fit_Mean/Likelihood, JS pass/excess variance, Excel wrappers.
