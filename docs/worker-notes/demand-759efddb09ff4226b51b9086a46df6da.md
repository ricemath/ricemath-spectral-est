Plan: read expansion notes, port light-curve stats + DRW to Go first, commit, then others.
read rust; writing go/lightcurve.go + go/drw.go (generic Float, f64 inside)
go/lightcurve.go done (vet ok); next go/drw.go, tests
go port+tests pass; committing; next docs/go.md, then wasm/ada/excel as turns allow
- 2026-12-25T02:19:54Z launcher: no commit for 60 s; 286 s elapsed. Files changed so far: docs/worker-notes/demand-759efddb09ff4226b51b9086a46df6da.md, go/drw.go, go/drw_test.go, go/lightcurve.go, tools/exact_scope.txt.
wasm/js/lightcurve.js written (pure JS; capi has no exports and is out of scope)
wasm JS tests pass, gate updated; next: docs (go.md, functions.md, CHANGELOG, expansion notes), then excel, ada
docs done; go+wasm done; excel and ada remain
