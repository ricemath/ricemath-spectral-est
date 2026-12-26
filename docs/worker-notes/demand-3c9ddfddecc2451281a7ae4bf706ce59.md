I will check the cgo surface against the pure Go and C APIs.
I will first enable the F3 test and add fixture and error parity tests.
I will bind the missing functions within go/cgo and run the project gate.
Enabled F3 and extended it to every requested function and F32 twin; it fails on Periodogram as expected.
Checked C records and pure Go signatures. Implementing f64 and f32 wrappers with staged pair buffers.
Added wrappers for the full requested API in both precisions. Next: fixture replay, bad arguments, and staged-output tests.
