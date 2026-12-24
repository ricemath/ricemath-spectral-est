# Exact numbers in the new functions (Rust)

## Files of the scope

`tools/exact_scope.txt` lists the source files that the two earlier tasks added:

- `src/lightcurve.rs` (task `SPECTRALEST-LIGHT-CURVE-STATISTICS-RS`).
- `src/drw.rs` (task `SPECTRALEST-DAMPED-RANDOM-WALK-RS`).

The two expansion notes name no other new file of `src/`. No file that was in the library before is listed, and no earlier function changed.

## The check

`tools/check_exact_numbers.py` reads the code of each listed file, up to `#[cfg(test)]`. It ignores comments, strings and character literals. A decimal literal passes when it is exact in binary, or a power of ten `1eN` with `N` of 0 or more, or it has a mark. `tools/gate.sh` runs `--self-test` and then the check before the cargo steps.

## Changed literals

None. Every decimal literal in the code of both files was already exact in binary (`0.0`, `0.5`, `1.0`, `2.0`, `4.0`, `8.0`, `11.0`, `22.0`, `4_294_967_296.0` and `9_007_199_254_740_992.0`, which is 2^53). The formulas with fractions (for example the Fisher z series of `correlation_interval`) already use integer constants and divisions. No decimal text was replaced, so no result changed in the last bit.

## Marks and reasons

No `// cited:`, `// exact-ok:` or block mark was needed. No code has one.

## Results that changed in the last bit

None. No test tolerance changed.

## Oracle

The definitions in `tools/oracle/gen_drw.py` hold no exact number as rounded decimal text (the one small decimal there, `1e-9`, is a test lag, not a constant of a formula). Nothing changed there and the fixtures are the same.
