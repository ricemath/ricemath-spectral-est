# Benchmarks

## Welch with a stored sine and cosine table

`welch` keeps one table of the sine and cosine values of a segment, and finds each value by position. Before, each bin of each segment called `sin` and `cos` again. The result bits do not change.

Method: `cargo test --release --test bench_welch -- --ignored --nocapture`. The input is 64 segments of `f64` (no overlap, constant detrend, a window of ones). The time is the mean of 5 calls on one core.

| Window size `n` | Before | After | Faster by |
| --- | --- | --- | --- |
| 256 | 90.4 ms | 10.0 ms | 9.0 times |
| 1024 | 1385 ms | 159.8 ms | 8.7 times |
