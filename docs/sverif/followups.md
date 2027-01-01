# Open follow-ups (recheck 4, 2026-12-31)

Only F4 / D5.15 is open, at grade B. All other findings are closed with evidence in report.md, Recheck 4.

## Remaining D5.15 work

A continuation must add one shared independent point for each numerical public
function to `tools/sverif/fresh_points.py`. It must replay the same point in
`tests/sverif.rs`, `capi/tests/fresh_points.rs`, the Node binding tests,
`go/cgo/fresh_points_test.go` and `python/tests/test_fresh_points.py`.
It must include uncertainty outputs, both window figures, inverse STFT,
NAFF, the DRW constructors, excess variance and the correlation interval.
Size queries need exact integer checks. Stateful calls need a shared stream.
The existing four shared rows and the route bounds must stay unchanged.
Each interface must check an explicit expected function set. A missing route
must fail the test instead of silently skipping a point.
The oracle generator must not call the crate. Fixture values must come only
from generators. No grade is part of that repair.
