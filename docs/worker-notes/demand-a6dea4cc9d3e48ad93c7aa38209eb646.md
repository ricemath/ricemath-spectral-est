Plan: pin libm =0.2.16, add tests/plain_api.rs (+tsv), edge_inputs.rs, properties.rs, api_names.rs, docs/validation-gaps.tsv, changelog part.
- Start: reading API surface (lib.rs exports, cross, drw, lightcurve modules).
- plain_api.rs + tsv written (68 calls, no Err); libm pinned. Next: edge_inputs, properties, api_names, gaps, changelog.
- edge_inputs.rs written; fixed NaN->Overflow in src/drw.rs and src/lightcurve.rs. Next: properties, api_names, gaps, changelog, go/ada check.
- properties, api_names, gaps, changelog, go drw fix done; running full tests, then go lightcurve fix.
- 2026-12-30T20:47:51Z launcher: no commit for 60 s; 454 s elapsed. Files changed so far: CHANGELOG.d/exact-libm-edge-property-and-pin-tests.md, Cargo.toml, docs/validation-gaps.tsv, docs/worker-notes/demand-a6dea4cc9d3e48ad93c7aa38209eb646.md, go/drw.go, src/drw.rs, src/lightcurve.rs, tests/api_names.rs, tests/data/plain_api.tsv, tests/edge_inputs.rs, tests/plain_api.rs, tests/properties.rs.
- clippy+fmt clean, tests pass. Remaining: go lightcurve NaN fix (if time). ~5 min left.
